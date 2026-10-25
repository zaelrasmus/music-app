package com.kiza2.musicapp.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import uniffi.music_ffi.Collection
import uniffi.music_ffi.SearchKind

/**
 * Import a playlist (T18): search a provider's playlists or artists, open
 * one to see the tracks the core expanded, and import it as a playlist of
 * the user's own. [onImported] gets the new playlist's id.
 */
@Composable
internal fun ImportScreen(host: CoreHost, onBack: () -> Unit, onImported: (Long) -> Unit) {
    CoreGate(host) { ImportContent(onBack, onImported) }
}

@Composable
private fun ImportContent(onBack: () -> Unit, onImported: (Long) -> Unit) {
    val model: ImportViewModel = viewModel()
    val opened = model.opened
    BackHandler(enabled = opened != null) { model.close() }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { if (opened != null) model.close() else onBack() }) {
                Icon(painterResource(R.drawable.ic_arrow_back), contentDescription = stringResource(R.string.cd_back))
            }
            Text(
                opened?.title ?: stringResource(R.string.import_title),
                style = MaterialTheme.typography.titleLarge,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        if (opened == null) CollectionSearch(model) else Opened(model, opened, onImported)
    }
}

@Composable
private fun CollectionSearch(model: ImportViewModel) {
    val keyboard = LocalSoftwareKeyboardController.current
    OutlinedTextField(
        value = model.query,
        onValueChange = model::type,
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        placeholder = { Text(stringResource(R.string.import_hint)) },
        leadingIcon = { Icon(painterResource(R.drawable.ic_search), contentDescription = null) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        keyboardActions =
            KeyboardActions(
                onSearch = {
                    keyboard?.hide()
                    model.search()
                },
            ),
    )
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        model.sources.forEach { source ->
            FilterChip(
                selected = source == model.source,
                onClick = { model.choose(source) },
                label = { Text(sourceName(source)) },
            )
        }
    }
    when (val results = model.results) {
        CollectionResults.Idle -> Message(stringResource(R.string.import_prompt))
        CollectionResults.Loading -> Working(stringResource(R.string.import_searching))
        CollectionResults.Failed -> Message(stringResource(R.string.import_failed), color = MaterialTheme.colorScheme.error)
        is CollectionResults.Found -> {
            if (results.collections.isEmpty()) return Message(stringResource(R.string.search_nothing))
            LazyColumn(Modifier.fillMaxSize()) {
                itemsIndexed(results.collections, key = { index, it -> "$index:${it.url}" }) { _, collection ->
                    ListRow(
                        title = collection.title,
                        subtitle = joinDetails(collection.uploader, collection.itemCount?.let { count(it) }),
                        trailing = null,
                        onClick = { model.open(collection) },
                        actions = RowActions(emptyList()),
                        leading = { Cover(null, null, 48.dp) },
                    )
                }
            }
        }
    }
}

@Composable
private fun Opened(model: ImportViewModel, collection: Collection, onImported: (Long) -> Unit) {
    val expansion = model.expansion ?: return Working(stringResource(R.string.import_expanding))
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            joinDetails(collection.uploader, count(expansion.tracks.size.toULong())) ?: "",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.weight(1f),
        )
        Button(onClick = { model.import(onImported) }, enabled = !model.importing && expansion.tracks.isNotEmpty()) {
            Text(stringResource(R.string.import_action))
        }
    }
    LazyColumn(Modifier.fillMaxSize()) {
        itemsIndexed(expansion.tracks, key = { index, it -> "$index:${it.remoteUrl}" }) { _, result ->
            ListRow(
                title = result.title,
                subtitle = result.channel,
                trailing = result.durationSecs?.let { formatTime(it) },
                onClick = {},
                actions = RowActions(emptyList()),
                leading = { Cover(null, null, 40.dp) },
            )
        }
    }
}

@Composable
private fun Working(text: String) {
    Column(
        Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.Center,
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        CircularProgressIndicator()
        Text(text, modifier = Modifier.padding(top = 16.dp))
    }
}

@Composable
private fun count(tracks: ULong): String = pluralStringResource(R.plurals.playlist_track_count, tracks.toInt(), tracks.toInt())

@Composable
private fun sourceName(source: CollectionSource): String =
    stringResource(
        if (source.kind == SearchKind.ARTIST) R.string.import_kind_artist else R.string.import_kind_playlist,
        source.provider.name,
    )
