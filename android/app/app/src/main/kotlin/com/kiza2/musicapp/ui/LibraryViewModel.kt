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
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.ArtistGroup
import uniffi.music_ffi.Direction
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.Sort
import uniffi.music_ffi.Track

internal enum class LibraryMode { TRACKS, ARTISTS }

/** The core's last `ScanProgress`; zeros between Rescan and the first one. */
internal class ScanState(val done: ULong, val total: ULong, val file: String?)

/**
 * The library tab's state (T17), kept while the tab is on the back stack so
 * its list (and so its scroll position) survives the full player and other
 * tabs. Lists come from the core as it orders them: `queryLibrary` with the
 * chosen [Sort] and [Direction], or `groupTracksByArtist`; nothing is
 * re-sorted or filtered here (S5).
 */
internal class LibraryViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost

    var mode by mutableStateOf(LibraryMode.TRACKS)
        private set
    var sort by mutableStateOf(Sort.AUTO)
        private set
    var direction by mutableStateOf(Direction.ASC)
        private set

    /** Null until the first load. */
    var tracks by mutableStateOf<List<Track>?>(null)
        private set
    var groups by mutableStateOf<List<ArtistGroup>?>(null)
        private set

    /** Non-null while a scan runs. */
    var scan by mutableStateOf<ScanState?>(null)
        private set

    val editor = TrackEditor(host, viewModelScope, onSaved = ::refresh)

    private val contextName = application.getString(R.string.context_library)
    private var load: Job? = null

    init {
        viewModelScope.launch {
            host.services.filterNotNull().first()
            refresh()
        }
        viewModelScope.launch {
            host.events.appEvents.collect { event ->
                when (event) {
                    is AppEvent.ScanProgress -> scan = ScanState(event.done, event.total, event.file)
                    is AppEvent.ScanFinished -> {
                        scan = null
                        refresh()
                    }
                    else -> Unit
                }
            }
        }
    }

    fun showMode(newMode: LibraryMode) {
        mode = newMode
        refresh()
    }

    fun sortBy(newSort: Sort, newDirection: Direction) {
        sort = newSort
        direction = newDirection
        refresh()
    }

    fun rescan() {
        scan = ScanState(0u, 0u, null)
        host.rescan(
            onDone = {
                viewModelScope.launch {
                    scan = null
                    refresh()
                }
            },
        )
    }

    /** Plays the list as shown, from [index], as the desktop's library view does. */
    fun play(ids: List<Long>, index: Int) {
        host.call { it.player.playQueue(ids, index.toUInt(), contextName) }
    }

    fun playNext(track: Track) = host.call { it.player.playNext(track.id) }

    fun addToQueue(track: Track) = host.call { it.player.addToQueue(track.id) }

    fun refresh() {
        val services = host.services.value ?: return
        val chosenMode = mode
        val chosenSort = sort
        val chosenDirection = direction
        load?.cancel()
        load =
            viewModelScope.launch {
                try {
                    when (chosenMode) {
                        LibraryMode.TRACKS -> {
                            val rows =
                                withContext(host.dispatcher) {
                                    services.library.queryLibrary(sort = chosenSort, direction = chosenDirection)
                                }
                            Log.i(TAG, "library: ${rows.size} tracks by $chosenSort $chosenDirection")
                            tracks = rows
                        }
                        LibraryMode.ARTISTS -> {
                            val rows = withContext(host.dispatcher) { services.library.groupTracksByArtist() }
                            Log.i(TAG, "library: ${rows.size} artists")
                            groups = rows
                        }
                    }
                } catch (e: FfiException) {
                    Log.w(TAG, "library load refused: ${e.message}")
                    host.events.commandFailed(e.message ?: e.toString())
                }
            }
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
