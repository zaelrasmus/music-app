package com.kiza2.musicapp

import android.content.Context
import android.system.Os
import android.util.Log
import com.yausername.ffmpeg.FFmpeg
import com.yausername.youtubedl_android.YoutubeDL
import java.io.File
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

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
    /**
     * QuickJS executable youtubedl-android bundles (its own `execute()` hands
     * it to yt-dlp), passed to the core: yt-dlp needs a JS runtime for YouTube.
     */
    val quickjs: File,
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
/**
 * One run of youtubedl-android's yt-dlp updater, as it answered: its
 * `UpdateStatus` (`DONE`, `ALREADY_UP_TO_DATE`) or the failure's message.
 */
data class YtDlpUpdate(
    /** What started it: the start-up update or Settings' Update now (T19). */
    val trigger: String,
    /** Null when the update threw: then [error] is its message. */
    val status: YoutubeDL.UpdateStatus?,
    val error: String?,
    val durationMs: Long,
    /** Wall-clock time it finished, for Settings. */
    val finishedAtMs: Long,
    /** youtubedl-android's recorded version before and after; null is the bundled copy. */
    val versionBefore: String?,
    val versionAfter: String?,
)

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
 * updater on its own thread and returns, so playback does not wait for it --
 * except while yt-dlp is still the copy youtubedl-android bundles (a fresh
 * install, or cleared app data; youtubedl-android records a version only
 * after an update). That copy is stale: its YouTube URLs answer 403, and the
 * update that replaces it is certain to run, so a first resolve either fails
 * or overlaps the swap (both seen on the emulator). Then [setUp] waits for
 * the update, at most [FIRST_UPDATE_WAIT_MS], before any core exists.
 *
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
 *
 * Settings' Update now (T19) runs the same updater through [updateYtDlp],
 * which runs one update at a time: a second request while one runs is
 * refused, not queued. The start-up run and a manual one never overlap.
 */
object RuntimeSetup {
    private const val TAG = "MusicApp"

    private val updatingFlow = MutableStateFlow(false)
    private val lastUpdateFlow = MutableStateFlow<YtDlpUpdate?>(null)

    /** True while [updateYtDlp] runs, whichever started it. */
    val ytDlpUpdating: StateFlow<Boolean> = updatingFlow.asStateFlow()

    /** The last finished update of this process (the start-up one runs every start). */
    val lastYtDlpUpdate: StateFlow<YtDlpUpdate?> = lastUpdateFlow.asStateFlow()

    /**
     * The first launch's bound on waiting for the update: the emulator's took
     * 3 s (a 3 MB download); past this, startup goes on and the first YouTube
     * play may fail until the update lands, as before T15.
     */
    private const val FIRST_UPDATE_WAIT_MS = 30_000L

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
        // T15: yt-dlp keeps its cache (SoundCloud client id; YouTube player
        // data once it has a JS runtime) in $XDG_CACHE_HOME/yt-dlp, else
        // ~/.cache/yt-dlp -- inside the python dir, which youtubedl-android
        // deletes and re-extracts whenever its bundled python changes.
        Os.setenv("XDG_CACHE_HOME", context.cacheDir.absolutePath, true)
        Os.setenv("YTDLP_SCRIPT", paths.ytdlpScript.absolutePath, true)
        Log.i(
            TAG,
            "runtime ready (youtubedl-android ${BuildConfig.YOUTUBEDL_ANDROID_VERSION}): " +
                "ffmpeg=${paths.ffmpeg.absolutePath} ytdlpShim=${paths.ytdlpShim.absolutePath} " +
                "quickjs=${paths.quickjs.absolutePath} " +
                "ytdlpScript=${paths.ytdlpScript.absolutePath} LD_LIBRARY_PATH=$ldLibraryPath",
        )

        val versionBefore = YoutubeDL.getInstance().version(context)
        val update = Thread({ updateYtDlp(context, "startup") }, "yt-dlp-update").apply { start() }
        if (versionBefore == null) {
            Log.i(TAG, "yt-dlp is the bundled copy: waiting up to $FIRST_UPDATE_WAIT_MS ms for its first update")
            val start = System.currentTimeMillis()
            update.join(FIRST_UPDATE_WAIT_MS)
            val waitedMs = System.currentTimeMillis() - start
            if (update.isAlive) {
                Log.w(TAG, "yt-dlp first update still running after $waitedMs ms; YouTube may fail until it lands")
            } else {
                Log.i(TAG, "yt-dlp first update: waited $waitedMs ms")
            }
        }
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
            quickjs = File(nativeLibDir, "libqjs.so"),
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
            "libqjs.so" to paths.quickjs,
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

    /**
     * youtubedl-android's `updateYoutubeDL(STABLE)` on the calling thread
     * (network and disk: never the main thread). Bundled yt-dlp is stale
     * (YouTube answers 403), so [setUp] runs this every start. Null, and
     * nothing run, while another update is still running.
     */
    fun updateYtDlp(context: Context, trigger: String): YtDlpUpdate? {
        if (!updatingFlow.compareAndSet(expect = false, update = true)) {
            Log.i(TAG, "yt-dlp update ($trigger): refused, one is already running")
            return null
        }
        try {
            val youtubeDL = YoutubeDL.getInstance()
            val versionBefore = youtubeDL.version(context)
            Log.i(TAG, "yt-dlp update: started trigger=$trigger versionBefore=$versionBefore")
            val start = System.currentTimeMillis()
            var error: String? = null
            val status = try {
                youtubeDL.updateYoutubeDL(context, YoutubeDL.UpdateChannel.STABLE)
            } catch (e: Throwable) {
                error = e.message ?: e.toString()
                null
            }
            val result = status?.toString() ?: "failed: $error"
            val finishedAt = System.currentTimeMillis()
            val update = YtDlpUpdate(
                trigger = trigger,
                status = status,
                error = error,
                durationMs = finishedAt - start,
                finishedAtMs = finishedAt,
                versionBefore = versionBefore,
                versionAfter = youtubeDL.version(context),
            )
            Log.i(
                TAG,
                "yt-dlp update: result=$result durationMs=${update.durationMs} trigger=$trigger " +
                    "versionBefore=$versionBefore versionAfter=${update.versionAfter}",
            )
            // A failed copy after the updater deleted yt-dlp/ leaves no script.
            val script = expectedPaths(context).ytdlpScript
            if (!script.isFile) {
                Log.e(TAG, "yt-dlp update left no script at ${script.absolutePath}; YouTube resolves will fail")
            }
            lastUpdateFlow.value = update
            return update
        } finally {
            updatingFlow.value = false
        }
    }
}
