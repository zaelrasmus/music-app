package com.kiza2.musicspike

import android.os.Looper
import android.system.Os
import android.util.Log
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.yausername.ffmpeg.FFmpeg
import com.yausername.youtubedl_android.YoutubeDL
import java.io.File
import uniffi.music_ffi.Core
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
        corePlayer = CorePlayer(Looper.getMainLooper())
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
            YoutubeDL.getInstance().init(applicationContext)
            FFmpeg.init(applicationContext)
            val ffmpegLib = File(applicationInfo.nativeLibraryDir, "libffmpeg.so")
            val packagesDir = File(File(noBackupFilesDir, "youtubedl-android"), "packages")
            val pythonLibDir = File(File(packagesDir, "python"), "usr/lib")
            val ffmpegLibDir = File(File(packagesDir, "ffmpeg"), "usr/lib")
            val ldLibraryPath = "${pythonLibDir.absolutePath}:${ffmpegLibDir.absolutePath}"
            Os.setenv("LD_LIBRARY_PATH", ldLibraryPath, true)
            Log.i(TAG, "ffmpeg: ${ffmpegLib.absolutePath}, LD_LIBRARY_PATH: $ldLibraryPath")

            val musicDir = File(filesDir, "music").apply { mkdirs() }
            Log.i(TAG, "music dir: ${musicDir.absolutePath}")

            val listener = CorePlayerListener(corePlayer)
            val newCore = Core(filesDir.absolutePath, ffmpegLib.absolutePath, listener)
            core = newCore
            corePlayer.setCore(newCore)

            newCore.addFolder(musicDir.absolutePath)
            val scanned = newCore.scan()
            val tracks = newCore.tracks()
            Log.i(TAG, "scanned=$scanned tracks=${tracks.size}")
            corePlayer.setTracks(tracks)

            if (tracks.isNotEmpty()) {
                newCore.play(tracks.map { it.id }, 0u)
            } else {
                Log.w(TAG, "no tracks found under ${musicDir.absolutePath}")
            }
        } catch (e: Throwable) {
            Log.e(TAG, "core init failed", e)
        }
    }

    private class CorePlayerListener(private val player: CorePlayer) : CoreListener {
        override fun onState(state: String, trackId: Long?) {
            Log.i(TAG, "state=$state trackId=$trackId")
            player.onCoreState(state, trackId)
        }

        override fun onProgress(trackId: Long?, positionSecs: Double) {
            Log.i(TAG, "progress trackId=$trackId position=$positionSecs")
            player.onCoreProgress(trackId, positionSecs)
        }

        override fun onError(message: String) {
            Log.e(TAG, "error: $message")
        }

        override fun onEnded() {
            Log.i(TAG, "ended")
            player.onCoreEnded()
        }
    }

    private companion object {
        const val TAG = "MusicSpike"
    }
}
