package com.kiza2.musicapp

import android.os.Looper
import android.util.Log
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import java.io.File
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.Core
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

    override fun onCreate() {
        super.onCreate()
        NativeInit.init(applicationContext)

        // The session needs a player now; the core arrives later, from the
        // init thread, through setCore.
        corePlayer = CorePlayer(this, Looper.getMainLooper())
        mediaSession = MediaSession.Builder(this, corePlayer).build()
        addSession(mediaSession)

        Thread { initCoreAndLoadTracks() }.start()
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession = mediaSession

    override fun onDestroy() {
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
            val newCore = Core(filesDir.absolutePath, runtime.ffmpeg.absolutePath, runtime.ytdlpShim.absolutePath, listener)
            core = newCore
            val player = PlayerRepository(newCore)
            corePlayer.setPlayer(player)

            // T6: Core() has already put back the last session (settings, then
            // the track and its position); ask for the result so it is logged
            // before the demo changes anything.
            Log.i(TAG, "restore check: state and queue as Core() left them")
            player.requestPlayerState()
            player.requestQueueState()

            newCore.addFolder(musicDir.absolutePath)
            val scanned = newCore.scan()
            val tracks = newCore.tracks()
            Log.i(TAG, "scanned=$scanned tracks=${tracks.size}")
            corePlayer.setTracks(tracks)

            // T2: core HTTPS through rustls-platform-verifier. Its own thread
            // so the lyrics fetcher's pacing does not delay playback.
            tracks.firstOrNull()?.let { track ->
                Thread { checkHttps(newCore, track.id) }.start()
            }

            if (tracks.isEmpty()) Log.w(TAG, "no tracks found under ${musicDir.absolutePath}")
            StartupDemo(newCore, player, listener).run(tracks)
        } catch (e: Throwable) {
            Log.e(TAG, "core init failed", e)
        }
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

    private companion object {
        const val TAG = "MusicApp"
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
        player.onCoreState(status.state, status.trackId)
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
    }

    override fun onEnded() {
        Log.i(TAG, "ended")
        player.onCoreEnded()
    }

    override fun onAppEvent(event: AppEvent) {
        // ScanFinished is an object, whose toString is a hash.
        Log.i(TAG, "app event: ${if (event is AppEvent.ScanFinished) "ScanFinished" else event}")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
