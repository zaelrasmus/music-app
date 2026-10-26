package com.kiza2.musicapp

import android.content.Context
import android.media.AudioManager
import android.util.Log
import java.io.File
import java.util.concurrent.CompletableFuture
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.getAndUpdate
import uniffi.music_ffi.Core
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.coreVersion

/**
 * T15a (L8): whether yt-dlp gets a JS runtime. Off: with quickjs every
 * YouTube extraction took ~20 s instead of ~5 s on the emulator; turn it on
 * once yt-dlp stops extracting YouTube without one. Settings shows it.
 */
internal const val YTDLP_JS_RUNTIME_ON = false

/** The core and its repositories, once [CoreHost] has built them. */
class CoreServices(
    val player: PlayerRepository,
    val library: LibraryRepository,
    val playlists: PlaylistRepository,
    val discover: DiscoverRepository,
    val downloads: DownloadRepository,
    val app: AppRepository,
    /** The cover store: a `coverKey` names a file in it (T11, T13). */
    val coverDir: File,
    internal val core: Core,
)

/**
 * Owns the process's one [Core] (T16). [start] builds it once, off the main
 * thread: native init, then [RuntimeSetup] (T4), then `Core(...)`, which
 * puts back the last session (T6). Then the library folders are registered
 * and rescanned (T7), and [services] is published.
 *
 * Both sides use the same core: [PlaybackService] attaches the media
 * session's [CorePlayer] to [events] and gives it the [PlayerRepository];
 * the screens observe [events] and send commands through [call]. One core
 * listener ([CoreEvents]) feeds both.
 */
class CoreHost(context: Context) {
    private val context = context.applicationContext

    internal val events = CoreEvents()

    private val servicesFlow = MutableStateFlow<CoreServices?>(null)
    private val startupErrorFlow = MutableStateFlow<String?>(null)

    /** Null until the core is built and the library scanned. */
    val services: StateFlow<CoreServices?> = servicesFlow.asStateFlow()

    /** Set if building the core failed; the reason is in the log as well. */
    val startupError: StateFlow<String?> = startupErrorFlow.asStateFlow()

    private val ready = CompletableFuture<CoreServices>()
    private val started = AtomicBoolean(false)
    private val demoStarted = AtomicBoolean(false)

    // The screens' commands. Core calls block, so they leave the main
    // thread; one thread keeps them in the order they were sent.
    private val calls = Executors.newSingleThreadExecutor { Thread(it, "core-calls") }

    /** For screens that read from the core (lists): the same thread as [call]. */
    val dispatcher: CoroutineDispatcher = calls.asCoroutineDispatcher()

    // Rescans block for as long as the folders take; not on [calls].
    private val libraryCalls = Executors.newSingleThreadExecutor { Thread(it, "core-library") }

    /**
     * For reads that run yt-dlp (provider searches, ~5 s): off [calls], so
     * the player's commands never wait behind one. Two threads, so a search
     * the user already replaced does not hold up the next.
     */
    val searchDispatcher: CoroutineDispatcher =
        Executors.newFixedThreadPool(2) { Thread(it, "core-search") }.asCoroutineDispatcher()

    private val musicAccessFlow = MutableStateFlow(SharedMusic.isGranted(this.context))

    /** Whether [SharedMusic.permission] is granted, as of the last [checkMusicAccess]. */
    val musicAccess: StateFlow<Boolean> = musicAccessFlow.asStateFlow()

    /** Builds the core on its own thread, once per process. */
    fun start() {
        if (!started.compareAndSet(false, true)) return
        Thread(::build, "core-init").start()
    }

    /**
     * Runs [action] once the core is ready: right away on the caller's
     * thread if it already is, else on the init thread. Keep it short.
     */
    fun whenReady(action: (CoreServices) -> Unit) {
        ready.thenAccept { services ->
            try {
                action(services)
            } catch (e: Exception) {
                Log.e(TAG, "core ready action failed", e)
            }
        }
    }

    /**
     * A screen's command, run on the command thread. Dropped while the core
     * is not ready (the screens offer nothing to press then). A refusal is
     * the core's message and reaches the screens like its errors.
     */
    fun call(command: (CoreServices) -> Unit) {
        val target = services.value ?: return
        calls.execute {
            try {
                command(target)
            } catch (e: FfiException) {
                Log.w(TAG, "call refused: ${e.message}")
                events.commandFailed(e.message ?: e.toString())
            } catch (e: Exception) {
                Log.e(TAG, "call failed", e)
            }
        }
    }

    /**
     * Re-reads the grant, which can change in the system settings while the
     * app is away. A new grant registers the folder ([onMusicAccessGranted]).
     */
    fun checkMusicAccess() {
        val granted = SharedMusic.isGranted(context)
        if (musicAccessFlow.getAndUpdate { granted } != granted && granted) onMusicAccessGranted()
    }

    /**
     * The library screen's Rescan: the core's rescan of every folder, on the
     * library thread. Its progress arrives as `AppEvent.ScanProgress` and
     * `ScanFinished`; a refusal reaches the screens like the core's errors.
     * [onDone] runs on the library thread once the core returns, either way.
     */
    fun rescan(onDone: () -> Unit = {}) {
        val target = services.value ?: return onDone()
        libraryCalls.execute {
            try {
                Log.i(TAG, "rescan: ${target.library.rescanLibrary()}")
            } catch (e: FfiException) {
                Log.w(TAG, "rescan refused: ${e.message}")
                events.commandFailed(e.message ?: e.toString())
            } catch (e: Exception) {
                Log.e(TAG, "rescan failed", e)
            } finally {
                onDone()
            }
        }
    }

    /** The user granted [SharedMusic.permission]: register the folder and pick up its files. */
    private fun onMusicAccessGranted() {
        ready.thenAcceptAsync({ services ->
            try {
                addFolder(services.library, SharedMusic.folder())
                Log.i(TAG, "scan after grant: ${services.library.rescanLibrary()}")
            } catch (e: Throwable) {
                Log.e(TAG, "shared music setup failed", e)
            }
        }, libraryCalls)
    }

    /**
     * Debug builds only: the scripted run that exercised the bridge before
     * the screens existed (StartupDemo), plus the T2 HTTPS check. Started by
     * MainActivity's `demo` extra; once per process. It plays by itself.
     */
    fun runDemo() {
        if (!BuildConfig.DEBUG || !demoStarted.compareAndSet(false, true)) return
        ready.thenAcceptAsync({ services ->
            try {
                val tracks = services.library.listTracks()
                // T2: core HTTPS through rustls-platform-verifier. Its own
                // thread so the lyrics fetcher's pacing does not delay playback.
                tracks.firstOrNull()?.let { track -> Thread { checkHttps(services.core, track.id) }.start() }
                StartupDemo(
                    services.player,
                    services.library,
                    services.playlists,
                    services.discover,
                    services.downloads,
                    services.app,
                    events,
                    DownloadStorage.folder(context),
                    context.cacheDir,
                    context.getSystemService(AudioManager::class.java),
                ).run(tracks)
            } catch (e: Throwable) {
                Log.e(TAG, "demo failed", e)
            }
        }, Executors.newSingleThreadExecutor { Thread(it, "startup-demo") })
    }

    private fun build() {
        try {
            // Before any UniFFI call: ndk-context, rustls-platform-verifier.
            NativeInit.init(context)
            Log.i(TAG, "music-core ${coreVersion()}")

            // T4: init, layout check, env and the background yt-dlp update;
            // throws before the core exists if youtubedl-android's layout moved.
            val runtime = RuntimeSetup.setUp(context)

            val musicDir = File(context.filesDir, "music").apply { mkdirs() }
            Log.i(TAG, "music dir: ${musicDir.absolutePath}")

            // T10a: downloads default to the app's music folder (null while
            // shared storage is unavailable, which keeps the core's own).
            val core = Core(
                context.filesDir.absolutePath,
                runtime.ffmpeg.absolutePath,
                runtime.ytdlpShim.absolutePath,
                // T15a (L8): see YTDLP_JS_RUNTIME_ON.
                if (YTDLP_JS_RUNTIME_ON) runtime.quickjs.absolutePath else null,
                DownloadStorage.folder(context)?.absolutePath,
                events,
            )
            val app = AppRepository(core)
            val services = CoreServices(
                player = PlayerRepository(core),
                library = LibraryRepository(core),
                playlists = PlaylistRepository(core),
                discover = DiscoverRepository(core),
                downloads = DownloadRepository(core),
                app = app,
                coverDir = File(app.coverDir()),
                core = core,
            )

            // T6: Core() has already put back the last session (settings, then
            // the track and its position); ask for the result, which also
            // gives the screens and the session their first state.
            Log.i(TAG, "restore check: state and queue as Core() left them")
            services.player.requestPlayerState()
            services.player.requestQueueState()

            // T11: Core() spawned the startup cover sweep, which reports
            // nothing. A cover the last run cleared and nothing points at is
            // gone by now if it ran; the scan below sweeps again and reports
            // what it removed as coversRemoved.
            Log.i(TAG, "cover files before the scan: ${services.coverDir.list()?.sorted()}")

            // T7: the app's own files, plus the shared music folder once
            // music access is granted (D6; MainActivity asks for it).
            addFolder(services.library, musicDir)
            if (SharedMusic.isGranted(context)) {
                addFolder(services.library, SharedMusic.folder())
            } else {
                Log.w(TAG, "music access not granted yet; ${SharedMusic.folder()} not registered")
            }
            try {
                Log.i(TAG, "download folder: ${services.downloads.downloadFolder()}")
            } catch (e: FfiException) {
                Log.w(TAG, "download folder unavailable: ${e.message}")
            }

            Log.i(TAG, "scan: ${services.library.rescanLibrary()}")
            Log.i(TAG, "tracks=${services.library.listTracks().size}")

            servicesFlow.value = services
            ready.complete(services)
            Log.i(TAG, "core ready")
        } catch (e: Throwable) {
            Log.e(TAG, "core init failed", e)
            startupErrorFlow.value = e.message ?: e.toString()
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
