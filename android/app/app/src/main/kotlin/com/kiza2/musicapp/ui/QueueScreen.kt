package com.kiza2.musicapp.ui

import android.util.Log
import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import java.io.File
import uniffi.music_ffi.QueueEntry

/**
 * The queue (T18), as the core's last `QueueState` event has it: what is
 * playing, the manual queue (Play next / Add to queue), then what follows
 * from the context. Every change is a player command; the screen redraws
 * when the core's next queue event arrives. Manual entries can be played,
 * moved one step up or down, or removed; a context row can be played.
 */
@Composable
internal fun QueueScreen(host: CoreHost, onBack: () -> Unit) {
    CoreGate(host) { services -> QueueContent(host, services, onBack) }
}

@Composable
private fun QueueContent(host: CoreHost, services: CoreServices, onBack: () -> Unit) {
    val queue by host.events.queue.collectAsStateWithLifecycle()
    val shown = queue
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onBack) {
                Icon(painterResource(R.drawable.ic_arrow_back), contentDescription = stringResource(R.string.cd_back))
            }
            Text(stringResource(R.string.queue_title), style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f))
            TextButton(
                onClick = { send(host, "clearQueue()") { it.player.clearQueue() } },
                enabled = shown != null && (shown.current != null || shown.manual.isNotEmpty() || shown.upNext.isNotEmpty()),
            ) {
                Text(stringResource(R.string.queue_clear))
            }
        }
        if (shown == null) return@Column Loading()
        if (shown.current == null && shown.manual.isEmpty() && shown.upNext.isEmpty()) {
            return@Column Message(stringResource(R.string.queue_empty))
        }
        LazyColumn(Modifier.fillMaxSize()) {
            shown.current?.let { current ->
                heading("now", R.string.queue_now_playing)
                item(key = "current") {
                    Box(Modifier.background(MaterialTheme.colorScheme.secondaryContainer)) {
                        EntryRow(current, services.coverDir, onPlay = {}, actions = RowActions(emptyList()))
                    }
                }
            }
            if (shown.manual.isNotEmpty()) {
                heading("manual", R.string.queue_manual)
                val last = shown.manual.lastIndex
                itemsIndexed(shown.manual, key = { index, entry -> "manual:${entry.entryId ?: "i$index"}" }) { index, entry ->
                    val entryId = entry.entryId
                    val actions =
                        if (entryId == null) {
                            RowActions(emptyList())
                        } else {
                            RowActions(
                                buildList {
                                    if (index > 0) {
                                        add(RowAction(R.string.playlist_move_up) { send(host, "reorderQueue($entryId, ${index - 1})") { it.player.reorderQueue(entryId, (index - 1).toUInt()) } })
                                    }
                                    if (index < last) {
                                        add(RowAction(R.string.playlist_move_down) { send(host, "reorderQueue($entryId, ${index + 1})") { it.player.reorderQueue(entryId, (index + 1).toUInt()) } })
                                    }
                                    add(RowAction(R.string.queue_remove) { send(host, "removeFromQueue($entryId)") { it.player.removeFromQueue(entryId) } })
                                },
                            )
                        }
                    EntryRow(
                        entry,
                        services.coverDir,
                        onPlay = { entryId?.let { id -> send(host, "playQueuedEntry($id)") { it.player.playQueuedEntry(id) } } },
                        actions = actions,
                    )
                }
            }
            if (shown.upNext.isNotEmpty()) {
                item(key = "upNext") {
                    SectionTitle(
                        shown.contextName?.let { stringResource(R.string.queue_next_from, it) } ?: stringResource(R.string.queue_up_next),
                    )
                }
                itemsIndexed(shown.upNext, key = { index, entry -> "next:$index:${entry.trackId}" }) { index, entry ->
                    EntryRow(
                        entry,
                        services.coverDir,
                        onPlay = { send(host, "playUpcoming($index)") { it.player.playUpcoming(index.toUInt()) } },
                        actions = RowActions(emptyList()),
                    )
                }
                // The core's count of context tracks beyond its preview.
                if (shown.contextRemaining > 0uL) item(key = "remaining") {
                    Text(
                        stringResource(R.string.queue_remaining, shown.contextRemaining.toLong()),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(16.dp),
                    )
                }
            }
        }
    }
}

/** A player command from this screen, logged; the core answers with a queue event. */
private fun send(host: CoreHost, what: String, command: (CoreServices) -> Unit) {
    Log.i(TAG, "queue screen: $what")
    host.call(command)
}

private fun LazyListScope.heading(key: String, @StringRes title: Int) {
    item(key = key) { SectionTitle(stringResource(title)) }
}

@Composable
private fun SectionTitle(text: String) {
    Text(
        text,
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
    )
}

@Composable
private fun EntryRow(entry: QueueEntry, coverDir: File?, onPlay: () -> Unit, actions: RowActions) {
    ListRow(
        title = entry.title,
        subtitle = entry.artist,
        trailing = entry.durationSecs?.let { formatTime(it.toDouble()) },
        onClick = onPlay,
        actions = actions,
        leading = { Cover(coverDir, entry.coverKey, 40.dp) },
    )
}

private const val TAG = "MusicApp"
