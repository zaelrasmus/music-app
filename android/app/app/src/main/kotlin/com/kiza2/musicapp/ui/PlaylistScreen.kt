package com.kiza2.musicapp.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import uniffi.music_ffi.PlaylistDetail

/**
 * One playlist (T18): its cover from the cover store, name and tracks in
 * the core's order. Play from a row; the row menu adds Move up / Move down
 * (reorder by one step) and Remove; the header plays, downloads the whole
 * playlist, renames, sets or clears the cover (Android's photo picker),
 * exports it to a `.musicapp` file (Android's file picker) and deletes after
 * a confirm.
 */
@Composable
internal fun PlaylistScreen(host: CoreHost, menu: TrackMenu, onBack: () -> Unit) {
    CoreGate(host) { services -> PlaylistContent(services, menu, onBack) }
}

private enum class PlaylistDialog { RENAME, DELETE }

@Composable
private fun PlaylistContent(services: CoreServices, menu: TrackMenu, onBack: () -> Unit) {
    val model: PlaylistViewModel = viewModel()
    var dialog by remember { mutableStateOf<PlaylistDialog?>(null) }
    val pickCover =
        rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri -> uri?.let(model::setCover) }
    // A cancelled picker answers null, which does nothing.
    val pickExport =
        rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument(MUSICAPP_MIME)) { uri -> uri?.let(model::export) }
    val list = rememberLazyListState()
    val detail = model.detail

    // Back on the screen (the tab restores it): pick up tracks added elsewhere.
    LaunchedEffect(model) { model.refresh() }

    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onBack) {
                Icon(painterResource(R.drawable.ic_arrow_back), contentDescription = stringResource(R.string.cd_back))
            }
            Text(
                detail?.playlist?.name ?: "",
                style = MaterialTheme.typography.titleLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (detail != null) {
                PlaylistMenu(
                    hasCover = detail.playlist.coverKey != null,
                    onRename = { dialog = PlaylistDialog.RENAME },
                    onSetCover = {
                        pickCover.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
                    },
                    onClearCover = model::clearCover,
                    onExport = { pickExport.launch(exportFileName(detail.playlist.name)) },
                    onDelete = { dialog = PlaylistDialog.DELETE },
                )
            }
        }
        if (detail == null) return@Column Loading()
        LazyColumn(Modifier.fillMaxSize(), state = list) {
            item(key = "header") { PlaylistHeader(services, detail, onPlay = { model.play(0) }, onDownload = model::download) }
            if (detail.tracks.isEmpty()) {
                item(key = "empty") {
                    Text(
                        stringResource(R.string.playlist_empty),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(16.dp),
                    )
                }
            }
            val last = detail.tracks.lastIndex
            itemsIndexed(detail.tracks, key = { _, track -> track.id }) { index, track ->
                val extra = buildList {
                    if (index > 0) add(RowAction(R.string.playlist_move_up) { model.move(track, index - 1) })
                    if (index < last) add(RowAction(R.string.playlist_move_down) { model.move(track, index + 1) })
                    add(RowAction(R.string.playlist_remove_track) { model.remove(track) })
                }
                TrackRow(track, services.coverDir, onPlay = { model.play(index) }, actions = menu.forTrack(track, extra = extra))
            }
        }
    }

    val shown = detail ?: return
    when (dialog) {
        PlaylistDialog.RENAME ->
            NameDialog(
                title = R.string.playlist_rename,
                initial = shown.playlist.name,
                confirm = R.string.edit_save,
                onDismiss = { dialog = null },
                onConfirm = { name ->
                    dialog = null
                    model.rename(name)
                },
            )
        PlaylistDialog.DELETE ->
            DeletePlaylistDialog(
                shown.playlist,
                onDismiss = { dialog = null },
                onConfirm = {
                    dialog = null
                    model.delete(onDeleted = onBack)
                },
            )
        null -> Unit
    }
}

@Composable
private fun PlaylistHeader(services: CoreServices, detail: PlaylistDetail, onPlay: () -> Unit, onDownload: () -> Unit) {
    val playlist = detail.playlist
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Cover(services.coverDir, playlist.coverKey, 112.dp)
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                pluralStringResource(R.plurals.playlist_track_count, playlist.trackCount.toInt(), playlist.trackCount.toInt()),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                Button(onClick = onPlay, enabled = detail.tracks.isNotEmpty()) {
                    Icon(painterResource(R.drawable.ic_play), contentDescription = null)
                    Text(stringResource(R.string.playlist_play), modifier = Modifier.padding(start = 4.dp))
                }
                IconButton(onClick = onDownload, enabled = detail.tracks.isNotEmpty()) {
                    Icon(painterResource(R.drawable.ic_download), contentDescription = stringResource(R.string.playlist_download))
                }
            }
        }
    }
}

@Composable
private fun PlaylistMenu(
    hasCover: Boolean,
    onRename: () -> Unit,
    onSetCover: () -> Unit,
    onClearCover: () -> Unit,
    onExport: () -> Unit,
    onDelete: () -> Unit,
) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(painterResource(R.drawable.ic_more_vert), contentDescription = stringResource(R.string.cd_row_menu))
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            val entries = buildList {
                add(R.string.playlist_rename to onRename)
                add(R.string.playlist_set_cover to onSetCover)
                if (hasCover) add(R.string.playlist_clear_cover to onClearCover)
                add(R.string.playlist_export to onExport)
                add(R.string.playlist_delete to onDelete)
            }
            entries.forEach { (label, action) ->
                DropdownMenuItem(
                    text = { Text(stringResource(label)) },
                    onClick = {
                        open = false
                        action()
                    },
                )
            }
        }
    }
}

/**
 * The playlist's name as the suggested file name, as on desktop: only the
 * characters no file system accepts, and control characters, become `-`.
 */
private fun exportFileName(name: String): String {
    val safe = name.replace(Regex("""[<>:"/\\|?*\x00-\x1f]"""), "-").trim()
    return "${safe.ifEmpty { "playlist" }}.musicapp"
}
