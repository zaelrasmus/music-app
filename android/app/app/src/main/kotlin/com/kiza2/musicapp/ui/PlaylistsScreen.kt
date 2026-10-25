package com.kiza2.musicapp.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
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
import uniffi.music_ffi.Direction
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.PlaylistSort

/**
 * The playlists tab (T18): the core's playlists in its sort orders; create,
 * rename and delete (after a confirm); a row opens the playlist. The header
 * also leads to importing a provider's playlist and to the downloads list.
 */
@Composable
internal fun PlaylistsScreen(
    host: CoreHost,
    onOpen: (Long) -> Unit,
    onImport: () -> Unit,
    onDownloads: () -> Unit,
) {
    CoreGate(host) { services -> PlaylistsContent(services, onOpen, onImport, onDownloads) }
}

@Composable
private fun PlaylistsContent(
    services: CoreServices,
    onOpen: (Long) -> Unit,
    onImport: () -> Unit,
    onDownloads: () -> Unit,
) {
    val model: PlaylistsViewModel = viewModel()
    var creating by rememberSaveable { mutableStateOf(false) }
    var renaming by remember { mutableStateOf<Playlist?>(null) }
    var deleting by remember { mutableStateOf<Playlist?>(null) }
    val list = rememberLazyListState()

    // Back on the tab: pick up playlists made or changed elsewhere (the row menu's picker, an import).
    LaunchedEffect(model) { model.refresh() }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(start = 8.dp, end = 4.dp, top = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PlaylistSortMenu(model)
            Spacer(Modifier.weight(1f))
            IconButton(onClick = onImport) {
                Icon(painterResource(R.drawable.ic_cloud_download), contentDescription = stringResource(R.string.playlists_import))
            }
            IconButton(onClick = onDownloads) {
                Icon(painterResource(R.drawable.ic_download), contentDescription = stringResource(R.string.playlists_downloads))
            }
            IconButton(onClick = { creating = true }) {
                Icon(painterResource(R.drawable.ic_add), contentDescription = stringResource(R.string.playlists_create))
            }
        }
        val playlists = model.playlists
        Box(Modifier.weight(1f)) {
            when {
                playlists == null -> Loading()
                playlists.isEmpty() -> Message(stringResource(R.string.playlists_empty))
                else ->
                    LazyColumn(Modifier.fillMaxSize(), state = list) {
                        items(playlists, key = { it.id }) { playlist ->
                            ListRow(
                                title = playlist.name,
                                subtitle = pluralStringResource(R.plurals.playlist_track_count, playlist.trackCount.toInt(), playlist.trackCount.toInt()),
                                trailing = null,
                                onClick = { onOpen(playlist.id) },
                                actions =
                                    RowActions(
                                        listOf(
                                            RowAction(R.string.playlist_rename) { renaming = playlist },
                                            RowAction(R.string.playlist_delete) { deleting = playlist },
                                        ),
                                    ),
                                leading = { Cover(services.coverDir, playlist.coverKey, 48.dp) },
                            )
                        }
                    }
            }
        }
    }

    if (creating) {
        NameDialog(
            title = R.string.playlists_create,
            initial = "",
            confirm = R.string.playlist_create_confirm,
            onDismiss = { creating = false },
            onConfirm = { name ->
                creating = false
                model.create(name) { onOpen(it.id) }
            },
        )
    }
    renaming?.let { playlist ->
        NameDialog(
            title = R.string.playlist_rename,
            initial = playlist.name,
            confirm = R.string.edit_save,
            onDismiss = { renaming = null },
            onConfirm = { name ->
                renaming = null
                model.rename(playlist, name)
            },
        )
    }
    deleting?.let { playlist ->
        DeletePlaylistDialog(
            playlist,
            onDismiss = { deleting = null },
            onConfirm = {
                deleting = null
                model.delete(playlist)
            },
        )
    }
}

/** The core's playlist orders: its default, then each field in both directions. */
@Composable
private fun PlaylistSortMenu(model: PlaylistsViewModel) {
    var open by remember { mutableStateOf(false) }
    val current = model.sort
    val direction = model.direction
    Box {
        TextButton(onClick = { open = true }) {
            Text(
                if (current == null || direction == null) stringResource(R.string.sort_auto) else playlistSortName(current, direction),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(R.string.sort_auto)) },
                onClick = {
                    open = false
                    model.sortBy(null, null)
                },
            )
            PlaylistSort.entries.forEach { sort ->
                Direction.entries.forEach { dir ->
                    DropdownMenuItem(
                        text = { Text(playlistSortName(sort, dir)) },
                        onClick = {
                            open = false
                            model.sortBy(sort, dir)
                        },
                    )
                }
            }
        }
    }
}

@Composable
private fun playlistSortName(sort: PlaylistSort, direction: Direction): String {
    val asc = direction == Direction.ASC
    val (name, dir) =
        when (sort) {
            PlaylistSort.LAST_PLAYED -> R.string.sort_last_played to if (asc) R.string.dir_longest_ago else R.string.dir_most_recent
            PlaylistSort.MOST_PLAYED -> R.string.sort_play_count to if (asc) R.string.dir_least else R.string.dir_most
            PlaylistSort.NAME -> R.string.sort_name to if (asc) R.string.dir_a_z else R.string.dir_z_a
            PlaylistSort.DATE_CREATED -> R.string.sort_date_created to if (asc) R.string.dir_oldest else R.string.dir_newest
        }
    return stringResource(R.string.sort_with_direction, stringResource(name), stringResource(dir))
}

/** One name field: creating or renaming a playlist. The core trims and validates the name. */
@Composable
internal fun NameDialog(
    @StringRes title: Int,
    initial: String,
    @StringRes confirm: Int,
    onDismiss: () -> Unit,
    onConfirm: (String) -> Unit,
) {
    var name by rememberSaveable { mutableStateOf(initial) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(title)) },
        text = {
            OutlinedTextField(name, { name = it }, label = { Text(stringResource(R.string.playlist_name)) }, singleLine = true)
        },
        confirmButton = {
            TextButton(onClick = { onConfirm(name) }, enabled = name.isNotBlank()) { Text(stringResource(confirm)) }
        },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.edit_cancel)) } },
    )
}

@Composable
internal fun DeletePlaylistDialog(playlist: Playlist, onDismiss: () -> Unit, onConfirm: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.playlist_delete_title, playlist.name)) },
        text = { Text(stringResource(R.string.playlist_delete_body)) },
        confirmButton = { TextButton(onClick = onConfirm) { Text(stringResource(R.string.playlist_delete)) } },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(R.string.edit_cancel)) } },
    )
}
