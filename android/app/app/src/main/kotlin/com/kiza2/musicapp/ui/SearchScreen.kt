package com.kiza2.musicapp.ui

import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.CoreServices
import com.kiza2.musicapp.R
import uniffi.music_ffi.SearchResult

/**
 * The search tab (T17): one query, a source (the library, or a provider the
 * core lists), and the core's results. Tapping a provider result saves and
 * plays it, as the desktop's search does.
 */
@Composable
internal fun SearchScreen(host: CoreHost) {
    CoreGate(host) { services -> SearchContent(services) }
}

@Composable
private fun SearchContent(services: CoreServices) {
    val model: SearchViewModel = viewModel()
    val keyboard = LocalSoftwareKeyboardController.current
    val sourceName = sourceLabel(model.source)
    Column(Modifier.fillMaxSize()) {
        OutlinedTextField(
            value = model.query,
            onValueChange = model::type,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            placeholder = { Text(stringResource(R.string.search_hint, sourceName)) },
            leadingIcon = { Icon(painterResource(R.drawable.ic_search), contentDescription = null) },
            trailingIcon = {
                if (model.query.isNotEmpty()) {
                    IconButton(onClick = model::clear) {
                        Icon(painterResource(R.drawable.ic_close), contentDescription = stringResource(R.string.cd_clear))
                    }
                }
            },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
            keyboardActions =
                KeyboardActions(
                    onSearch = {
                        keyboard?.hide()
                        model.submit()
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
                    label = { Text(sourceLabel(source)) },
                )
            }
        }
        Box(Modifier.weight(1f)) { Results(model, services, sourceName) }
    }
    EditTrackDialog(model.editor)
}

@Composable
private fun Results(model: SearchViewModel, services: CoreServices, sourceName: String) {
    val context = LocalContext.current
    when (val results = model.results) {
        SearchResults.Idle ->
            Message(
                if (model.source == SearchSource.Library) {
                    stringResource(R.string.search_prompt_library)
                } else {
                    stringResource(R.string.search_prompt_remote, sourceName)
                },
            )
        SearchResults.Loading ->
            Column(
                Modifier.fillMaxSize(),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                CircularProgressIndicator()
                Text(stringResource(R.string.search_searching, sourceName), modifier = Modifier.padding(top = 16.dp))
            }
        is SearchResults.Failed -> Message(results.message, color = MaterialTheme.colorScheme.error)
        is SearchResults.Local -> {
            val tracks = results.tracks
            if (tracks.isEmpty()) return Message(stringResource(R.string.search_nothing))
            val list = rememberLazyListState()
            LazyColumn(Modifier.fillMaxSize(), state = list) {
                itemsIndexed(tracks, key = { _, track -> track.id }) { index, track ->
                    TrackRow(
                        track,
                        services.coverDir,
                        onPlay = { model.play(tracks, index) },
                        actions =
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
                            ),
                    )
                }
            }
        }
        is SearchResults.Remote -> {
            val found = results.results
            if (found.isEmpty()) return Message(stringResource(R.string.search_nothing))
            val contextName = stringResource(R.string.context_search, sourceName)
            val list = rememberLazyListState()
            LazyColumn(Modifier.fillMaxSize(), state = list) {
                itemsIndexed(found, key = { index, result -> "$index:${result.remoteUrl}" }) { _, result ->
                    RemoteRow(
                        result,
                        onPlay = { model.play(result, contextName) },
                        actions =
                            RowActions(
                                onPlayNext = {
                                    model.playNext(result)
                                    context.confirm(R.string.confirm_play_next, result.title)
                                },
                                onAddToQueue = {
                                    model.addToQueue(result)
                                    context.confirm(R.string.confirm_add_to_queue, result.title)
                                },
                            ),
                    )
                }
            }
        }
    }
}

/** A provider result: title, channel, duration or "Live". No artwork yet: the cover store only has saved tracks. */
@Composable
private fun RemoteRow(result: SearchResult, onPlay: () -> Unit, actions: RowActions) {
    ListRow(
        title = result.title,
        subtitle = result.channel,
        trailing =
            if (result.isLive) {
                stringResource(R.string.search_live)
            } else {
                result.durationSecs?.let { formatTime(it) }
            },
        onClick = onPlay,
        actions = actions,
        // The note placeholder, as for a saved track without art.
        leading = { Cover(null, null, 40.dp) },
    )
}

@Composable
private fun sourceLabel(source: SearchSource): String =
    when (source) {
        SearchSource.Library -> stringResource(R.string.search_source_library)
        is SearchSource.Remote -> source.provider.name
        SearchSource.YtMusic -> stringResource(R.string.search_source_ytmusic)
    }
