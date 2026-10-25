package com.kiza2.musicapp.ui

import android.content.Context
import android.util.Log
import android.widget.Toast
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.SearchResult
import uniffi.music_ffi.Track

/**
 * A core call whose answer a screen shows (T18): run on [dispatcher] (the
 * command thread unless a yt-dlp call needs the search threads). Null when
 * the core is not ready or refused; a refusal's message reaches the
 * snackbar like the core's errors.
 */
internal suspend fun <T> CoreHost.ask(
    what: String,
    dispatcher: CoroutineDispatcher = this.dispatcher,
    block: (CoreServices) -> T,
): T? {
    val ready = services.value ?: return null
    return try {
        withContext(dispatcher) { block(ready) }
    } catch (e: FfiException) {
        Log.w(TAG, "$what refused: ${e.message}")
        events.commandFailed(e.message ?: e.toString())
        null
    }
}

internal fun Context.toast(text: String) {
    Toast.makeText(this, text, Toast.LENGTH_SHORT).show()
}

/**
 * The shared track-row menu (T17, T18) for library, search, home and
 * playlist rows: queue actions, Add to playlist, and Download or Delete the
 * download. A provider result is saved first (idempotent in the core), as
 * on desktop. Which of Download and Delete shows follows the track's own
 * `source` and `state`, as the desktop's menu does; the core still decides
 * and refuses with its own message.
 */
internal class TrackMenu(
    private val host: CoreHost,
    private val context: Context,
    private val scope: CoroutineScope,
) {
    val picker = PlaylistPicker(host, context, scope)

    /** [onEdit] for tracks whose tags the screen edits; [extra] goes after the shared entries. */
    fun forTrack(track: Track, onEdit: (() -> Unit)? = null, extra: List<RowAction> = emptyList()): RowActions {
        val items = mutableListOf(
            RowAction(R.string.action_play_next) {
                host.call { it.player.playNext(track.id) }
                context.confirm(R.string.confirm_play_next, track.title)
            },
            RowAction(R.string.action_add_to_queue) {
                host.call { it.player.addToQueue(track.id) }
                context.confirm(R.string.confirm_add_to_queue, track.title)
            },
            RowAction(R.string.action_add_to_playlist) { picker.start(track.title) { listOf(track.id) } },
        )
        if (track.source != LOCAL_SOURCE) {
            items +=
                if (track.state == STATE_SAVED) {
                    RowAction(R.string.action_download) { download(track.title) { track.id } }
                } else {
                    RowAction(R.string.action_delete_download) { deleteDownload(track.id, track.title) }
                }
        }
        onEdit?.let { items += RowAction(R.string.action_edit, it) }
        return RowActions(items + extra)
    }

    /** A provider result: every entry saves it first and then acts on the saved track. */
    fun forResult(result: SearchResult): RowActions =
        RowActions(
            listOf(
                RowAction(R.string.action_play_next) {
                    host.call { services -> services.player.playNext(save(services, result)) }
                    context.confirm(R.string.confirm_play_next, result.title)
                },
                RowAction(R.string.action_add_to_queue) {
                    host.call { services -> services.player.addToQueue(save(services, result)) }
                    context.confirm(R.string.confirm_add_to_queue, result.title)
                },
                RowAction(R.string.action_add_to_playlist) {
                    picker.start(result.title) { services -> listOf(save(services, result)) }
                },
                RowAction(R.string.action_download) { download(result.title) { services -> save(services, result) } },
            ),
        )

    private fun download(title: String, trackId: (CoreServices) -> Long) {
        scope.launch {
            host.ask("download") { services ->
                val id = trackId(services)
                services.downloads.downloadTrack(id)
                Log.i(TAG, "download queued: track $id")
            } ?: return@launch
            context.confirm(R.string.confirm_download, title)
        }
    }

    private fun deleteDownload(trackId: Long, title: String) {
        scope.launch {
            host.ask("delete download") { services ->
                services.downloads.deleteDownload(trackId)
                Log.i(TAG, "download deleted: track $trackId")
            } ?: return@launch
            context.confirm(R.string.confirm_download_deleted, title)
        }
    }

    private fun save(services: CoreServices, result: SearchResult): Long =
        services.discover.saveRemoteTrack(result).also {
            Log.i(TAG, "row menu: saved ${result.provider} ${result.remoteId} as track $it")
        }

    private companion object {
        // The core's `Track.source` and `Track.state` values the desktop's menu reads.
        const val LOCAL_SOURCE = "local"
        const val STATE_SAVED = "saved"
    }
}

/**
 * "Add to playlist" (T18): which tracks are being added, the core's
 * playlists to choose from (in its default order), or a new one. The core
 * adds what is not there yet and reports both counts, which are shown.
 */
internal class PlaylistPicker(
    private val host: CoreHost,
    private val context: Context,
    private val scope: CoroutineScope,
) {
    /** The title shown while the picker is open; null when closed. */
    var adding by mutableStateOf<String?>(null)
        private set

    /** Null while they load. */
    var playlists by mutableStateOf<List<Playlist>?>(null)
        private set

    var busy by mutableStateOf(false)
        private set

    private var trackIds: ((CoreServices) -> List<Long>)? = null

    /** [ids] runs on the command thread when a playlist is chosen (a remote result is saved then). */
    fun start(title: String, ids: (CoreServices) -> List<Long>) {
        adding = title
        trackIds = ids
        playlists = null
        scope.launch { playlists = host.ask("list playlists") { it.playlists.listPlaylists() } ?: emptyList() }
    }

    fun cancel() {
        adding = null
        trackIds = null
    }

    fun addTo(playlist: Playlist) = add { _ -> playlist.id to playlist.name }

    fun createAndAdd(name: String) =
        add { services ->
            val created = services.playlists.createPlaylist(name)
            Log.i(TAG, "playlist created: ${created.id} \"${created.name}\"")
            created.id to created.name
        }

    private fun add(target: (CoreServices) -> Pair<Long, String>) {
        val ids = trackIds ?: return
        busy = true
        scope.launch {
            val outcome =
                host.ask("add to playlist") { services ->
                    val (playlistId, name) = target(services)
                    val tracks = ids(services)
                    val added = services.playlists.addTracksToPlaylist(playlistId, tracks)
                    Log.i(TAG, "add to playlist $playlistId \"$name\": tracks=$tracks added=${added.added} skipped=${added.skipped}")
                    name to added
                }
            busy = false
            cancel()
            outcome?.let { (name, added) ->
                context.toast(context.getString(R.string.playlist_added, name, added.added.toLong(), added.skipped.toLong()))
            }
        }
    }
}

/** The picker as a dialog: the playlists, and a name field for a new one. */
@Composable
internal fun AddToPlaylistDialog(picker: PlaylistPicker) {
    val title = picker.adding ?: return
    var name by rememberSaveable(title) { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = picker::cancel,
        title = { Text(stringResource(R.string.picker_title, title), maxLines = 2, overflow = TextOverflow.Ellipsis) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                val playlists = picker.playlists
                when {
                    playlists == null -> CircularProgressIndicator(Modifier.align(Alignment.CenterHorizontally))
                    playlists.isEmpty() -> Text(stringResource(R.string.picker_none))
                    else ->
                        LazyColumn(Modifier.heightIn(max = 280.dp)) {
                            items(playlists, key = { it.id }) { playlist ->
                                Row(
                                    Modifier
                                        .fillMaxWidth()
                                        .clickable(enabled = !picker.busy) { picker.addTo(playlist) }
                                        .padding(vertical = 10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(playlist.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    Text(
                                        pluralStringResource(R.plurals.playlist_track_count, playlist.trackCount.toInt(), playlist.trackCount.toInt()),
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                            }
                        }
                }
                HorizontalDivider()
                OutlinedTextField(
                    name,
                    { name = it },
                    label = { Text(stringResource(R.string.picker_new)) },
                    singleLine = true,
                )
            }
        },
        confirmButton = {
            TextButton(onClick = { picker.createAndAdd(name) }, enabled = name.isNotBlank() && !picker.busy) {
                Text(stringResource(R.string.picker_create))
            }
        },
        dismissButton = { TextButton(onClick = picker::cancel) { Text(stringResource(R.string.edit_cancel)) } },
    )
}

private const val TAG = "MusicApp"
