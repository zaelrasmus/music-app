package com.kiza2.musicapp.ui

import android.app.Application
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.kiza2.musicapp.MusicApp
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import uniffi.music_ffi.Direction
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.PlaylistSort

/**
 * The playlists tab's list (T18): `listPlaylists` in the order the core
 * gives for the chosen [PlaylistSort] and [Direction] (both null: the core's
 * default), and create, rename and delete. Nothing is re-sorted here (S5);
 * after each change the list is read again.
 */
internal class PlaylistsViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost

    var sort by mutableStateOf<PlaylistSort?>(null)
        private set
    var direction by mutableStateOf<Direction?>(null)
        private set

    /** Null until the first load. */
    var playlists by mutableStateOf<List<Playlist>?>(null)
        private set

    private var load: Job? = null

    init {
        viewModelScope.launch {
            host.services.filterNotNull().first()
            refresh()
        }
    }

    fun sortBy(newSort: PlaylistSort?, newDirection: Direction?) {
        sort = newSort
        direction = newDirection
        refresh()
    }

    fun refresh() {
        val chosenSort = sort
        val chosenDirection = direction
        load?.cancel()
        load =
            viewModelScope.launch {
                val rows = host.ask("list playlists") { it.playlists.listPlaylists(chosenSort, chosenDirection) } ?: return@launch
                Log.i(TAG, "playlists: ${rows.map { "${it.id}:${it.name}(${it.trackCount})" }} by $chosenSort $chosenDirection")
                playlists = rows
            }
    }

    fun create(name: String, onCreated: (Playlist) -> Unit) {
        viewModelScope.launch {
            val created = host.ask("create playlist") { it.playlists.createPlaylist(name) } ?: return@launch
            Log.i(TAG, "playlist created: ${created.id} \"${created.name}\"")
            refresh()
            onCreated(created)
        }
    }

    fun rename(playlist: Playlist, name: String) {
        viewModelScope.launch {
            host.ask("rename playlist") { it.playlists.renamePlaylist(playlist.id, name) } ?: return@launch
            Log.i(TAG, "playlist renamed: ${playlist.id} \"${playlist.name}\" -> \"$name\"")
            refresh()
        }
    }

    fun delete(playlist: Playlist) {
        viewModelScope.launch {
            host.ask("delete playlist") { it.playlists.deletePlaylist(playlist.id) } ?: return@launch
            Log.i(TAG, "playlist deleted: ${playlist.id} \"${playlist.name}\"")
            refresh()
        }
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
