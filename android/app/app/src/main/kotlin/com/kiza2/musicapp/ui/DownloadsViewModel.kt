package com.kiza2.musicapp.ui

import android.app.Application
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.kiza2.musicapp.MusicApp
import com.kiza2.musicapp.R
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.DownloadJob
import uniffi.music_ffi.DownloadSnapshot
import uniffi.music_ffi.FolderReport

/**
 * The downloads list (T18): the core's download activity (jobs, the groups
 * a playlist download makes, background caching), first read with
 * `downloadActivity` and then replaced by each `DownloadActivity` event,
 * which always carries the whole snapshot. The worker, its order and what
 * may be queued are the core's; this sends cancel, clear finished and
 * delete. The folder is `downloadFolder`, read again as files come and go.
 */
internal class DownloadsViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost
    private val app = application

    /** Null until the first read. */
    var snapshot by mutableStateOf<DownloadSnapshot?>(null)
        private set
    var folder by mutableStateOf<FolderReport?>(null)
        private set

    init {
        viewModelScope.launch {
            host.services.filterNotNull().first()
            snapshot = host.ask("download activity") { it.downloads.downloadActivity() }
            readFolder()
        }
        viewModelScope.launch {
            host.events.appEvents.collect { event ->
                if (event is AppEvent.DownloadActivity) {
                    snapshot = DownloadSnapshot(event.jobs, event.groups, event.caching)
                    readFolder()
                }
            }
        }
    }

    fun cancel(job: DownloadJob) {
        Log.i(TAG, "downloads: cancelDownload(${job.id}) track ${job.trackId}")
        host.call { it.downloads.cancelDownload(job.id) }
    }

    fun clearFinished() {
        Log.i(TAG, "downloads: clearFinishedDownloads()")
        host.call { it.downloads.clearFinishedDownloads() }
    }

    fun deleteFile(job: DownloadJob) {
        viewModelScope.launch {
            host.ask("delete download") { it.downloads.deleteDownload(job.trackId) } ?: return@launch
            Log.i(TAG, "downloads: deleteDownload(${job.trackId}) done")
            app.confirm(R.string.confirm_download_deleted, job.title)
            readFolder()
        }
    }

    private suspend fun readFolder() {
        folder = host.ask("download folder") { it.downloads.downloadFolder() } ?: folder
        Log.i(TAG, "downloads: folder ${folder?.path} files=${folder?.fileCount} used=${folder?.usedBytes}")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
