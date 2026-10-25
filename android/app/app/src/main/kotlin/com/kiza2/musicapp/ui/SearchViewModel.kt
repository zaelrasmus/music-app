package com.kiza2.musicapp.ui

import android.app.Application
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.MusicApp
import com.kiza2.musicapp.R
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.ProviderInfo
import uniffi.music_ffi.Provider
import uniffi.music_ffi.SearchKind
import uniffi.music_ffi.SearchResult
import uniffi.music_ffi.Track

/** Where a search goes: the library, a provider the core lists, or YouTube Music. */
internal sealed interface SearchSource {
    data object Library : SearchSource

    data class Remote(val provider: ProviderInfo) : SearchSource

    /** The core's own YouTube Music search (`searchYtMusic`), next to YouTube. */
    data object YtMusic : SearchSource
}

internal sealed interface SearchResults {
    data object Idle : SearchResults

    data object Loading : SearchResults

    class Local(val tracks: List<Track>) : SearchResults

    class Remote(val results: List<SearchResult>) : SearchResults

    /** The core's message, as it gave it. */
    class Failed(val message: String) : SearchResults
}

/**
 * The search tab's state (T17). The library is searched as the user types
 * (a short pause first, as on desktop: presentation timing only); a
 * provider search runs yt-dlp for seconds, so only on submit or a change of
 * source. Ranking, saving and the results are the core's (S5).
 */
internal class SearchViewModel(application: Application) : AndroidViewModel(application) {
    private val host = (application as MusicApp).coreHost

    var query by mutableStateOf("")
        private set

    /** Library first, then the core's providers that search tracks, YouTube Music after YouTube. */
    var sources by mutableStateOf<List<SearchSource>>(listOf(SearchSource.Library))
        private set
    var source by mutableStateOf<SearchSource>(SearchSource.Library)
        private set
    var results by mutableStateOf<SearchResults>(SearchResults.Idle)
        private set

    val editor = TrackEditor(host, viewModelScope, onSaved = { search(debounce = false) })

    private val libraryContext = application.getString(R.string.context_library)
    private var running: Job? = null

    init {
        viewModelScope.launch {
            val services = host.services.filterNotNull().first()
            val providers =
                try {
                    withContext(host.dispatcher) { services.discover.listProviders() }
                } catch (e: FfiException) {
                    Log.w(TAG, "providers refused: ${e.message}")
                    emptyList()
                }
            sources =
                listOf(SearchSource.Library) +
                    providers
                        .filter { SearchKind.TRACK in it.kinds }
                        .flatMap { info ->
                            val remote = SearchSource.Remote(info)
                            if (info.id == Provider.YOU_TUBE) listOf(remote, SearchSource.YtMusic) else listOf(remote)
                        }
            Log.i(TAG, "search sources: ${providers.map { it.name }} + YouTube Music")
        }
    }

    fun type(text: String) {
        query = text
        if (source == SearchSource.Library) search(debounce = true)
    }

    fun submit() = search(debounce = false)

    fun choose(newSource: SearchSource) {
        if (newSource == source) return
        source = newSource
        results = SearchResults.Idle
        search(debounce = false)
    }

    fun clear() {
        query = ""
        running?.cancel()
        results = SearchResults.Idle
    }

    // --- library results: the rows shown play from the tapped one ---

    fun play(tracks: List<Track>, index: Int) {
        val ids = tracks.map { it.id }
        host.call { it.player.playQueue(ids, index.toUInt(), libraryContext) }
    }

    fun playNext(track: Track) = host.call { it.player.playNext(track.id) }

    fun addToQueue(track: Track) = host.call { it.player.addToQueue(track.id) }

    // --- remote results: saved first (idempotent in the core), as on desktop ---

    fun play(result: SearchResult, contextName: String) =
        host.call { services ->
            val id = save(services, result)
            services.player.playQueue(listOf(id), 0u, contextName)
        }

    fun playNext(result: SearchResult) = host.call { services -> services.player.playNext(save(services, result)) }

    fun addToQueue(result: SearchResult) = host.call { services -> services.player.addToQueue(save(services, result)) }

    private fun save(services: CoreServices, result: SearchResult): Long =
        services.discover.saveRemoteTrack(result).also {
            Log.i(TAG, "search: saved ${result.provider} ${result.remoteId} as track $it")
        }

    private fun search(debounce: Boolean) {
        running?.cancel()
        val text = query
        val target = source
        val services = host.services.value ?: return
        if (text.isBlank()) {
            results = SearchResults.Idle
            return
        }
        // A library search keeps the last rows while it runs (it is quick);
        // a provider search says it is working.
        if (target != SearchSource.Library) results = SearchResults.Loading
        running =
            viewModelScope.launch {
                if (debounce) delay(LIBRARY_DEBOUNCE_MS)
                val started = System.currentTimeMillis()
                results =
                    try {
                        when (target) {
                            SearchSource.Library ->
                                SearchResults.Local(
                                    withContext(host.dispatcher) { services.library.queryLibrary(search = text) },
                                )
                            is SearchSource.Remote ->
                                SearchResults.Remote(
                                    withContext(host.searchDispatcher) {
                                        services.discover.searchProvider(target.provider.id, text)
                                    },
                                )
                            SearchSource.YtMusic ->
                                SearchResults.Remote(
                                    withContext(host.searchDispatcher) { services.discover.searchYtMusic(text) },
                                )
                        }
                    } catch (e: FfiException) {
                        Log.w(TAG, "search refused: ${e.message}")
                        SearchResults.Failed(e.message ?: e.toString())
                    }
                val outcome =
                    when (val shown = results) {
                        is SearchResults.Local -> "${shown.tracks.size} results"
                        is SearchResults.Remote -> "${shown.results.size} results"
                        else -> "failed"
                    }
                val where =
                    when (target) {
                        SearchSource.Library -> "library"
                        is SearchSource.Remote -> target.provider.name
                        SearchSource.YtMusic -> "ytmusic"
                    }
                Log.i(TAG, "search $where \"$text\": $outcome in ${System.currentTimeMillis() - started}ms")
            }
    }

    private companion object {
        const val TAG = "MusicApp"

        /** As the desktop's library search box. */
        const val LIBRARY_DEBOUNCE_MS = 200L
    }
}
