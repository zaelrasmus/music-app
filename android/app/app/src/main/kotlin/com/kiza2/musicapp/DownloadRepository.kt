package com.kiza2.musicapp

import uniffi.music_ffi.CacheMove
import uniffi.music_ffi.CacheStats
import uniffi.music_ffi.Core
import uniffi.music_ffi.DownloadSnapshot
import uniffi.music_ffi.FolderReport
import uniffi.music_ffi.MoveReport

/**
 * The downloads group of [Core] (T10): one method per desktop downloads,
 * download, download_dir and audio_cache command, each forwarding to the core
 * method of the same name. No logic of its own; failures arrive as
 * [uniffi.music_ffi.FfiException] carrying the core's message.
 *
 * Threading: every call except [downloadActivity], [cancelDownload],
 * [clearFinishedDownloads], [audioCacheStats] and [setAudioCacheLimit] blocks
 * the calling thread on the core's runtime or the disk, and the folder calls
 * first wait for the saved folders to be restored, so never call them from
 * the main thread.
 *
 * Downloads run in the core's worker, one at a time; progress arrives as
 * `AppEvent.DownloadActivity`, the same snapshot [downloadActivity] returns.
 */
class DownloadRepository(private val core: Core) {
    // --- the download queue ---

    fun downloadActivity(): DownloadSnapshot = core.downloadActivity()

    fun downloadTrack(trackId: Long) = core.downloadTrack(trackId)

    fun downloadPlaylist(playlistId: Long): ULong = core.downloadPlaylist(playlistId)

    fun cancelDownload(jobId: ULong) = core.cancelDownload(jobId)

    fun clearFinishedDownloads() = core.clearFinishedDownloads()

    fun deleteDownload(trackId: Long) = core.deleteDownload(trackId)

    // --- folders ---

    fun downloadFolder(): FolderReport = core.downloadFolder()

    fun setDownloadFolder(path: String?): FolderReport = core.setDownloadFolder(path)

    fun moveDownloads(): MoveReport = core.moveDownloads()

    fun cacheFolder(): FolderReport = core.cacheFolder()

    fun setCacheFolder(path: String?): CacheMove = core.setCacheFolder(path)

    // --- the streaming cache ---

    fun audioCacheStats(): CacheStats = core.audioCacheStats()

    fun setAudioCacheLimit(limitBytes: ULong): CacheStats = core.setAudioCacheLimit(limitBytes)

    fun clearAudioCache(): CacheStats = core.clearAudioCache()

    fun cachedTrackIds(): List<Long> = core.cachedTrackIds()
}
