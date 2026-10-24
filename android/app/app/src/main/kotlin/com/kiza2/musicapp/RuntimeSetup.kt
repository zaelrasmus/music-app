package com.kiza2.musicapp

import android.content.Context
import android.system.Os
import android.util.Log
import com.yausername.ffmpeg.FFmpeg
import com.yausername.youtubedl_android.YoutubeDL
import java.io.File

/**
 * The runtime music-core's ffmpeg and yt-dlp calls need, as laid out by
 * youtubedl-android after its init. Every path here has been checked to
 * exist and the process env already points at it.
 */
data class RuntimePaths(
    /** ffmpeg executable, passed to the core. */
    val ffmpeg: File,
    /** Stands in for a yt-dlp executable (android/rust/ytdlp-shim), passed to the core. */
    val ytdlpShim: File,
    /** The shim runs this as `python <YTDLP_SCRIPT>`; it finds it beside itself. */
    val python: File,
    val pythonLibDir: File,
    val ffmpegLibDir: File,
    /** PYTHONHOME and HOME. */
    val pythonHome: File,
    /** SSL_CERT_FILE. */
    val certFile: File,
    /** YTDLP_SCRIPT, the zipapp `updateYoutubeDL` replaces. */
    val ytdlpScript: File,
)

/**
 * youtubedl-android's layout is not what [RuntimeSetup] expects: a dependency
 * bump moved one of its upstream-private paths. Names every missing path and
 * the version the layout was taken from.
 */
class RuntimeLayoutException(version: String, missing: List<String>) : IllegalStateException(
    "youtubedl-android $version runtime layout changed, missing: ${missing.joinToString("; ")}. " +
        "These paths are upstream-private conventions of youtubedl-android $version " +
        "(see RuntimeSetup.kt); recheck them against the new version.",
)

/**
 * T4: youtubedl-android init, the layout check, the env and the paths the
 * core is constructed with, as one step that either succeeds completely or
 * throws [RuntimeLayoutException] before any core exists.
 *
 * The package dirs (`noBackupFilesDir/youtubedl-android/packages/{python,ffmpeg}`,
 * `.../yt-dlp/yt-dlp`) are not public API: they were read from the decompiled
 * YoutubeDL/YoutubeDLUpdater/FFmpeg classes of the version in
 * [BuildConfig.YOUTUBEDL_ANDROID_VERSION] (gradle.properties).
 *
 * yt-dlp update and concurrent resolves: [setUp] starts youtubedl-android's
 * updater on its own thread and returns, so playback does not wait for it.
 * The updater (decompiled) downloads the new zipapp into `cacheDir` first --
 * the slow, network part -- then deletes `yt-dlp/`, recreates it and copies
 * the file in. The core spawns the shim on its own, so nothing on this side
 * can hold that swap back. What a resolve overlapping it sees:
 * - started before the swap: CPython's zipimport reopens the archive by path
 *   for each import, so a run still importing when the file is replaced can
 *   fail (missing file, or the new archive under the old index);
 * - started inside the delete-copy window (a local 3 MB copy): python cannot
 *   open the script and exits;
 * - started after: runs the new version.
 * Either failure is an ordinary resolve error through the core's onError;
 * the next play spawns a fresh process on the new script. No update happens
 * when the installed version is current (`ALREADY_UP_TO_DATE`, no file is
 * touched), which is every start except the first after a yt-dlp release.
 * The env is set once here, before the core and the updater thread start,
 * and never changed afterwards.
 */
object RuntimeSetup {
    private const val TAG = "MusicApp"

    fun setUp(context: Context): RuntimePaths {
        YoutubeDL.getInstance().init(context)
        FFmpeg.init(context)

        val paths = expectedPaths(context)
        checkLayout(paths)

        val ldLibraryPath = "${paths.pythonLibDir.absolutePath}:${paths.ffmpegLibDir.absolutePath}"
        Os.setenv("LD_LIBRARY_PATH", ldLibraryPath, true)
        // The rest of what YoutubeDL.execute() sets for its own
        // ProcessBuilder, set on this process instead: music-core's
        // `Command::new(yt_dlp)` inherits this process's env.
        Os.setenv("PYTHONHOME", paths.pythonHome.absolutePath, true)
        Os.setenv("SSL_CERT_FILE", paths.certFile.absolutePath, true)
        Os.setenv("HOME", paths.pythonHome.absolutePath, true)
        Os.setenv("TMPDIR", context.cacheDir.absolutePath, true)
        Os.setenv("YTDLP_SCRIPT", paths.ytdlpScript.absolutePath, true)
        Log.i(
            TAG,
            "runtime ready (youtubedl-android ${BuildConfig.YOUTUBEDL_ANDROID_VERSION}): " +
                "ffmpeg=${paths.ffmpeg.absolutePath} ytdlpShim=${paths.ytdlpShim.absolutePath} " +
                "ytdlpScript=${paths.ytdlpScript.absolutePath} LD_LIBRARY_PATH=$ldLibraryPath",
        )

        startYtDlpUpdate(context, paths)
        return paths
    }

    private fun expectedPaths(context: Context): RuntimePaths {
        val nativeLibDir = File(context.applicationInfo.nativeLibraryDir)
        val youtubedlDir = File(context.noBackupFilesDir, "youtubedl-android")
        val packagesDir = File(youtubedlDir, "packages")
        val pythonHome = File(File(packagesDir, "python"), "usr")
        return RuntimePaths(
            ffmpeg = File(nativeLibDir, "libffmpeg.so"),
            ytdlpShim = File(nativeLibDir, "libytdlpshim.so"),
            python = File(nativeLibDir, "libpython.so"),
            pythonLibDir = File(pythonHome, "lib"),
            ffmpegLibDir = File(File(packagesDir, "ffmpeg"), "usr/lib"),
            pythonHome = pythonHome,
            certFile = File(pythonHome, "etc/tls/cert.pem"),
            ytdlpScript = File(File(youtubedlDir, "yt-dlp"), "yt-dlp"),
        )
    }

    private fun checkLayout(paths: RuntimePaths) {
        val files = listOf(
            "libpython.so" to paths.python,
            "libffmpeg.so" to paths.ffmpeg,
            "libytdlpshim.so" to paths.ytdlpShim,
            "cert.pem" to paths.certFile,
            "yt-dlp script" to paths.ytdlpScript,
        )
        val dirs = listOf(
            "python usr/lib" to paths.pythonLibDir,
            "ffmpeg usr/lib" to paths.ffmpegLibDir,
        )
        val missing = files.filterNot { it.second.isFile }.map { "${it.first} (file ${it.second.absolutePath})" } +
            dirs.filterNot { it.second.isDirectory }.map { "${it.first} (dir ${it.second.absolutePath})" }
        if (missing.isNotEmpty()) {
            throw RuntimeLayoutException(BuildConfig.YOUTUBEDL_ANDROID_VERSION, missing)
        }
    }

    /** Bundled yt-dlp is stale (YouTube answers 403), so this runs every start. */
    private fun startYtDlpUpdate(context: Context, paths: RuntimePaths) {
        Thread({
            val youtubeDL = YoutubeDL.getInstance()
            val versionBefore = youtubeDL.version(context)
            Log.i(TAG, "yt-dlp update: started versionBefore=$versionBefore")
            val start = System.currentTimeMillis()
            val result = try {
                youtubeDL.updateYoutubeDL(context, YoutubeDL.UpdateChannel.STABLE).toString()
            } catch (e: Throwable) {
                "failed: ${e.message}"
            }
            val durationMs = System.currentTimeMillis() - start
            Log.i(
                TAG,
                "yt-dlp update: result=$result durationMs=$durationMs " +
                    "versionBefore=$versionBefore versionAfter=${youtubeDL.version(context)}",
            )
            // A failed copy after the updater deleted yt-dlp/ leaves no script.
            if (!paths.ytdlpScript.isFile) {
                Log.e(TAG, "yt-dlp update left no script at ${paths.ytdlpScript.absolutePath}; YouTube resolves will fail")
            }
        }, "yt-dlp-update").start()
    }
}
