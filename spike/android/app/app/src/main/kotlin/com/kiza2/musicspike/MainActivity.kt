package com.kiza2.musicspike

import android.app.Activity
import android.os.Bundle
import android.system.Os
import android.util.Log
import android.widget.TextView
import com.yausername.ffmpeg.FFmpeg
import com.yausername.youtubedl_android.YoutubeDL
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
import uniffi.music_ffi.Core
import uniffi.music_ffi.Listener
import uniffi.music_ffi.coreVersion

/** Spike 0.4: music-core plays a local file through cpal (AAudio) + ffmpeg. */
class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        NativeInit.init(applicationContext)

        val status = TextView(this).apply { textSize = 24f; text = "music-core ${coreVersion()}" }
        setContentView(status)

        Thread { playLocalTrack { update -> runOnUiThread { status.text = update } } }.start()
    }

    private fun playLocalTrack(onUpdate: (String) -> Unit) {
        try {
            // Upstream's own init sequence (YoutubeDL.kt, library artifact): unpacks
            // Python + yt-dlp. Its LD_LIBRARY_PATH is private, so it is rebuilt here
            // from the same directory layout (both classes agree on it by convention:
            // <noBackupFilesDir>/youtubedl-android/packages/{python,ffmpeg}/usr/lib).
            // The Python package also ships its own libc++_shared.so built for this
            // exact toolchain, so nothing extra needs to be bundled for that.
            YoutubeDL.getInstance().init(applicationContext)
            FFmpeg.init(applicationContext)
            val ffmpegLib = File(applicationInfo.nativeLibraryDir, "libffmpeg.so")
            val packagesDir = File(File(noBackupFilesDir, "youtubedl-android"), "packages")
            val pythonLibDir = File(File(packagesDir, "python"), "usr/lib")
            val ffmpegLibDir = File(File(packagesDir, "ffmpeg"), "usr/lib")
            // Command::new in the core inherits this process's environment by default,
            // so setting it once, before any play, reaches every ffmpeg child it spawns.
            val ldLibraryPath = "${pythonLibDir.absolutePath}:${ffmpegLibDir.absolutePath}"
            Os.setenv("LD_LIBRARY_PATH", ldLibraryPath, true)
            Log.i(TAG, "ffmpeg: ${ffmpegLib.absolutePath}, LD_LIBRARY_PATH: $ldLibraryPath")

            val musicDir = File(filesDir, "music").apply { mkdirs() }
            Log.i(TAG, "music dir: ${musicDir.absolutePath}")

            val core = Core(filesDir.absolutePath, ffmpegLib.absolutePath, LoggingListener(onUpdate))
            core.addFolder(musicDir.absolutePath)
            val scanned = core.scan()
            val tracks = core.tracks()
            Log.i(TAG, "scanned=$scanned tracks=${tracks.size}")
            onUpdate("scanned $scanned, ${tracks.size} tracks")
            if (tracks.isNotEmpty()) {
                val requestedAt = System.currentTimeMillis()
                Log.i(TAG, "play() called at $requestedAt")
                core.play(tracks.map { it.id }, 0u)
            } else {
                onUpdate("no tracks found under ${musicDir.absolutePath}")
            }
        } catch (e: Throwable) {
            Log.e(TAG, "playback failed", e)
            onUpdate("failed: $e")
        }
    }

    private class LoggingListener(private val onUpdate: (String) -> Unit) : Listener {
        private val loggedFirstPlaying = AtomicBoolean(false)

        override fun onState(state: String, trackId: Long?) {
            Log.i(TAG, "state=$state trackId=$trackId")
            if (state == "playing" && loggedFirstPlaying.compareAndSet(false, true)) {
                Log.i(TAG, "first state=playing at ${System.currentTimeMillis()}")
            }
            onUpdate("state=$state")
        }

        override fun onProgress(trackId: Long?, positionSecs: Double) {
            Log.i(TAG, "progress trackId=$trackId position=$positionSecs")
        }

        override fun onError(message: String) {
            Log.e(TAG, "error: $message")
            onUpdate("error: $message")
        }

        override fun onEnded() {
            Log.i(TAG, "ended")
        }
    }

    private companion object {
        const val TAG = "MusicSpike"
    }
}
