package com.kiza2.musicapp

import uniffi.music_ffi.Core
import uniffi.music_ffi.DecoderStatus
import uniffi.music_ffi.ExportSummary
import uniffi.music_ffi.ImportSummary
import uniffi.music_ffi.Settings

/**
 * The app-wide group of [Core] (T11): one method per desktop covers command,
 * the desktop's `settings` command, its `decoder_status` command and its
 * transfer commands (library-transfer T5), each forwarding to the core
 * method of the same name. No logic of its own;
 * failures arrive as [uniffi.music_ffi.FfiException] carrying the core's
 * message. The radio commands the desktop keeps with its settings are in
 * [DiscoverRepository].
 *
 * Threading: [setPlaylistCover], [clearPlaylistCover], [exportLibrary],
 * [exportPlaylist] and [importLibraryFile] block the calling thread on the
 * core's runtime (database and disk), so never call them from the main
 * thread.
 *
 * A playlist's or track's `coverKey` names a file in [coverDir]. Covers
 * nothing points at any more are removed by the core: once at startup and
 * after every scan.
 */
class AppRepository(private val core: Core) {
    // --- covers ---

    fun coverDir(): String = core.coverDir()

    /** Copies the image at [path] into the cover store; the file itself is not kept. */
    fun setPlaylistCover(playlistId: Long, path: String) = core.setPlaylistCover(playlistId, path)

    fun clearPlaylistCover(playlistId: Long) = core.clearPlaylistCover(playlistId)

    // --- settings ---

    fun settings(): Settings = core.settings()

    // --- transfer ---

    /** Writes the whole library to the file at [path] (a `.musicapp` zip). */
    fun exportLibrary(path: String): ExportSummary = core.exportLibrary(path)

    fun exportPlaylist(playlistId: Long, path: String): ExportSummary = core.exportPlaylist(playlistId, path)

    /** Merges the export at [path] into the library; the file itself is not kept. */
    fun importLibraryFile(path: String): ImportSummary = core.importLibraryFile(path)

    // --- decoder ---

    fun decoderStatus(): DecoderStatus = core.decoderStatus()
}
