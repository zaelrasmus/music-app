package com.kiza2.musicapp.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.kiza2.musicapp.R
import java.io.File
import uniffi.music_ffi.PlaybackState

/**
 * The persistent bar above the navigation (T16): artwork, title, artist,
 * the queue (T18), play/pause, next and a thin progress line. Tapping it
 * opens the full player.
 */
@Composable
internal fun NowPlayingBar(
    nowPlaying: NowPlaying,
    coverDir: File?,
    onOpen: () -> Unit,
    onQueue: () -> Unit,
    onPlayPause: () -> Unit,
    onNext: () -> Unit,
) {
    val entry = nowPlaying.entry
    Surface(onClick = onOpen, tonalElevation = 3.dp, modifier = Modifier.fillMaxWidth()) {
        Column {
            val lineModifier = Modifier.fillMaxWidth().height(2.dp)
            val duration = entry.durationSecs
            if (nowPlaying.state == PlaybackState.LOADING) {
                LinearProgressIndicator(modifier = lineModifier)
            } else {
                LinearProgressIndicator(
                    progress = {
                        if (duration == null || duration <= 0) 0f
                        else (nowPlaying.positionSecs / duration).toFloat().coerceIn(0f, 1f)
                    },
                    modifier = lineModifier,
                    gapSize = 0.dp,
                    drawStopIndicator = {},
                )
            }
            Row(
                modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Cover(coverDir, entry.coverKey, 44.dp)
                Column(Modifier.weight(1f)) {
                    Text(
                        entry.title,
                        style = MaterialTheme.typography.bodyLarge,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    entry.artist?.let {
                        Text(
                            it,
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                IconButton(onClick = onQueue) {
                    Icon(painterResource(R.drawable.ic_queue_music), contentDescription = stringResource(R.string.cd_queue))
                }
                IconButton(onClick = onPlayPause) { PlayPauseIcon(nowPlaying.state, 24.dp) }
                IconButton(onClick = onNext) {
                    Icon(painterResource(R.drawable.ic_skip_next), contentDescription = stringResource(R.string.cd_next))
                }
            }
        }
    }
}

/**
 * Pause while the core plays, a spinner while it loads, play otherwise. The
 * button always sends the core's toggle, which decides what play means
 * (resume, or start the current track again once stopped).
 */
@Composable
internal fun PlayPauseIcon(state: PlaybackState?, size: Dp) {
    when (state) {
        // The button's content colour: on a filled button the default
        // (primary) would vanish into the fill.
        PlaybackState.LOADING ->
            CircularProgressIndicator(
                modifier = Modifier.size(size),
                color = LocalContentColor.current,
                strokeWidth = size / 10,
            )
        PlaybackState.PLAYING ->
            Icon(
                painterResource(R.drawable.ic_pause),
                contentDescription = stringResource(R.string.cd_pause),
                modifier = Modifier.size(size),
            )
        else ->
            Icon(
                painterResource(R.drawable.ic_play),
                contentDescription = stringResource(R.string.cd_play),
                modifier = Modifier.size(size),
            )
    }
}
