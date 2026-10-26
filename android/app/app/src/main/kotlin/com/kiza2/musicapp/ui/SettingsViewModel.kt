package com.kiza2.musicapp.ui

import android.app.Application
import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.DownloadStorage
import com.kiza2.musicapp.MusicApp
import com.kiza2.musicapp.R
import com.kiza2.musicapp.RuntimeSetup
import com.kiza2.musicapp.StorageFolder
import com.yausername.youtubedl_android.YoutubeDL
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.CacheMove
import uniffi.music_ffi.CacheStats
import uniffi.music_ffi.DecoderStatus
import uniffi.music_ffi.ExportSummary
import uniffi.music_ffi.FolderReport
import uniffi.music_ffi.ImportSummary
import uniffi.music_ffi.MoveReport
import uniffi.music_ffi.RadioStatus
import uniffi.music_ffi.Settings

/** A cache limit the user asked for and the one the core accepted (it keeps a floor). */
internal data class LimitAnswer(val requestedBytes: ULong, val acceptedBytes: ULong)

/**
 * Settings (T19). Every value shown is the core's answer: `settings()` for
 * the preferences, read again after each change and after every state the
 * core reports ([com.kiza2.musicapp.CoreEvents.stateReports]); a player
 * setter is followed by `requestPlayerState`, so its report comes once the
 * player has applied it. The folder, cache, radio and decoder values are
 * their own commands' answers. Nothing is kept or derived here (S5).
 *
 * yt-dlp is youtubedl-android's on Android (T4, T11: the core's updater is
 * not used): its version, the last update [RuntimeSetup] ran, and Update now
 * through the same [RuntimeSetup.updateYtDlp], one at a time.
 *
 * Library transfer (library-transfer T5): export to a document the user
 * creates, import from one they open, both through a file in the app's
 * cache because the core reads and writes paths. The other tabs read their
 * lists again when they are shown, so an import needs no event of its own.
 */
internal class SettingsViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost
    private val app = application

    /** Null until the first read. */
    var settings by mutableStateOf<Settings?>(null)
        private set
    var radio by mutableStateOf<RadioStatus?>(null)
        private set
    var downloadFolder by mutableStateOf<FolderReport?>(null)
        private set
    var cacheFolder by mutableStateOf<FolderReport?>(null)
        private set
    var cacheStats by mutableStateOf<CacheStats?>(null)
        private set
    var decoder by mutableStateOf<DecoderStatus?>(null)
        private set

    /** The last answers of this screen's commands, shown under them. */
    var moveReport by mutableStateOf<MoveReport?>(null)
        private set
    var cacheMove by mutableStateOf<CacheMove?>(null)
        private set
    var limitAnswer by mutableStateOf<LimitAnswer?>(null)
        private set

    /** A folder move or cache move is running (they walk and copy files). */
    var moving by mutableStateOf(false)
        private set

    /** An export or import is running. */
    var transferring by mutableStateOf(false)
        private set

    /** youtubedl-android's recorded yt-dlp version; null is the bundled copy. */
    var ytDlpVersion by mutableStateOf<String?>(null)
        private set
    var ytDlpVersionName by mutableStateOf<String?>(null)
        private set
    val ytDlpUpdating = RuntimeSetup.ytDlpUpdating
    val lastYtDlpUpdate = RuntimeSetup.lastYtDlpUpdate

    /**
     * Folders the core can write by path, other than the default the app
     * gives it ([DownloadStorage.folder]): the app's music folder on each
     * other volume.
     */
    val downloadChoices: List<StorageFolder> =
        DownloadStorage.volumeFolders(application).filter { it.path != DownloadStorage.folder(application)?.absolutePath }
    val cacheChoices: List<StorageFolder> = DownloadStorage.cacheVolumeFolders(application)

    // The first read is the screen's: it calls refresh() each time it is shown.
    init {
        viewModelScope.launch {
            host.events.stateReports.collect { readSettings() }
        }
        viewModelScope.launch {
            host.events.appEvents.collect { event ->
                when (event) {
                    is AppEvent.RadioStatus -> {
                        radio = RadioStatus(event.busy, event.seededBy, event.notice)
                        Log.i(TAG, "settings: radio status busy=${event.busy} seededBy=${event.seededBy} notice=${event.notice}")
                    }
                    // Caching and downloads change what the folders hold.
                    is AppEvent.DownloadActivity -> readStorage()
                    else -> Unit
                }
            }
        }
    }

    /** Everything again: the screen calls this each time it is shown. */
    fun refresh() {
        viewModelScope.launch {
            readSettings()
            radio = host.ask("radio status") { it.discover.radioStatus() } ?: radio
            decoder = host.ask("decoder status") { it.app.decoderStatus() } ?: decoder
            Log.i(TAG, "settings: decoder present=${decoder?.present} path=${decoder?.path} message=${decoder?.message}")
            readStorage()
            readYtDlpVersion()
        }
    }

    // --- playback (player setters, T6) ---

    fun setGapless(on: Boolean) = playerSetting("setGapless($on)") { it.player.setGapless(on) }

    fun setTrimSilence(on: Boolean) = playerSetting("setTrimSilence($on)") { it.player.setTrimSilence(on) }

    fun setNormalize(on: Boolean) = playerSetting("setNormalize($on)") { it.player.setNormalize(on) }

    fun setTargetLufs(lufs: Float) = playerSetting("setTargetLufs($lufs)") { it.player.setTargetLufs(lufs) }

    fun setVolumeCeiling(db: Float) = playerSetting("setVolumeCeiling($db)") { it.player.setVolumeCeiling(db) }

    fun setKeepAbandoned(on: Boolean) = playerSetting("setKeepAbandoned($on)") { it.player.setKeepAbandoned(on) }

    /** The setter, then a state request: its report re-reads `settings()`. */
    private fun playerSetting(what: String, setter: (CoreServices) -> Unit) {
        Log.i(TAG, "settings: $what")
        host.call { core ->
            setter(core)
            core.player.requestPlayerState()
        }
    }

    // --- radio ---

    fun setAutoplayRadio(on: Boolean) {
        Log.i(TAG, "settings: setAutoplayRadio($on)")
        viewModelScope.launch {
            radio = host.ask("autoplay radio") { core ->
                core.discover.setAutoplayRadio(on)
                core.discover.radioStatus()
            } ?: radio
            Log.i(TAG, "settings: radioStatus busy=${radio?.busy} seededBy=${radio?.seededBy} notice=${radio?.notice}")
            readSettings()
        }
    }

    // --- storage ---

    /** Null: the default folder. Files already downloaded stay where they are. */
    fun setDownloadFolder(path: String?) {
        Log.i(TAG, "settings: setDownloadFolder($path)")
        moveReport = null
        viewModelScope.launch {
            val report = host.ask("download folder") { it.downloads.setDownloadFolder(path) } ?: return@launch
            downloadFolder = report
            logFolder("download folder set", report)
            readSettings()
        }
    }

    fun moveDownloads() {
        Log.i(TAG, "settings: moveDownloads()")
        moving = true
        viewModelScope.launch {
            // A disk walk: off the command thread, so the player's commands do not wait.
            moveReport = host.ask("move downloads", host.searchDispatcher) { it.downloads.moveDownloads() } ?: moveReport
            moveReport?.let {
                Log.i(TAG, "settings: moveDownloads moved=${it.moved} skipped=${it.skipped} failed=${it.failed} problems=${it.problems}")
            }
            moving = false
            readStorage()
        }
    }

    /** Null: the default folder. The core moves what is cached along with it. */
    fun setCacheFolder(path: String?) {
        Log.i(TAG, "settings: setCacheFolder($path)")
        moving = true
        viewModelScope.launch {
            // The core takes an existing folder, as a picker returns; the
            // per-volume `audio` folder is made here, like a picker's New folder.
            path?.let { withContext(Dispatchers.IO) { File(it).mkdirs() } }
            cacheMove = host.ask("cache folder", host.searchDispatcher) { it.downloads.setCacheFolder(path) } ?: cacheMove
            cacheMove?.let {
                Log.i(TAG, "settings: setCacheFolder moved=${it.moved} dropped=${it.dropped}")
                cacheFolder = it.folder
                logFolder("cache folder set", it.folder)
            }
            moving = false
            readSettings()
            readStorage()
        }
    }

    fun setCacheLimit(bytes: ULong) {
        Log.i(TAG, "settings: setAudioCacheLimit($bytes)")
        viewModelScope.launch {
            val stats = host.ask("cache limit") { it.downloads.setAudioCacheLimit(bytes) } ?: return@launch
            cacheStats = stats
            limitAnswer = LimitAnswer(bytes, stats.limitBytes)
            Log.i(TAG, "settings: setAudioCacheLimit asked=$bytes accepted=${stats.limitBytes} used=${stats.usedBytes}")
            readSettings()
        }
    }

    fun clearCache() {
        Log.i(TAG, "settings: clearAudioCache()")
        viewModelScope.launch {
            cacheStats = host.ask("clear cache") { it.downloads.clearAudioCache() } ?: cacheStats
            Log.i(TAG, "settings: clearAudioCache used=${cacheStats?.usedBytes} limit=${cacheStats?.limitBytes}")
            readStorage()
        }
    }

    // --- library transfer ---

    /** [target] is the document the user created for it. */
    fun exportLibrary(target: Uri) {
        Log.i(TAG, "settings: exportLibrary($target)")
        transferring = true
        viewModelScope.launch {
            val summary = host.exportTo(app, target) { core, path -> core.app.exportLibrary(path) }
            transferring = false
            summary ?: return@launch
            Log.i(TAG, "settings: exported tracks=${summary.tracks} playlists=${summary.playlists} skippedLocal=${summary.skippedLocal}")
            app.toast(app.exportedMessage(summary))
        }
    }

    /**
     * [source] is the document the user opened, copied to the cache first;
     * the core keeps nothing of the file, so the copy is removed afterwards.
     */
    fun importLibraryFile(source: Uri) {
        Log.i(TAG, "settings: importLibraryFile($source)")
        transferring = true
        viewModelScope.launch {
            val summary =
                try {
                    withTransferFile(app, "import") { file ->
                        withContext(Dispatchers.IO) {
                            val input = app.contentResolver.openInputStream(source) ?: throw IOException("no stream for $source")
                            input.use { from -> file.outputStream().use { to -> from.copyTo(to) } }
                        }
                        host.ask("import library file", host.searchDispatcher) { it.app.importLibraryFile(file.absolutePath) }
                    }
                } catch (e: IOException) {
                    Log.w(TAG, "settings: import file unreadable: ${e.message}")
                    host.events.commandFailed(app.getString(R.string.transfer_unreadable))
                    null
                }
            transferring = false
            summary ?: return@launch
            Log.i(
                TAG,
                "settings: imported tracksAdded=${summary.tracksAdded} tracksUpdated=${summary.tracksUpdated} " +
                    "playlistsCreated=${summary.playlistsCreated} playlistsReplaced=${summary.playlistsReplaced} " +
                    "skippedLocal=${summary.skippedLocal}",
            )
            app.toast(app.importedMessage(summary))
        }
    }

    // --- yt-dlp ---

    fun updateYtDlp() {
        Log.i(TAG, "settings: yt-dlp Update now")
        viewModelScope.launch {
            // Network and disk; youtubedl-android's own call.
            withContext(Dispatchers.IO) { RuntimeSetup.updateYtDlp(app, "manual") }
            readYtDlpVersion()
        }
    }

    // --- reads ---

    private suspend fun readSettings() {
        val read = host.ask("settings") { it.app.settings() } ?: return
        settings = read
        Log.i(
            TAG,
            "settings: read gapless=${read.gapless} trimSilence=${read.trimSilence} " +
                "normalize=${read.normalizeLoudness} targetLufs=${read.targetLufs} " +
                "ceilingDb=${read.volumeCeilingDb} keepAbandoned=${read.keepAbandoned} " +
                "autoplayRadio=${read.autoplayRadio} cacheLimit=${read.audioCacheLimitBytes} " +
                "downloadFolder=${read.downloadFolder} cacheFolder=${read.cacheFolder}",
        )
    }

    private suspend fun readStorage() {
        downloadFolder = host.ask("download folder") { it.downloads.downloadFolder() } ?: downloadFolder
        cacheFolder = host.ask("cache folder") { it.downloads.cacheFolder() } ?: cacheFolder
        cacheStats = host.ask("cache stats") { it.downloads.audioCacheStats() } ?: cacheStats
        downloadFolder?.let { logFolder("download folder", it) }
        cacheFolder?.let { logFolder("cache folder", it) }
        Log.i(TAG, "settings: cache stats used=${cacheStats?.usedBytes} limit=${cacheStats?.limitBytes}")
    }

    private suspend fun readYtDlpVersion() {
        val (version, name) = withContext(Dispatchers.IO) {
            val youtubeDL = YoutubeDL.getInstance()
            youtubeDL.version(app) to youtubeDL.versionName(app)
        }
        ytDlpVersion = version
        ytDlpVersionName = name
        Log.i(TAG, "settings: yt-dlp version=$ytDlpVersion versionName=$ytDlpVersionName last=${lastYtDlpUpdate.value}")
    }

    private fun logFolder(what: String, folder: FolderReport) {
        Log.i(TAG, "settings: $what ${folder.path} default=${folder.isDefault} files=${folder.fileCount} used=${folder.usedBytes}")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}

// --- library transfer, shared with PlaylistViewModel ---

/** What a created export document is typed as: `.musicapp` has no registered type. */
internal const val MUSICAPP_MIME = "application/octet-stream"

/**
 * An export into [target], a document the user created: [write] has the
 * core write a file in the cache, which is copied into [target] and removed.
 * Null if it did not happen, with the reason already in the snackbar; the
 * document, empty then, is removed as well where its provider allows.
 */
internal suspend fun CoreHost.exportTo(
    app: Application,
    target: Uri,
    write: (CoreServices, String) -> ExportSummary,
): ExportSummary? {
    val summary =
        try {
            withTransferFile(app, "export") { file ->
                ask("export library file", searchDispatcher) { write(it, file.absolutePath) }?.also {
                    withContext(Dispatchers.IO) {
                        val output = app.contentResolver.openOutputStream(target, "wt") ?: throw IOException("no stream for $target")
                        output.use { to -> file.inputStream().use { from -> from.copyTo(to) } }
                    }
                }
            }
        } catch (e: IOException) {
            Log.w("MusicApp", "export: could not save to $target: ${e.message}")
            events.commandFailed(app.getString(R.string.transfer_unwritable))
            null
        }
    if (summary == null) withContext(Dispatchers.IO) { discardDocument(app, target) }
    return summary
}

/** [block] with a new file in the cache, removed afterwards whatever happens. */
private suspend fun <T> withTransferFile(app: Application, prefix: String, block: suspend (File) -> T): T {
    val file = withContext(Dispatchers.IO) { File.createTempFile(prefix, ".musicapp", app.cacheDir) }
    try {
        return block(file)
    } finally {
        withContext(NonCancellable + Dispatchers.IO) { file.delete() }
    }
}

private fun discardDocument(app: Application, document: Uri) {
    try {
        DocumentsContract.deleteDocument(app.contentResolver, document)
    } catch (e: Exception) {
        Log.w("MusicApp", "export: empty document $document left in place: $e")
    }
}

/** The desktop's words (src/lib/transfer.svelte.ts). */
internal fun Context.exportedMessage(summary: ExportSummary): String {
    val exported = getString(
        R.string.transfer_exported,
        resources.getQuantityString(R.plurals.transfer_tracks, summary.tracks.toInt(), summary.tracks.toInt()),
        resources.getQuantityString(R.plurals.transfer_playlists, summary.playlists.toInt(), summary.playlists.toInt()),
    )
    if (summary.skippedLocal == 0UL) return exported
    val skipped = summary.skippedLocal.toInt()
    return "$exported ${resources.getQuantityString(R.plurals.transfer_local_left_out, skipped, skipped)}"
}

internal fun Context.importedMessage(summary: ImportSummary): String =
    getString(
        R.string.transfer_imported,
        resources.getQuantityString(R.plurals.transfer_new_tracks, summary.tracksAdded.toInt(), summary.tracksAdded.toInt()),
        summary.tracksUpdated.toInt(),
        resources.getQuantityString(R.plurals.transfer_new_playlists, summary.playlistsCreated.toInt(), summary.playlistsCreated.toInt()),
        summary.playlistsReplaced.toInt(),
    )
