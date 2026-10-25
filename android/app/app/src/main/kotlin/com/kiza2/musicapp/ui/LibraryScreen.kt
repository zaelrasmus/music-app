package com.kiza2.musicapp.ui

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import uniffi.music_ffi.Direction
import uniffi.music_ffi.Sort
import uniffi.music_ffi.Track

/**
 * The library tab (T17): the core's library as a track list in the core's
 * sort orders, or grouped by artist; scan progress and Rescan; and, while
 * music access is off, the reason and the permission request.
 */
@Composable
internal fun LibraryScreen(host: CoreHost, onRequestMusicAccess: () -> Unit) {
    CoreGate(host) { services -> LibraryContent(host, services, onRequestMusicAccess) }
}

@Composable
private fun LibraryContent(host: CoreHost, services: CoreServices, onRequestMusicAccess: () -> Unit) {
    val model: LibraryViewModel = viewModel()
    val musicAccess by host.musicAccess.collectAsStateWithLifecycle()
    // One per mode, so switching keeps each list where it was.
    val tracksList = rememberLazyListState()
    val artistsList = rememberLazyListState()

    // Back on the tab: pick up what changed elsewhere (an edit from Search).
    // The old rows stay until the new ones arrive, so the scroll holds.
    LaunchedEffect(model) { model.refresh() }

    Column(Modifier.fillMaxSize()) {
        LibraryControls(model)
        model.scan?.let { ScanBar(it) }
        if (!musicAccess) MusicAccessCard(onRequestMusicAccess)
        Box(Modifier.weight(1f)) {
            when (model.mode) {
                LibraryMode.TRACKS -> TrackList(model, services, tracksList, musicAccess)
                LibraryMode.ARTISTS -> ArtistList(model, services, artistsList, musicAccess)
            }
        }
    }
    EditTrackDialog(model.editor)
}

@Composable
private fun LibraryControls(model: LibraryViewModel) {
    Row(
        Modifier.fillMaxWidth().padding(start = 16.dp, end = 4.dp, top = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        FilterChip(
            selected = model.mode == LibraryMode.TRACKS,
            onClick = { model.showMode(LibraryMode.TRACKS) },
            label = { Text(stringResource(R.string.library_tracks)) },
        )
        FilterChip(
            selected = model.mode == LibraryMode.ARTISTS,
            onClick = { model.showMode(LibraryMode.ARTISTS) },
            label = { Text(stringResource(R.string.library_artists)) },
        )
        Spacer(Modifier.weight(1f))
        // Grouping is a different core query that takes no order.
        if (model.mode == LibraryMode.TRACKS) SortMenu(model)
        IconButton(onClick = model::rescan, enabled = model.scan == null) {
            Icon(painterResource(R.drawable.ic_refresh), contentDescription = stringResource(R.string.library_rescan))
        }
    }
}

/** The core's sort fields and, except for its default, the direction. */
@Composable
private fun SortMenu(model: LibraryViewModel) {
    var open by remember { mutableStateOf(false) }
    val label = sortLabel(model.sort)
    Box {
        TextButton(onClick = { open = true }) {
            val text =
                if (model.sort == Sort.AUTO) {
                    stringResource(label.name)
                } else {
                    stringResource(R.string.sort_with_direction, stringResource(label.name), stringResource(label.directionName(model.direction)))
                }
            Text(text, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            LIBRARY_SORTS.forEach { sort ->
                val option = sortLabel(sort)
                if (sort == Sort.AUTO) {
                    DropdownMenuItem(
                        text = { Text(stringResource(option.name)) },
                        onClick = {
                            open = false
                            model.sortBy(sort, Direction.ASC)
                        },
                    )
                } else {
                    Direction.entries.forEach { direction ->
                        DropdownMenuItem(
                            text = {
                                Text(stringResource(R.string.sort_with_direction, stringResource(option.name), stringResource(option.directionName(direction))))
                            },
                            onClick = {
                                open = false
                                model.sortBy(sort, direction)
                            },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ScanBar(scan: ScanState) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp)) {
        if (scan.total == 0uL) {
            LinearProgressIndicator(Modifier.fillMaxWidth())
            Text(stringResource(R.string.library_scanning), style = MaterialTheme.typography.bodySmall)
        } else {
            LinearProgressIndicator(
                progress = { scan.done.toFloat() / scan.total.toFloat() },
                modifier = Modifier.fillMaxWidth(),
            )
            Text(
                stringResource(R.string.library_scanning_count, scan.done.toLong(), scan.total.toLong()),
                style = MaterialTheme.typography.bodySmall,
            )
        }
        scan.file?.let {
            Text(
                it.substringAfterLast('/'),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun MusicAccessCard(onRequestMusicAccess: () -> Unit) {
    val context = LocalContext.current
    Card(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(stringResource(R.string.library_access_title), style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.library_access_body), style = MaterialTheme.typography.bodyMedium)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = onRequestMusicAccess) { Text(stringResource(R.string.library_access_allow)) }
                // After two refusals Android stops showing the request; only
                // the app's settings page can grant it then.
                OutlinedButton(
                    onClick = {
                        context.startActivity(
                            Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null)),
                        )
                    },
                ) {
                    Text(stringResource(R.string.library_access_settings))
                }
            }
        }
    }
}

@Composable
private fun TrackList(model: LibraryViewModel, services: CoreServices, state: LazyListState, musicAccess: Boolean) {
    val tracks = model.tracks ?: return Loading()
    if (tracks.isEmpty()) return EmptyLibrary(musicAccess)
    val ids = tracks.map { it.id }
    val context = LocalContext.current
    LazyColumn(Modifier.fillMaxSize(), state = state) {
        item(key = "count") { CountLine(tracks.size) }
        itemsIndexed(tracks, key = { _, track -> track.id }) { index, track ->
            TrackRow(track, services.coverDir, onPlay = { model.play(ids, index) }, actions = rowActions(model, track, context))
        }
    }
}

@Composable
private fun ArtistList(model: LibraryViewModel, services: CoreServices, state: LazyListState, musicAccess: Boolean) {
    val groups = model.groups ?: return Loading()
    if (groups.isEmpty()) return EmptyLibrary(musicAccess)
    // The whole list as shown plays from the tapped row, as on desktop.
    val ids = groups.flatMap { group -> group.tracks.map { it.id } }
    val offsets = groups.runningFold(0) { at, group -> at + group.tracks.size }
    val context = LocalContext.current
    LazyColumn(Modifier.fillMaxSize(), state = state) {
        groups.forEachIndexed { groupIndex, group ->
            item(key = "artist:$groupIndex:${group.artist}") {
                Text(
                    stringResource(R.string.library_artist_heading, group.artist, group.tracks.size),
                    style = MaterialTheme.typography.titleSmall,
                    color = MaterialTheme.colorScheme.primary,
                    modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
                )
            }
            itemsIndexed(group.tracks, key = { _, track -> "track:$groupIndex:${track.id}" }) { trackIndex, track ->
                TrackRow(
                    track,
                    services.coverDir,
                    onPlay = { model.play(ids, offsets[groupIndex] + trackIndex) },
                    actions = rowActions(model, track, context),
                )
            }
        }
    }
}

private fun rowActions(model: LibraryViewModel, track: Track, context: Context) =
    RowActions(
        onPlayNext = {
            model.playNext(track)
            context.confirm(R.string.confirm_play_next, track.title)
        },
        onAddToQueue = {
            model.addToQueue(track)
            context.confirm(R.string.confirm_add_to_queue, track.title)
        },
        onEdit = { model.editor.start(track) },
    )

@Composable
private fun CountLine(count: Int) {
    Text(
        pluralStringResource(R.plurals.library_count, count, count),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
    )
}

@Composable
private fun EmptyLibrary(musicAccess: Boolean) {
    // Without access the card above already says why.
    Message(stringResource(if (musicAccess) R.string.library_empty else R.string.library_empty_no_access))
}

@Composable
internal fun Loading() {
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
}

/** The desktop's library sorts: every core [Sort] but `CUSTOM`, which the core keeps for playlists. */
private val LIBRARY_SORTS = Sort.entries.filter { it != Sort.CUSTOM }

/** A sort's name and its two direction names (desktop's wording: "A – Z" means nothing for a date). */
private class SortLabel(@StringRes val name: Int, @StringRes val asc: Int, @StringRes val desc: Int) {
    @StringRes fun directionName(direction: Direction): Int = if (direction == Direction.ASC) asc else desc
}

private fun sortLabel(sort: Sort): SortLabel =
    when (sort) {
        Sort.AUTO, Sort.CUSTOM -> SortLabel(R.string.sort_auto, R.string.sort_auto, R.string.sort_auto)
        Sort.TITLE -> SortLabel(R.string.sort_title, R.string.dir_a_z, R.string.dir_z_a)
        Sort.ARTIST -> SortLabel(R.string.sort_artist, R.string.dir_a_z, R.string.dir_z_a)
        Sort.DATE_ADDED -> SortLabel(R.string.sort_date_added, R.string.dir_oldest, R.string.dir_newest)
        Sort.DATE_UPLOADED -> SortLabel(R.string.sort_date_uploaded, R.string.dir_oldest, R.string.dir_newest)
        Sort.DURATION -> SortLabel(R.string.sort_duration, R.string.dir_shortest, R.string.dir_longest)
        Sort.LAST_PLAYED -> SortLabel(R.string.sort_last_played, R.string.dir_longest_ago, R.string.dir_most_recent)
        Sort.PLAY_COUNT -> SortLabel(R.string.sort_play_count, R.string.dir_least, R.string.dir_most)
    }
