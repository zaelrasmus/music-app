package com.kiza2.musicapp.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconToggleButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Slider
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kiza2.musicapp.CoreHost
import com.kiza2.musicapp.R
import java.io.File
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.RepeatMode

/**
 * The full player (T16): artwork, title, artist, seek bar, transport,
 * shuffle and repeat as the core reports them, and the core's volume. Every
 * control sends a [com.kiza2.musicapp.PlayerRepository] call through
 * [CoreHost.call]; what is drawn changes when the core's events say so.
 */
@Composable
internal fun FullPlayer(
    host: CoreHost,
    nowPlaying: NowPlaying,
    coverDir: File?,
    snackbar: SnackbarHostState,
    onClose: () -> Unit,
    onQueue: () -> Unit,
) {
    val entry = nowPlaying.entry
    val status = nowPlaying.status
    Scaffold(snackbarHost = { SnackbarHost(snackbar) }) { padding ->
        Column(
            modifier = Modifier.padding(padding).fillMaxSize().padding(horizontal = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth()) {
                IconButton(onClick = onClose) {
                    Icon(
                        painterResource(R.drawable.ic_expand_more),
                        contentDescription = stringResource(R.string.cd_close_player),
                    )
                }
                Spacer(Modifier.weight(1f))
                IconButton(onClick = onQueue) {
                    Icon(painterResource(R.drawable.ic_queue_music), contentDescription = stringResource(R.string.cd_queue))
                }
            }
            Spacer(Modifier.weight(1f))
            Cover(coverDir, entry.coverKey, 280.dp)
            Spacer(Modifier.height(24.dp))
            Text(
                entry.title,
                style = MaterialTheme.typography.headlineSmall,
                textAlign = TextAlign.Center,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            entry.artist?.let {
                Text(
                    it,
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    textAlign = TextAlign.Center,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            // Keeps its height so nothing jumps when loading ends.
            Text(
                if (nowPlaying.state == PlaybackState.LOADING) stringResource(R.string.player_loading) else "",
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.primary,
            )
            Spacer(Modifier.height(16.dp))
            SeekBar(
                trackId = entry.trackId,
                positionSecs = nowPlaying.positionSecs,
                durationSecs = entry.durationSecs,
                onSeek = { secs -> host.call { it.player.seek(secs) } },
            )
            Spacer(Modifier.height(8.dp))
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val shuffle = status?.shuffle ?: false
                IconToggleButton(
                    checked = shuffle,
                    onCheckedChange = { on -> host.call { it.player.setShuffle(on) } },
                    enabled = status != null,
                ) {
                    Icon(
                        painterResource(R.drawable.ic_shuffle),
                        contentDescription = stringResource(R.string.cd_shuffle),
                        tint = toggleTint(shuffle),
                    )
                }
                IconButton(onClick = { host.call { it.player.previousTrack() } }) {
                    Icon(
                        painterResource(R.drawable.ic_skip_previous),
                        contentDescription = stringResource(R.string.cd_previous),
                        modifier = Modifier.size(36.dp),
                    )
                }
                FilledIconButton(
                    onClick = { host.call { it.player.togglePlayPause() } },
                    modifier = Modifier.size(72.dp),
                ) {
                    PlayPauseIcon(nowPlaying.state, 36.dp)
                }
                IconButton(onClick = { host.call { it.player.nextTrack() } }) {
                    Icon(
                        painterResource(R.drawable.ic_skip_next),
                        contentDescription = stringResource(R.string.cd_next),
                        modifier = Modifier.size(36.dp),
                    )
                }
                RepeatButton(
                    mode = status?.repeat,
                    onSet = { mode -> host.call { it.player.setRepeat(mode) } },
                )
            }
            Spacer(Modifier.height(16.dp))
            VolumeBar(
                volume = status?.volume,
                onSet = { volume -> host.call { it.player.setVolume(volume) } },
            )
            Spacer(Modifier.weight(1f))
        }
    }
}

/**
 * Follows the core's position; a drag moves only the handle, and the seek
 * is sent once, on release. The released position stays shown until the
 * core's next progress tick.
 */
@Composable
private fun SeekBar(trackId: Long, positionSecs: Double, durationSecs: Long?, onSeek: (Double) -> Unit) {
    var dragging by remember(trackId) { mutableStateOf<Float?>(null) }
    var released by remember(trackId) { mutableStateOf<Float?>(null) }
    LaunchedEffect(positionSecs) { released = null }

    val duration = durationSecs?.toFloat()?.takeIf { it > 0f }
    val shown = dragging ?: released ?: positionSecs.toFloat()
    Slider(
        value = if (duration == null) 0f else shown.coerceIn(0f, duration),
        onValueChange = { dragging = it },
        onValueChangeFinished = {
            dragging?.let {
                released = it
                onSeek(it.toDouble())
            }
            dragging = null
        },
        valueRange = 0f..(duration ?: 1f),
        enabled = duration != null,
        modifier = Modifier.fillMaxWidth(),
    )
    Row(Modifier.fillMaxWidth()) {
        Text(formatTime(shown.toDouble()), style = MaterialTheme.typography.labelMedium)
        Spacer(Modifier.weight(1f))
        Text(
            duration?.let { formatTime(it.toDouble()) } ?: stringResource(R.string.time_unknown),
            style = MaterialTheme.typography.labelMedium,
        )
    }
}

/** Off -> all -> one, the desktop's order; the icon shows the core's mode. */
@Composable
private fun RepeatButton(mode: RepeatMode?, onSet: (RepeatMode) -> Unit) {
    val next =
        when (mode) {
            RepeatMode.OFF -> RepeatMode.ALL
            RepeatMode.ALL -> RepeatMode.ONE
            RepeatMode.ONE -> RepeatMode.OFF
            null -> null
        }
    IconButton(onClick = { next?.let(onSet) }, enabled = mode != null) {
        Icon(
            painterResource(if (mode == RepeatMode.ONE) R.drawable.ic_repeat_one else R.drawable.ic_repeat),
            contentDescription =
                stringResource(
                    when (mode) {
                        RepeatMode.ALL -> R.string.cd_repeat_all
                        RepeatMode.ONE -> R.string.cd_repeat_one
                        else -> R.string.cd_repeat_off
                    },
                ),
            tint = toggleTint(mode != null && mode != RepeatMode.OFF),
        )
    }
}

/** The core's volume (0 to 1), set on release; the released value stays shown until the core's state confirms it. */
@Composable
private fun VolumeBar(volume: Float?, onSet: (Float) -> Unit) {
    var dragging by remember { mutableStateOf<Float?>(null) }
    var released by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(volume) { released = null }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Icon(
            painterResource(R.drawable.ic_volume),
            contentDescription = stringResource(R.string.cd_volume),
            tint = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Spacer(Modifier.size(12.dp))
        Slider(
            value = dragging ?: released ?: volume ?: 0f,
            onValueChange = { dragging = it },
            onValueChangeFinished = {
                dragging?.let {
                    released = it
                    onSet(it)
                }
                dragging = null
            },
            enabled = volume != null,
            modifier = Modifier.weight(1f),
        )
    }
}

@Composable
private fun toggleTint(on: Boolean) =
    if (on) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant
