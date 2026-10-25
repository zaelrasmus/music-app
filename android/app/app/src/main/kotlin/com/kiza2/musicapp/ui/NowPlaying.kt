package com.kiza2.musicapp.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.kiza2.musicapp.CoreEvents
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.PlayerStatus
import uniffi.music_ffi.QueueEntry

/**
 * What the now-playing bar and the full player show: the core's last queue,
 * status and progress events, read together. Nothing is derived beyond
 * pairing a position with the track it was measured in.
 */
internal class NowPlaying(
    /** The queue's current entry: title, artist, duration, cover key. */
    val entry: QueueEntry,
    /** Null until the core's first state event. */
    val status: PlayerStatus?,
    /** The core's last position for [entry]; 0 until it reports one. */
    val positionSecs: Double,
) {
    val state: PlaybackState? get() = status?.state
}

/** Null while the core reports no current track: the bar is hidden then. */
@Composable
internal fun rememberNowPlaying(events: CoreEvents): NowPlaying? {
    val queue by events.queue.collectAsStateWithLifecycle()
    val status by events.status.collectAsStateWithLifecycle()
    val progress by events.progress.collectAsStateWithLifecycle()
    val entry = queue?.current ?: return null
    // A position belongs to the track it was measured in.
    val position = progress?.takeIf { it.trackId == entry.trackId }?.positionSecs ?: 0.0
    return NowPlaying(entry, status, position)
}

/** `m:ss`, or `h:mm:ss` from an hour. */
internal fun formatTime(secs: Double): String {
    val total = secs.toLong().coerceAtLeast(0)
    val hours = total / 3600
    val minutes = (total % 3600) / 60
    val seconds = (total % 60).toString().padStart(2, '0')
    return if (hours > 0) "$hours:${minutes.toString().padStart(2, '0')}:$seconds" else "$minutes:$seconds"
}
