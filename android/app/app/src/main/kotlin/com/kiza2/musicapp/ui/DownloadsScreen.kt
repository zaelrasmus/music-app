package com.kiza2.musicapp.ui

import android.text.format.Formatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import uniffi.music_ffi.DownloadJob
import uniffi.music_ffi.DownloadJobState
import uniffi.music_ffi.FolderReport

/**
 * Downloads (T18), opened from the Playlists tab: where they go (the core's
 * download folder; changing it is Settings', T19), every job in the core's
 * order with its state, under the name of the playlist download it belongs
 * to, and what the player is caching in the background. A queued job can be
 * cancelled, a finished one's file deleted; Clear finished drops done and
 * failed jobs from the list.
 */
@Composable
internal fun DownloadsScreen(host: CoreHost, onBack: () -> Unit) {
    CoreGate(host) { DownloadsContent(onBack) }
}

@Composable
private fun DownloadsContent(onBack: () -> Unit) {
    val model: DownloadsViewModel = viewModel()
    val snapshot = model.snapshot
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(end = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onBack) {
                Icon(painterResource(R.drawable.ic_arrow_back), contentDescription = stringResource(R.string.cd_back))
            }
            Text(stringResource(R.string.downloads_title), style = MaterialTheme.typography.titleLarge, modifier = Modifier.weight(1f))
            TextButton(
                onClick = model::clearFinished,
                // Which jobs count as finished is the core's call.
                enabled = snapshot?.jobs?.isNotEmpty() == true,
            ) {
                Text(stringResource(R.string.downloads_clear_finished))
            }
        }
        model.folder?.let { FolderCard(it) }
        if (snapshot == null) return@Column Loading()
        if (snapshot.jobs.isEmpty() && snapshot.caching.isEmpty()) return@Column Message(stringResource(R.string.downloads_empty))
        val groupNames = snapshot.groups.associate { it.id to it.name }
        LazyColumn(Modifier.fillMaxSize()) {
            snapshot.jobs.forEachIndexed { index, job ->
                // A playlist download's name above its first job; single
                // tracks after a group get their own heading.
                val group = job.groupId
                val previous = snapshot.jobs.getOrNull(index - 1)
                if (group != null && previous?.groupId != group) {
                    item(key = "group:$group:$index") { Heading(groupNames[group] ?: "") }
                } else if (group == null && previous != null && previous.groupId != null) {
                    item(key = "single:$index") { Heading(stringResource(R.string.downloads_single)) }
                }
                item(key = "job:${job.id}") {
                    JobRow(job, onCancel = { model.cancel(job) }, onDelete = { model.deleteFile(job) })
                }
            }
            if (snapshot.caching.isNotEmpty()) {
                item(key = "caching") { Heading(stringResource(R.string.downloads_caching)) }
                items(snapshot.caching, key = { "cache:${it.trackId}" }) { caching ->
                    Text(
                        caching.title,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 6.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun FolderCard(folder: FolderReport) {
    val context = LocalContext.current
    Card(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(stringResource(R.string.downloads_folder), style = MaterialTheme.typography.titleSmall)
            Text(folder.path, style = MaterialTheme.typography.bodySmall)
            val used = folder.usedBytes?.let { Formatter.formatShortFileSize(context, it.toLong()) }
            Text(
                joinDetails(
                    pluralStringResource(R.plurals.downloads_folder_files, folder.fileCount.toInt(), folder.fileCount.toInt()),
                    used,
                    if (folder.isDefault) stringResource(R.string.downloads_folder_default) else null,
                ) ?: "",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun Heading(text: String) {
    Text(
        text,
        style = MaterialTheme.typography.titleSmall,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
    )
}

@Composable
private fun JobRow(job: DownloadJob, onCancel: () -> Unit, onDelete: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().padding(start = 16.dp, end = 8.dp, top = 6.dp, bottom = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(job.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(
                joinDetails(job.artist, stringResource(stateLabel(job.state))) ?: "",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            // The core reports states, not a percentage.
            if (job.state == DownloadJobState.RUNNING) LinearProgressIndicator(Modifier.fillMaxWidth().padding(top = 4.dp))
            job.error?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
        }
        when (job.state) {
            DownloadJobState.QUEUED -> TextButton(onClick = onCancel) { Text(stringResource(R.string.downloads_cancel)) }
            DownloadJobState.DONE -> TextButton(onClick = onDelete) { Text(stringResource(R.string.downloads_delete_file)) }
            else -> Unit
        }
    }
}

private fun stateLabel(state: DownloadJobState): Int =
    when (state) {
        DownloadJobState.QUEUED -> R.string.download_state_queued
        DownloadJobState.RUNNING -> R.string.download_state_running
        DownloadJobState.DONE -> R.string.download_state_done
        DownloadJobState.FAILED -> R.string.download_state_failed
    }
