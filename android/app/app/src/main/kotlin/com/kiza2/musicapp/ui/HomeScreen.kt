package com.kiza2.musicapp.ui

import android.util.Log
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import kotlinx.coroutines.withContext
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.Track

/**
 * Home, kept small (T17): the core's recently played tracks, each row
 * playing the list from that row as the desktop's history does. The whole
 * library is the Library tab. Reloaded on each visit and when a scan ends.
 */
@Composable
internal fun HomeScreen(host: CoreHost) {
    CoreGate(host) { services -> RecentList(host, services) }
}

@Composable
private fun RecentList(host: CoreHost, services: CoreServices) {
    var scans by remember { mutableIntStateOf(0) }
    LaunchedEffect(host) {
        host.events.appEvents.collect { if (it is AppEvent.ScanFinished) scans++ }
    }
    val recent by produceState<List<Track>?>(null, services, scans) {
        value =
            withContext(host.dispatcher) {
                try {
                    services.library.recentlyPlayed(RECENT_LIMIT)
                } catch (e: FfiException) {
                    Log.w(TAG, "recently played: ${e.message}")
                    emptyList()
                }
            }
    }
    // Before the rows load, so the position it restores is there for them.
    val list = rememberLazyListState()
    val tracks = recent ?: return
    if (tracks.isEmpty()) return Message(stringResource(R.string.home_empty))
    val ids = tracks.map { it.id }
    val contextName = stringResource(R.string.context_recent)
    val context = LocalContext.current
    LazyColumn(Modifier.fillMaxSize(), state = list) {
        item(key = "title") {
            Text(
                stringResource(R.string.home_recent),
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
            )
        }
        itemsIndexed(tracks, key = { index, track -> "$index:${track.id}" }) { index, track ->
            TrackRow(
                track,
                services.coverDir,
                onPlay = { host.call { it.player.playQueue(ids, index.toUInt(), contextName) } },
                actions =
                    RowActions(
                        onPlayNext = {
                            host.call { it.player.playNext(track.id) }
                            context.confirm(R.string.confirm_play_next, track.title)
                        },
                        onAddToQueue = {
                            host.call { it.player.addToQueue(track.id) }
                            context.confirm(R.string.confirm_add_to_queue, track.title)
                        },
                    ),
            )
        }
    }
}

private const val TAG = "MusicApp"
private const val RECENT_LIMIT = 20u
