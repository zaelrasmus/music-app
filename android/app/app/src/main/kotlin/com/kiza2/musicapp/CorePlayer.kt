package com.kiza2.musicapp

import android.content.Context
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.SimpleBasePlayer
import androidx.media3.common.util.UnstableApi
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import java.io.File
import java.util.concurrent.Executors
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.QueueEntry
import uniffi.music_ffi.QueueState

/**
 * Adapts the core's push-based [Listener] callbacks (0.4) to Media3's
 * pull-based [SimpleBasePlayer.getState]. All mutation and [invalidateState]
 * happen on the player's own Looper; callbacks that arrive on core threads
 * are posted there first. Calls into the core go the other way, off the
 * Looper, through [PlayerRepository].
 *
 * The session's playlist is the core's queue as its queue event reports it
 * (T13): the current track, then the manual rows, then "up next". Each item
 * carries the entry's title, artist, duration and cover-store artwork, so
 * the notification, lock screen and Bluetooth/car displays show what the
 * core is playing without a lookup of their own.
 */
@UnstableApi
class CorePlayer(context: Context, looper: Looper) : SimpleBasePlayer(looper) {
    private val mainHandler = Handler(looper)
    private val audioFocus =
        CoreAudioFocus(context, mainHandler, pause = { call { it.pause() } }, resume = { call { it.resume() } })

    // Pauses as the session's own pause does: through Player.pause, which
    // lands in handleSetPlayWhenReady(false).
    private val becomingNoisy = CoreBecomingNoisy(context, mainHandler, pause = { pause() })

    // Core calls block, so they leave the Looper; one thread keeps them in
    // the order the session sent them.
    private val coreCalls = Executors.newSingleThreadExecutor()

    // Set once the background init thread finishes; the session/player must
    // exist before that, so commands sent earlier are dropped.
    @Volatile private var player: PlayerRepository? = null

    // Null until the core reports its first state.
    @Volatile private var coreState: PlaybackState? = null
    @Volatile private var positionSecs: Double = 0.0

    // The track the position belongs to, so a new track does not start at
    // the last one's position.
    @Volatile private var positionTrackId: Long? = null
    @Volatile private var ended: Boolean = false

    // Null until the core reports its first queue.
    @Volatile private var queue: QueueState? = null

    // The cover store; a cover key names a file in it (T11).
    @Volatile private var coverDir: File? = null

    // Built from [queue] when it or [coverDir] changes, not on every progress tick.
    @Volatile private var items: List<QueueItem> = emptyList()

    fun setPlayer(newPlayer: PlayerRepository) {
        player = newPlayer
    }

    fun setCoverDir(dir: File) {
        mainHandler.post {
            coverDir = dir
            rebuildItems()
            invalidateState()
        }
    }

    private fun call(command: (PlayerRepository) -> Unit) {
        val target = player ?: return
        coreCalls.execute {
            try {
                command(target)
            } catch (e: Exception) {
                Log.e(TAG, "player call failed", e)
            }
        }
    }

    /**
     * The core outlives the service ([CoreHost]): take over the last queue,
     * state and position it reported before this player was attached. Read
     * on the Looper, so an event that lands meanwhile is never overwritten by
     * an older value.
     */
    internal fun catchUp(events: CoreEvents) {
        mainHandler.post {
            events.queue.value?.let {
                queue = it
                rebuildItems()
            }
            events.status.value?.let {
                coreState = it.state
                audioFocus.onCoreState(it.state)
                becomingNoisy.onCoreState(it.state)
            }
            events.progress.value?.let {
                positionTrackId = it.trackId
                positionSecs = it.positionSecs
            }
            invalidateState()
        }
    }

    fun onCoreQueue(newQueue: QueueState) {
        mainHandler.post {
            queue = newQueue
            rebuildItems()
            invalidateState()
        }
    }

    /**
     * A track's artwork landed in the cover store. The queue event that
     * listed the track predates it, so ask the core for the queue again.
     */
    fun onCoverReady(trackId: Long) {
        mainHandler.post {
            if (items.any { it.entry.trackId == trackId }) call { it.requestQueueState() }
        }
    }

    fun onCoreState(state: PlaybackState) {
        mainHandler.post {
            coreState = state
            if (state != PlaybackState.STOPPED) ended = false
            audioFocus.onCoreState(state)
            becomingNoisy.onCoreState(state)
            invalidateState()
        }
    }

    fun onCoreProgress(trackId: Long?, positionSecsValue: Double) {
        mainHandler.post {
            positionTrackId = trackId
            positionSecs = positionSecsValue
            invalidateState()
        }
    }

    fun onCoreEnded() {
        mainHandler.post {
            ended = true
            invalidateState()
        }
    }

    /** Where a session playlist row sits in the core's queue. */
    private sealed class QueuePlace {
        object Current : QueuePlace()

        data class Manual(val entryId: ULong) : QueuePlace()

        data class UpNext(val offset: UInt) : QueuePlace()
    }

    private class QueueItem(val entry: QueueEntry, val place: QueuePlace, val data: MediaItemData)

    private fun rebuildItems() {
        val q = queue
        // No current track, no session item: the rows after it are not
        // what is playing, and the first one would be shown as if it were.
        val current = q?.current
        if (q == null || current == null) {
            items = emptyList()
            return
        }
        val rows = ArrayList<Pair<QueueEntry, QueuePlace>>()
        rows.add(current to QueuePlace.Current)
        q.manual.forEach { entry -> entry.entryId?.let { rows.add(entry to QueuePlace.Manual(it)) } }
        q.upNext.forEachIndexed { offset, entry -> rows.add(entry to QueuePlace.UpNext(offset.toUInt())) }
        items = rows.map { (entry, place) -> QueueItem(entry, place, itemData(entry, place)) }
        val metadata = items.first().data.mediaItem.mediaMetadata
        Log.i(
            TAG,
            "session item: trackId=${current.trackId} title=${metadata.title} artist=${metadata.artist} " +
                "durationMs=${metadata.durationMs} artwork=${metadata.artworkUri} rows=${items.size}",
        )
    }

    private fun itemData(entry: QueueEntry, place: QueuePlace): MediaItemData {
        // Unique per row: the same track can be current and queued again.
        val uid =
            when (place) {
                QueuePlace.Current -> "current:${entry.trackId}"
                is QueuePlace.Manual -> "manual:${place.entryId}"
                is QueuePlace.UpNext -> "next:${place.offset}:${entry.trackId}"
            }
        // Artwork only from the cover store: a remote thumbnail URL is the
        // core's to fetch (it stores one when a track is kept).
        val artwork = entry.coverKey?.let { key -> coverDir?.let { Uri.fromFile(File(it, key)) } }
        val durationMs = entry.durationSecs?.let { it * 1000L }
        val metadata =
            MediaMetadata.Builder()
                .setTitle(entry.title)
                .setArtist(entry.artist)
                .setArtworkUri(artwork)
                .setDurationMs(durationMs)
                .build()
        return MediaItemData.Builder(uid)
            .setMediaItem(
                MediaItem.Builder()
                    .setMediaId(entry.trackId.toString())
                    .setMediaMetadata(metadata)
                    .build(),
            )
            // The core seeks any track it plays; without this the session
            // offers no seek bar.
            .setIsSeekable(true)
            .apply { durationMs?.let { setDurationUs(it * 1000L) } }
            .build()
    }

    override fun getState(): State {
        val rows = items
        val currentId = rows.firstOrNull()?.entry?.trackId
        val position = if (positionTrackId == currentId) positionSecs else 0.0

        val (playbackState, playWhenReady) =
            if (rows.isEmpty()) {
                Player.STATE_IDLE to false
            } else {
                when (coreState) {
                    PlaybackState.LOADING -> Player.STATE_BUFFERING to true
                    PlaybackState.PLAYING -> Player.STATE_READY to true
                    PlaybackState.PAUSED -> Player.STATE_READY to false
                    PlaybackState.STOPPED -> if (ended) Player.STATE_ENDED to false else Player.STATE_IDLE to false
                    null -> Player.STATE_IDLE to false
                }
            }

        val builder =
            State.Builder()
                .setAvailableCommands(AVAILABLE_COMMANDS)
                .setPlaybackState(playbackState)
                .setPlayWhenReady(playWhenReady, Player.PLAY_WHEN_READY_CHANGE_REASON_USER_REQUEST)
                .setPlaylist(rows.map { it.data })
                .setContentPositionMs((position * 1000.0).toLong())

        // The current track is always the first row.
        if (rows.isNotEmpty()) {
            builder.setCurrentMediaItemIndex(0)
        }

        return builder.build()
    }

    override fun handleSetPlayWhenReady(playWhenReady: Boolean): ListenableFuture<*> {
        Log.i(TAG, "handleSetPlayWhenReady($playWhenReady) coreState=$coreState ended=$ended")
        // The core's Resume only continues a paused track. Once stopped --
        // the queue ended, or Stop -- its play button is the toggle, which
        // starts the current track again, as the desktop's play button does.
        // Media3 sends play for both (Util.handlePlayButtonAction).
        val stopped = coreState == PlaybackState.STOPPED
        call {
            when {
                !playWhenReady -> it.pause()
                stopped -> it.togglePlayPause()
                else -> it.resume()
            }
        }
        return Futures.immediateVoidFuture()
    }

    override fun handleRelease(): ListenableFuture<*> {
        audioFocus.release()
        becomingNoisy.release()
        coreCalls.shutdown()
        return Futures.immediateVoidFuture()
    }

    override fun handleStop(): ListenableFuture<*> {
        Log.i(TAG, "handleStop()")
        call { it.stop() }
        return Futures.immediateVoidFuture()
    }

    override fun handleSeek(mediaItemIndex: Int, positionMs: Long, seekCommand: Int): ListenableFuture<*> {
        Log.i(TAG, "handleSeek(index=$mediaItemIndex, positionMs=$positionMs, command=$seekCommand)")
        when (seekCommand) {
            Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM -> call { it.nextTrack() }
            Player.COMMAND_SEEK_TO_PREVIOUS, Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM -> call { it.previousTrack() }
            else -> {
                // C.TIME_UNSET: the item's default position, its start.
                val secs = if (positionMs == C.TIME_UNSET) 0.0 else positionMs / 1000.0
                when (val place = items.getOrNull(mediaItemIndex)?.place) {
                    QueuePlace.Current -> call { it.seek(secs) }
                    is QueuePlace.Manual -> call { it.playQueuedEntry(place.entryId) }
                    is QueuePlace.UpNext -> call { it.playUpcoming(place.offset) }
                    null -> Log.w(TAG, "handleSeek: no queue row at $mediaItemIndex")
                }
            }
        }
        return Futures.immediateVoidFuture()
    }

    companion object {
        private const val TAG = "MusicApp"

        private val AVAILABLE_COMMANDS =
            Player.Commands.Builder()
                .add(Player.COMMAND_PLAY_PAUSE)
                .add(Player.COMMAND_STOP)
                .add(Player.COMMAND_GET_CURRENT_MEDIA_ITEM)
                .add(Player.COMMAND_GET_TIMELINE)
                .add(Player.COMMAND_GET_METADATA)
                .add(Player.COMMAND_SEEK_IN_CURRENT_MEDIA_ITEM)
                .add(Player.COMMAND_SEEK_TO_MEDIA_ITEM)
                .add(Player.COMMAND_SEEK_TO_NEXT)
                .add(Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)
                .add(Player.COMMAND_SEEK_TO_PREVIOUS)
                .add(Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM)
                .build()
    }
}
