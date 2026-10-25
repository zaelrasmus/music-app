package com.kiza2.musicapp.ui

import android.content.Context
import android.util.Log
import android.widget.Toast
import androidx.annotation.StringRes
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.Track

/** A row's menu (T17): queue actions, and editing for tracks that have tags to edit. */
internal class RowActions(
    val onPlayNext: () -> Unit,
    val onAddToQueue: () -> Unit,
    val onEdit: (() -> Unit)? = null,
)

/** A library track: cover, title, artist and album, duration; tap plays, the menu queues or edits. */
@Composable
internal fun TrackRow(track: Track, coverDir: File?, onPlay: () -> Unit, actions: RowActions) {
    ListRow(
        title = track.title,
        subtitle = joinDetails(track.artist, track.album),
        trailing = track.durationSecs?.let { formatTime(it.toDouble()) },
        onClick = onPlay,
        actions = actions,
        leading = { Cover(coverDir, track.coverKey, 40.dp) },
    )
}

/** The non-null parts, joined with the list separator; null if there are none. */
@Composable
internal fun joinDetails(vararg parts: String?): String? =
    parts.filterNotNull().joinToString(stringResource(R.string.details_separator)).ifEmpty { null }

/** The row every list draws: [leading], two lines of text, [trailing], then the menu. */
@Composable
internal fun ListRow(
    title: String,
    subtitle: String?,
    trailing: String?,
    onClick: () -> Unit,
    actions: RowActions,
    leading: @Composable () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().clickable(onClick = onClick).padding(start = 16.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        leading()
        Column(Modifier.weight(1f)) {
            Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis)
            subtitle?.let {
                Text(
                    it,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        trailing?.let {
            Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        RowMenu(actions)
    }
}

@Composable
private fun RowMenu(actions: RowActions) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(painterResource(R.drawable.ic_more_vert), contentDescription = stringResource(R.string.cd_row_menu))
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.action_play_next)) },
                onClick = {
                    open = false
                    actions.onPlayNext()
                },
            )
            DropdownMenuItem(
                text = { Text(stringResource(R.string.action_add_to_queue)) },
                onClick = {
                    open = false
                    actions.onAddToQueue()
                },
            )
            actions.onEdit?.let { edit ->
                DropdownMenuItem(
                    text = { Text(stringResource(R.string.action_edit)) },
                    onClick = {
                        open = false
                        edit()
                    },
                )
            }
        }
    }
}

/** What a queue action was asked to do; the queue itself changes when the core says so. */
internal fun Context.confirm(@StringRes message: Int, title: String) {
    Toast.makeText(this, getString(message, title), Toast.LENGTH_SHORT).show()
}

/**
 * The edit-details dialog's state (T17): which track is open, and the core's
 * refusal if saving failed (it validates and normalises the fields itself,
 * so they are sent as typed). [onSaved] runs on the main thread after a save.
 */
internal class TrackEditor(
    private val host: CoreHost,
    private val scope: CoroutineScope,
    private val onSaved: () -> Unit,
) {
    var editing by mutableStateOf<Track?>(null)
        private set
    var error by mutableStateOf<String?>(null)
        private set
    var saving by mutableStateOf(false)
        private set

    fun start(track: Track) {
        editing = track
        error = null
    }

    fun cancel() {
        editing = null
        error = null
    }

    fun save(title: String, artist: String, album: String) {
        val track = editing ?: return
        val services = host.services.value ?: return
        saving = true
        scope.launch {
            try {
                withContext(host.dispatcher) { services.library.updateTrackMetadata(track.id, title, artist, album) }
                Log.i(TAG, "edited track ${track.id}: title=$title artist=$artist album=$album")
                editing = null
                error = null
                onSaved()
            } catch (e: FfiException) {
                Log.w(TAG, "edit refused: ${e.message}")
                error = e.message ?: e.toString()
            } finally {
                saving = false
            }
        }
    }
}

/** Title, artist and album of [TrackEditor.editing], saved through the core's `updateTrackMetadata`. */
@Composable
internal fun EditTrackDialog(editor: TrackEditor) {
    val track = editor.editing ?: return
    var title by rememberSaveable(track.id) { mutableStateOf(track.title) }
    var artist by rememberSaveable(track.id) { mutableStateOf(track.artist ?: "") }
    var album by rememberSaveable(track.id) { mutableStateOf(track.album ?: "") }
    AlertDialog(
        onDismissRequest = editor::cancel,
        title = { Text(stringResource(R.string.edit_title)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(title, { title = it }, label = { Text(stringResource(R.string.edit_field_title)) }, singleLine = true)
                OutlinedTextField(artist, { artist = it }, label = { Text(stringResource(R.string.edit_field_artist)) }, singleLine = true)
                OutlinedTextField(album, { album = it }, label = { Text(stringResource(R.string.edit_field_album)) }, singleLine = true)
                editor.error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
            }
        },
        confirmButton = {
            TextButton(onClick = { editor.save(title, artist, album) }, enabled = !editor.saving) {
                Text(stringResource(R.string.edit_save))
            }
        },
        dismissButton = {
            TextButton(onClick = editor::cancel) { Text(stringResource(R.string.edit_cancel)) }
        },
    )
}

private const val TAG = "MusicApp"
