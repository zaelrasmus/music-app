package com.kiza2.musicapp.ui

import android.app.Application
import android.net.Uri
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.MusicApp
import com.kiza2.musicapp.R
import java.io.File
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.PlaylistDetail
import uniffi.music_ffi.Track

/**
 * One playlist (T18): `getPlaylist` with no sort, so its tracks come in the
 * core's own order, and every change to it a core call followed by a fresh
 * read. Playing is the core's `playQueue` from the tapped row with the
 * playlist's name as the context, then `markPlaylistPlayed`, as on desktop.
 * Reordering sends the target position (one up or down) to
 * `reorderPlaylistTrack`; the core moves and shifts the rest. Export is
 * the core's `exportPlaylist` into a document the user created
 * ([exportTo], shared with Settings).
 */
internal class PlaylistViewModel(application: Application, saved: SavedStateHandle) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost
    private val app = application

    val playlistId: Long = checkNotNull(saved.get<Long>(PLAYLIST_ID_ARG))

    /** Null until the first load. */
    var detail by mutableStateOf<PlaylistDetail?>(null)
        private set

    private var load: Job? = null
    private var exporting = false

    init {
        viewModelScope.launch {
            host.services.filterNotNull().first()
            refresh()
        }
        // A download finishing changes a track's state, which its row menu reads.
        viewModelScope.launch {
            host.events.appEvents.collect { if (it is AppEvent.DownloadActivity) refresh() }
        }
    }

    fun refresh() {
        load?.cancel()
        load =
            viewModelScope.launch {
                val read = host.ask("open playlist") { it.playlists.getPlaylist(playlistId) } ?: return@launch
                Log.i(TAG, "playlist $playlistId \"${read.playlist.name}\" cover=${read.playlist.coverKey} tracks=${read.tracks.map { it.id }}")
                detail = read
            }
    }

    fun play(index: Int) {
        val shown = detail ?: return
        val ids = shown.tracks.map { it.id }
        val name = shown.playlist.name
        host.call { services ->
            services.player.playQueue(ids, index.toUInt(), name)
            services.playlists.markPlaylistPlayed(playlistId)
            Log.i(TAG, "playlist $playlistId played from $index as \"$name\"")
        }
    }

    /** [toPosition] is the row's place in the list as shown, one up or down. */
    fun move(track: Track, toPosition: Int) =
        change("reorder playlist") {
            it.playlists.reorderPlaylistTrack(playlistId, track.id, toPosition.toLong())
            Log.i(TAG, "playlist $playlistId: track ${track.id} moved to $toPosition")
        }

    fun remove(track: Track) =
        change("remove from playlist") {
            it.playlists.removeTrackFromPlaylist(playlistId, track.id)
            Log.i(TAG, "playlist $playlistId: track ${track.id} removed")
        }

    fun rename(name: String) =
        change("rename playlist") {
            it.playlists.renamePlaylist(playlistId, name)
            Log.i(TAG, "playlist $playlistId renamed to \"$name\"")
        }

    fun delete(onDeleted: () -> Unit) {
        viewModelScope.launch {
            host.ask("delete playlist") { it.playlists.deletePlaylist(playlistId) } ?: return@launch
            Log.i(TAG, "playlist $playlistId deleted")
            onDeleted()
        }
    }

    fun clearCover() =
        change("clear playlist cover") {
            it.app.clearPlaylistCover(playlistId)
            Log.i(TAG, "playlist $playlistId cover cleared")
        }

    /**
     * The photo picker's image, copied to the app's cache because the core
     * reads a path, not a content URI; the core copies it into its cover
     * store, so the copy is removed afterwards.
     */
    fun setCover(image: Uri) {
        viewModelScope.launch {
            val copy = File(app.cacheDir, PICKED_COVER)
            try {
                withContext(Dispatchers.IO) {
                    val input = app.contentResolver.openInputStream(image) ?: throw IOException("no stream for $image")
                    input.use { from -> copy.outputStream().use { to -> from.copyTo(to) } }
                }
            } catch (e: IOException) {
                Log.w(TAG, "picked cover unreadable: ${e.message}")
                host.events.commandFailed(app.getString(R.string.playlist_cover_unreadable))
                return@launch
            }
            host.ask("set playlist cover") {
                it.app.setPlaylistCover(playlistId, copy.absolutePath)
                Log.i(TAG, "playlist $playlistId cover set from $image (${copy.length()} bytes)")
            }
            withContext(Dispatchers.IO) { copy.delete() }
            refresh()
        }
    }

    /** [target] is the document the user created for it; one export at a time. */
    fun export(target: Uri) {
        if (exporting) return
        exporting = true
        viewModelScope.launch {
            val summary = host.exportTo(app, target) { core, path -> core.app.exportPlaylist(playlistId, path) }
            exporting = false
            summary ?: return@launch
            Log.i(TAG, "playlist $playlistId exported to $target: tracks=${summary.tracks} skippedLocal=${summary.skippedLocal}")
            app.toast(app.exportedMessage(summary))
        }
    }

    fun download() {
        viewModelScope.launch {
            val queued = host.ask("download playlist") { it.downloads.downloadPlaylist(playlistId) } ?: return@launch
            Log.i(TAG, "playlist $playlistId: $queued downloads queued")
            app.toast(app.resources.getQuantityString(R.plurals.playlist_downloads_queued, queued.toInt(), queued.toInt()))
        }
    }

    private fun change(what: String, block: (CoreServices) -> Unit) {
        viewModelScope.launch {
            host.ask(what, block = block)
            refresh()
        }
    }

    companion object {
        const val PLAYLIST_ID_ARG = "playlistId"
        private const val TAG = "MusicApp"
        private const val PICKED_COVER = "picked-playlist-cover"
    }
}
