package com.kiza2.musicapp

import android.content.Intent
import android.media.AudioManager
import android.media.MediaMetadata
import android.media.session.MediaController
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import java.io.File
import java.util.concurrent.CompletableFuture
import java.util.concurrent.Executors
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.Core
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.PlayerProgress
import uniffi.music_ffi.PlayerStatus
import uniffi.music_ffi.QueueState
// Aliased: inside a MediaSessionService subclass, a bare `Listener` resolves to
// the inherited MediaSessionService.Listener, not to this import.
import uniffi.music_ffi.Listener as CoreListener

/**
 * 0.5: owns the core and the [MediaSession] so playback survives the
 * activity being destroyed. The activity only starts this service.
 */
@UnstableApi
class PlaybackService : MediaSessionService() {
    private lateinit var corePlayer: CorePlayer
    private lateinit var mediaSession: MediaSession
    private var core: Core? = null
    private var metadataLog: Pair<MediaController, MediaController.Callback>? = null

    // Completed by the init thread; a music-access grant that arrives earlier
    // waits for it. Library calls block, so they run on their own thread.
    private val libraryReady = CompletableFuture<LibraryRepository>()
    private val libraryCalls = Executors.newSingleThreadExecutor()

    override fun onCreate() {
        super.onCreate()
        NativeInit.init(applicationContext)

        // The session needs a player now; the core arrives later, from the
        // init thread, through setCore.
        corePlayer = CorePlayer(this, Looper.getMainLooper())
        mediaSession = MediaSession.Builder(this, corePlayer).build()
        addSession(mediaSession)
        logPlatformMetadata()

        Thread { initCoreAndLoadTracks() }.start()
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession = mediaSession

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // The service is exported (media controllers bind to it), so the
        // action is only a hint: the grant itself is checked here.
        if (intent?.action == ACTION_MUSIC_ACCESS_GRANTED && SharedMusic.isGranted(this)) {
            libraryReady.thenAcceptAsync({ addSharedMusicAndRescan(it) }, libraryCalls)
        }
        return super.onStartCommand(intent, flags, startId)
    }

    override fun onDestroy() {
        libraryCalls.shutdown()
        metadataLog?.let { (controller, callback) -> controller.unregisterCallback(callback) }
        corePlayer.release()
        mediaSession.release()
        core = null
        super.onDestroy()
    }

    private fun initCoreAndLoadTracks() {
        try {
            // T4: init, layout check, env and the background yt-dlp update;
            // throws before the core exists if youtubedl-android's layout moved.
            val runtime = RuntimeSetup.setUp(applicationContext)

            val musicDir = File(filesDir, "music").apply { mkdirs() }
            Log.i(TAG, "music dir: ${musicDir.absolutePath}")

            val listener = CoreEvents(corePlayer)
            // T10a: downloads default to the app's music folder (null while
            // shared storage is unavailable, which keeps the core's own).
            val newCore = Core(
                filesDir.absolutePath,
                runtime.ffmpeg.absolutePath,
                runtime.ytdlpShim.absolutePath,
                // T15a (L8): no JS runtime for yt-dlp yet. With quickjs every
                // YouTube extraction took ~20 s instead of ~5 s on the
                // emulator; pass runtime.quickjs.absolutePath once yt-dlp
                // stops extracting YouTube without one.
                null,
                DownloadStorage.folder(this)?.absolutePath,
                listener,
            )
            core = newCore
            val player = PlayerRepository(newCore)
            corePlayer.setPlayer(player)
            // T13: queue rows name their artwork by cover key.
            val app = AppRepository(newCore)
            corePlayer.setCoverDir(File(app.coverDir()))

            // T6: Core() has already put back the last session (settings, then
            // the track and its position); ask for the result so it is logged
            // before the demo changes anything.
            Log.i(TAG, "restore check: state and queue as Core() left them")
            player.requestPlayerState()
            player.requestQueueState()

            // T11: Core() spawned the startup cover sweep, which reports
            // nothing. A cover the last run cleared and nothing points at is
            // gone by now if it ran; the scan below sweeps again and reports
            // what it removed as coversRemoved.
            Log.i(TAG, "cover files before the scan: ${File(app.coverDir()).list()?.sorted()}")

            // T7: the app's own test tones, plus the shared music folder once
            // music access is granted (D6; MainActivity asks for it).
            val library = LibraryRepository(newCore)
            addFolder(library, musicDir)
            if (SharedMusic.isGranted(this)) {
                addFolder(library, SharedMusic.folder())
            } else {
                Log.w(TAG, "music access not granted yet; ${SharedMusic.folder()} not registered")
            }
            val downloads = DownloadRepository(newCore)
            try {
                Log.i(TAG, "download folder: ${downloads.downloadFolder()}")
            } catch (e: FfiException) {
                Log.w(TAG, "download folder unavailable: ${e.message}")
            }

            Log.i(TAG, "scan: ${library.rescanLibrary()}")
            val tracks = library.listTracks()
            Log.i(TAG, "tracks=${tracks.size}")
            libraryReady.complete(library)

            // T2: core HTTPS through rustls-platform-verifier. Its own thread
            // so the lyrics fetcher's pacing does not delay playback.
            tracks.firstOrNull()?.let { track ->
                Thread { checkHttps(newCore, track.id) }.start()
            }

            if (tracks.isEmpty()) Log.w(TAG, "no tracks found under ${musicDir.absolutePath}")
            StartupDemo(
                player,
                library,
                PlaylistRepository(newCore),
                DiscoverRepository(newCore),
                downloads,
                app,
                listener,
                DownloadStorage.folder(this),
                cacheDir,
                getSystemService(AudioManager::class.java),
            ).run(tracks)
        } catch (e: Throwable) {
            Log.e(TAG, "core init failed", e)
        }
    }

    /** Logs the folder the core registered, or its reason for refusing. */
    private fun addFolder(library: LibraryRepository, folder: File) {
        try {
            Log.i(TAG, "library folder added: ${library.addLibraryFolder(folder.absolutePath)}")
        } catch (e: FfiException) {
            Log.i(TAG, "library folder ${folder.absolutePath} not added: ${e.message}")
        }
    }

    /** Access granted after startup: register the folder and pick up its files. */
    private fun addSharedMusicAndRescan(library: LibraryRepository) {
        try {
            addFolder(library, SharedMusic.folder())
            Log.i(TAG, "scan after grant: ${library.rescanLibrary()}")
        } catch (e: Throwable) {
            Log.e(TAG, "shared music setup failed", e)
        }
    }

    /**
     * T13: logs the metadata the platform session publishes -- what the
     * notification, lock screen and Bluetooth/car controllers read -- as a
     * controller outside the app would see it. Shell tools show only the title.
     */
    private fun logPlatformMetadata() {
        val controller = MediaController(this, mediaSession.platformToken)
        val callback =
            object : MediaController.Callback() {
                override fun onMetadataChanged(metadata: MediaMetadata?) {
                    if (metadata == null) {
                        Log.i(TAG, "platform metadata: none")
                        return
                    }
                    // Media3 puts the loaded bitmap here, not under METADATA_KEY_ART.
                    val art = metadata.getBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART)
                    Log.i(
                        TAG,
                        "platform metadata: title=${metadata.getString(MediaMetadata.METADATA_KEY_TITLE)} " +
                            "artist=${metadata.getString(MediaMetadata.METADATA_KEY_ARTIST)} " +
                            "durationMs=${metadata.getLong(MediaMetadata.METADATA_KEY_DURATION)} " +
                            "art=${art?.let { "${it.width}x${it.height}" }} " +
                            "artUri=${metadata.getString(MediaMetadata.METADATA_KEY_ART_URI)}",
                    )
                }
            }
        controller.registerCallback(callback, Handler(mainLooper))
        metadataLog = controller to callback
    }

    private fun checkHttps(core: Core, trackId: Long) {
        val start = System.currentTimeMillis()
        try {
            val found = core.searchLyrics(trackId, "Rick Astley Never Gonna Give You Up")
            val byProvider = found.groupingBy { it.provider }.eachCount()
            Log.i(TAG, "https check: lyrics candidates=$byProvider in ${System.currentTimeMillis() - start}ms")
        } catch (e: Throwable) {
            Log.e(TAG, "https check failed", e)
        }
    }

    companion object {
        /** Sent by [MainActivity] when the user grants [SharedMusic.permission]. */
        const val ACTION_MUSIC_ACCESS_GRANTED = "com.kiza2.musicapp.MUSIC_ACCESS_GRANTED"

        private const val TAG = "MusicApp"
    }
}

/**
 * The one stream every core event arrives on (T3). Called from core
 * threads; [CorePlayer] posts to its own Looper. Events nothing consumes
 * yet are logged until their screens exist (T16-T19); the last state and
 * queue are kept for the startup demo.
 */
internal class CoreEvents(private val player: CorePlayer) : CoreListener {
    @Volatile var lastStatus: PlayerStatus? = null
        private set

    @Volatile var lastQueue: QueueState? = null
        private set

    @Volatile var lastDownloads: AppEvent.DownloadActivity? = null
        private set

    /** How many times a queue has ended by itself. */
    @Volatile var endedCount = 0
        private set

    override fun onState(status: PlayerStatus) {
        lastStatus = status
        Log.i(
            TAG,
            "state=${status.state} trackId=${status.trackId} repeat=${status.repeat} " +
                "shuffle=${status.shuffle} volume=${status.volume} muted=${status.muted} " +
                "context=${status.contextPosition}/${status.contextLength} manual=${status.manualLength} " +
                "sleepIn=${status.sleepInSecs} sleepAfterTrack=${status.sleepAfterTrack} " +
                "loop=${status.loopPoints?.let { "${it.startSecs}-${it.endSecs}" }}",
        )
        player.onCoreState(status.state)
    }

    override fun onProgress(progress: PlayerProgress) {
        Log.i(TAG, "progress trackId=${progress.trackId} position=${progress.positionSecs}")
        player.onCoreProgress(progress.trackId, progress.positionSecs)
    }

    override fun onError(message: String) {
        Log.e(TAG, "error: $message")
    }

    override fun onQueue(queue: QueueState) {
        lastQueue = queue
        Log.i(
            TAG,
            "queue current=${queue.current?.trackId} " +
                "manual=${queue.manual.map { "${it.entryId}:${it.trackId}" }} " +
                "upNext=${queue.upNext.map { it.trackId }} context=${queue.contextName} " +
                "remaining=${queue.contextRemaining}",
        )
        player.onCoreQueue(queue)
    }

    override fun onEnded() {
        endedCount++
        Log.i(TAG, "ended")
        player.onCoreEnded()
    }

    override fun onAppEvent(event: AppEvent) {
        if (event is AppEvent.DownloadActivity) lastDownloads = event
        if (event is AppEvent.CoverReady) player.onCoverReady(event.trackId)
        // ScanFinished is an object, whose toString is a hash.
        Log.i(TAG, "app event: ${if (event is AppEvent.ScanFinished) "ScanFinished" else event}")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
