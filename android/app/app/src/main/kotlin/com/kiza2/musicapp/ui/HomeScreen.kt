package com.kiza2.musicapp.ui

import android.util.Log
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import kotlinx.coroutines.withContext
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.Track

/**
 * Home, a stand-in until the library and search screens (T17): the core's
 * recently played tracks and its track list, each row playing its list from
 * that row. Reloaded when a scan finishes.
 */
@Composable
internal fun HomeScreen(host: CoreHost) {
    val services by host.services.collectAsStateWithLifecycle()
    val startupError by host.startupError.collectAsStateWithLifecycle()
    val ready = services
    when {
        startupError != null -> Message(stringResource(R.string.home_startup_failed, startupError ?: ""))
        ready == null ->
            Column(
                Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                CircularProgressIndicator()
                Text(stringResource(R.string.home_starting), modifier = Modifier.padding(top = 16.dp))
            }
        else -> HomeLists(host, ready)
    }
}

private class HomeRows(val recent: List<Track>, val tracks: List<Track>)

@Composable
private fun HomeLists(host: CoreHost, services: CoreServices) {
    var scans by remember { mutableIntStateOf(0) }
    LaunchedEffect(host) {
        host.events.appEvents.collect { if (it is AppEvent.ScanFinished) scans++ }
    }
    val rows by produceState<HomeRows?>(null, services, scans) {
        value =
            withContext(host.dispatcher) {
                try {
                    HomeRows(services.library.recentlyPlayed(RECENT_LIMIT), services.library.listTracks())
                } catch (e: FfiException) {
                    Log.w(TAG, "home lists: ${e.message}")
                    HomeRows(emptyList(), emptyList())
                }
            }
    }
    val loaded = rows ?: return
    if (loaded.recent.isEmpty() && loaded.tracks.isEmpty()) {
        Message(stringResource(R.string.home_empty))
        return
    }
    LazyColumn(Modifier.fillMaxSize()) {
        item {
            Text(
                stringResource(R.string.home_hint),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(16.dp),
            )
        }
        section(R.string.home_recent, "recent", loaded.recent, host, services)
        section(R.string.home_tracks, "tracks", loaded.tracks, host, services)
    }
}

private fun LazyListScope.section(
    title: Int,
    key: String,
    tracks: List<Track>,
    host: CoreHost,
    services: CoreServices,
) {
    if (tracks.isEmpty()) return
    item(key = key) {
        Text(
            stringResource(title),
            style = MaterialTheme.typography.titleMedium,
            modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
        )
    }
    val ids = tracks.map { it.id }
    itemsIndexed(tracks, key = { index, track -> "$key:$index:${track.id}" }) { index, track ->
        TrackRow(track, services) {
            host.call { it.player.playQueue(ids, index.toUInt()) }
        }
    }
}

@Composable
private fun TrackRow(track: Track, services: CoreServices, onClick: () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable(onClick = onClick).padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Cover(services.coverDir, track.coverKey, 40.dp)
        Column(Modifier.weight(1f)) {
            Text(track.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
            track.artist?.let {
                Text(
                    it,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
internal fun Message(text: String) {
    Box(Modifier.fillMaxSize().padding(32.dp), contentAlignment = Alignment.Center) {
        Text(text, style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

private const val TAG = "MusicApp"
private const val RECENT_LIMIT = 10u
