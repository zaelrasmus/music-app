package com.kiza2.musicapp

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.Player
import androidx.media3.common.SimpleBasePlayer
import androidx.media3.common.util.UnstableApi
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import java.util.concurrent.Executors
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.Track

/**
 * Adapts the core's push-based [Listener] callbacks (0.4) to Media3's
 * pull-based [SimpleBasePlayer.getState]. All mutation and [invalidateState]
 * happen on the player's own Looper; callbacks that arrive on core threads
 * are posted there first. Calls into the core go the other way, off the
 * Looper, through [PlayerRepository].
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
    @Volatile private var currentTrackId: Long? = null
    @Volatile private var positionSecs: Double = 0.0
    @Volatile private var ended: Boolean = false
    @Volatile private var tracks: List<Track> = emptyList()

    fun setPlayer(newPlayer: PlayerRepository) {
        player = newPlayer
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

    fun setTracks(newTracks: List<Track>) {
        mainHandler.post {
            tracks = newTracks
            invalidateState()
        }
    }

    fun onCoreState(state: PlaybackState, trackId: Long?) {
        mainHandler.post {
            coreState = state
            currentTrackId = trackId
            if (state != PlaybackState.STOPPED) ended = false
            audioFocus.onCoreState(state)
            becomingNoisy.onCoreState(state)
            invalidateState()
        }
    }

    fun onCoreProgress(trackId: Long?, positionSecsValue: Double) {
        mainHandler.post {
            if (trackId != null) currentTrackId = trackId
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

    override fun getState(): State {
        val items =
            tracks.map { track ->
                MediaItemData.Builder(track.id)
                    .setMediaItem(
                        MediaItem.Builder()
                            .setMediaId(track.id.toString())
                            .setMediaMetadata(
                                MediaMetadata.Builder()
                                    .setTitle(track.title)
                                    .setArtist(track.artist)
                                    .build(),
                            )
                            .build(),
                    )
                    .apply { track.durationSecs?.let { setDurationUs(it * 1_000_000L) } }
                    .build()
            }

        val currentIndex = tracks.indexOfFirst { it.id == currentTrackId }.let { if (it < 0) 0 else it }

        val (playbackState, playWhenReady) =
            if (items.isEmpty()) {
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
                .setPlaylist(items)
                .setContentPositionMs((positionSecs * 1000.0).toLong())

        if (items.isNotEmpty()) {
            builder.setCurrentMediaItemIndex(currentIndex)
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
                val currentIndex = tracks.indexOfFirst { it.id == currentTrackId }
                if (mediaItemIndex != currentIndex) {
                    val ids = tracks.map { it.id }
                    call { it.playQueue(ids, mediaItemIndex.toUInt()) }
                } else {
                    call { it.seek(positionMs / 1000.0) }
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
