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

            val listener = CorePlayerListener(corePlayer)
            val newCore = Core(filesDir.absolutePath, runtime.ffmpeg.absolutePath, runtime.ytdlpShim.absolutePath, listener)
            core = newCore
            corePlayer.setCore(newCore)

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

            if (tracks.isNotEmpty()) {
                newCore.play(tracks.map { it.id }, 0u)
            } else {
                Log.w(TAG, "no tracks found under ${musicDir.absolutePath}")
            }

            // 0.6: yt-dlp's long-standing fixture (BaW_jenozKc) now resolves
            // to "This video is unavailable" -- confirmed live against this
            // emulator's own yt-dlp/python before picking a replacement.
            // aqz-KE-bpKQ ("Big Buck Bunny 60fps 4K - Official Blender
            // Foundation Short Film", Creative Commons Attribution, 635 s) is
            // stable, freely licensed, and long enough that the 12 s warm
            // delay below lands well inside it. Resolved and played through
            // the unchanged core path (play -> resolve_track ->
            // get_playable_source -> StreamUrlCache -> youtube::resolve_stream_url
            // -> Command::new(ytdlpShim)).
            val youtubeTrackId = newCore.addYoutubeTrack("aqz-KE-bpKQ")
            // Real-phone check: loop it, so a long screen-off test ends only if
            // the system stops the app, not because the queue ran out.
            newCore.setRepeatOne(true)
            Log.i(TAG, "youtube cold play: track id=$youtubeTrackId, repeat one, calling play()")
            newCore.play(listOf(youtubeTrackId), 0u)

            // 0.6 warm measurement: the same track, resolved a second time in
            // the same process. StreamUrlCache keeps a resolved URL in memory
            // for its stated lifetime, so this should return without a second
            // yt-dlp/python process -- no second "ytdlp-shim: running" log line.
            Thread.sleep(12_000)
            Log.i(TAG, "youtube warm play: track id=$youtubeTrackId, calling play() again")
            newCore.play(listOf(youtubeTrackId), 0u)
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

    /**
     * The one stream every core event arrives on (T3). Called from core
     * threads; [CorePlayer] posts to its own Looper. Events nothing consumes
     * yet are logged until their screens exist (T16-T19).
     */
    private class CorePlayerListener(private val player: CorePlayer) : CoreListener {
        override fun onState(status: PlayerStatus) {
            Log.i(TAG, "state=${status.state} trackId=${status.trackId} repeat=${status.repeat}")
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
            Log.i(
                TAG,
                "queue current=${queue.current?.trackId} manual=${queue.manual.size} " +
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
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
