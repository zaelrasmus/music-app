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
import uniffi.music_ffi.Collection
import uniffi.music_ffi.Expansion
import uniffi.music_ffi.ProviderInfo
import uniffi.music_ffi.SearchKind

/** A provider and one of the collection kinds it can be searched for (playlists, artists). */
internal data class CollectionSource(val provider: ProviderInfo, val kind: SearchKind)

internal sealed interface CollectionResults {
    data object Idle : CollectionResults

    data object Loading : CollectionResults

    class Found(val collections: List<Collection>) : CollectionResults

    data object Failed : CollectionResults
}

/**
 * Importing a provider's playlist (T18): `searchCollections`, then
 * `expandCollection` for the one opened, both yt-dlp runs on the search
 * threads. Import is the desktop's: `saveRemoteTracks` for the expanded
 * tracks, then `importPlaylist` named after the collection.
 */
internal class ImportViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost
    private val app = application

    var query by mutableStateOf("")
        private set

    /** The core's providers, each kind they list other than single tracks. */
    var sources by mutableStateOf<List<CollectionSource>>(emptyList())
        private set
    var source by mutableStateOf<CollectionSource?>(null)
        private set
    var results by mutableStateOf<CollectionResults>(CollectionResults.Idle)
        private set

    /** The collection being looked at; null shows the search. */
    var opened by mutableStateOf<Collection?>(null)
        private set

    /** Null while [opened] expands, or if the core refused. */
    var expansion by mutableStateOf<Expansion?>(null)
        private set

    var importing by mutableStateOf(false)
        private set

    private var running: Job? = null

    init {
        viewModelScope.launch {
            host.services.filterNotNull().first()
            val providers = host.ask("list providers") { it.discover.listProviders() } ?: emptyList()
            sources = providers.flatMap { info -> info.kinds.filter { it != SearchKind.TRACK }.map { CollectionSource(info, it) } }
            source = sources.firstOrNull()
            Log.i(TAG, "import sources: ${sources.map { "${it.provider.name}/${it.kind}" }}")
        }
    }

    fun type(text: String) {
        query = text
    }

    fun choose(newSource: CollectionSource) {
        if (newSource == source) return
        source = newSource
        search()
    }

    fun search() {
        val target = source ?: return
        val text = query
        running?.cancel()
        if (text.isBlank()) {
            results = CollectionResults.Idle
            return
        }
        results = CollectionResults.Loading
        running =
            viewModelScope.launch {
                val started = System.currentTimeMillis()
                val found =
                    host.ask("search collections", host.searchDispatcher) {
                        it.playlists.searchCollections(target.provider.id, target.kind, text)
                    }
                Log.i(
                    TAG,
                    "collections ${target.provider.name}/${target.kind} \"$text\": " +
                        "${found?.map { "${it.title}(${it.itemCount})" } ?: "refused"} in ${System.currentTimeMillis() - started}ms",
                )
                results = found?.let { CollectionResults.Found(it) } ?: CollectionResults.Failed
            }
    }

    fun open(collection: Collection) {
        opened = collection
        expansion = null
        running?.cancel()
        running =
            viewModelScope.launch {
                val started = System.currentTimeMillis()
                val expanded =
                    host.ask("expand collection", host.searchDispatcher) {
                        it.playlists.expandCollection(collection.provider, collection.kind, collection.url)
                    }
                Log.i(
                    TAG,
                    "expanded \"${collection.title}\": ${expanded?.tracks?.size ?: "refused"} tracks " +
                        "in ${System.currentTimeMillis() - started}ms",
                )
                if (expanded == null) opened = null else expansion = expanded
            }
    }

    fun close() {
        running?.cancel()
        opened = null
        expansion = null
    }

    fun import(onImported: (Long) -> Unit) {
        val expanded = expansion ?: return
        val collection = expanded.collection
        importing = true
        viewModelScope.launch {
            val playlist =
                host.ask("import playlist") { services ->
                    val ids = services.discover.saveRemoteTracks(expanded.tracks)
                    services.playlists.importPlaylist(collection.title, collection.provider, collection.url, ids)
                }
            importing = false
            playlist ?: return@launch
            Log.i(TAG, "imported \"${playlist.name}\" as playlist ${playlist.id}: ${playlist.trackCount} tracks from ${playlist.sourceUrl}")
            app.toast(app.resources.getQuantityString(R.plurals.import_done, playlist.trackCount.toInt(), playlist.name, playlist.trackCount.toInt()))
            onImported(playlist.id)
        }
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
