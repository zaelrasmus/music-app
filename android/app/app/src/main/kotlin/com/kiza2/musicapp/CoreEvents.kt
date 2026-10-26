package com.kiza2.musicapp

import android.util.Log
import androidx.annotation.OptIn
import androidx.media3.common.util.UnstableApi
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.music_ffi.AppEvent
import uniffi.music_ffi.Listener
import uniffi.music_ffi.PlayerProgress
import uniffi.music_ffi.PlayerStatus
import uniffi.music_ffi.QueueState

/**
 * The one stream every core event arrives on (T3), fanned out (T16) to:
 * - the media session's [CorePlayer], called directly as each event arrives
 *   (it posts to its own Looper), while a [PlaybackService] has one attached;
 * - flows the screens observe: the last status, progress and queue as
 *   [StateFlow]s, errors and app events as [SharedFlow]s (one-shot, not
 *   replayed to a screen that starts collecting later).
 *
 * Called from core threads. Holds the core's records as they came; nothing
 * here derives state of its own (S5).
 */
@OptIn(UnstableApi::class)
internal class CoreEvents : Listener {
    private val statusFlow = MutableStateFlow<PlayerStatus?>(null)
    private val progressFlow = MutableStateFlow<PlayerProgress?>(null)
    private val queueFlow = MutableStateFlow<QueueState?>(null)
    private val errorFlow =
        MutableSharedFlow<String>(extraBufferCapacity = 16, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    private val appEventFlow =
        MutableSharedFlow<AppEvent>(extraBufferCapacity = 64, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    private val stateReportFlow =
        MutableSharedFlow<PlayerStatus>(extraBufferCapacity = 16, onBufferOverflow = BufferOverflow.DROP_OLDEST)

    /** Null until the core reports its first state. */
    val status: StateFlow<PlayerStatus?> = statusFlow.asStateFlow()

    /** Null until the core reports its first position. */
    val progress: StateFlow<PlayerProgress?> = progressFlow.asStateFlow()

    /** Null until the core reports its first queue. */
    val queue: StateFlow<QueueState?> = queueFlow.asStateFlow()

    /** The core's error messages, and those of commands it refused ([CoreHost.call]). */
    val errors: SharedFlow<String> = errorFlow.asSharedFlow()

    val appEvents: SharedFlow<AppEvent> = appEventFlow.asSharedFlow()

    /**
     * Every state the core reports, equal ones included ([status] drops a
     * repeat). Settings (T19) reads `settings()` again on each: a player
     * setter followed by `requestPlayerState` is answered here once the
     * player has applied it.
     */
    val stateReports: SharedFlow<PlayerStatus> = stateReportFlow.asSharedFlow()

    // The session's player while a PlaybackService is alive; the core
    // outlives it (CoreHost), so it comes and goes.
    @Volatile private var player: CorePlayer? = null

    // For the startup demo, which reads the last values directly.
    val lastStatus: PlayerStatus? get() = status.value
    val lastQueue: QueueState? get() = queue.value

    @Volatile var lastDownloads: AppEvent.DownloadActivity? = null
        private set

    /** How many times a queue has ended by itself. */
    @Volatile var endedCount = 0
        private set

    /** Starts forwarding to [newPlayer], which first catches up with what was reported before it existed. */
    fun attach(newPlayer: CorePlayer) {
        player = newPlayer
        newPlayer.catchUp(this)
    }

    fun detach(oldPlayer: CorePlayer) {
        if (player === oldPlayer) player = null
    }

    /** A command the core refused ([uniffi.music_ffi.FfiException]): shown like its errors. */
    fun commandFailed(message: String) {
        errorFlow.tryEmit(message)
    }

    override fun onState(status: PlayerStatus) {
        statusFlow.value = status
        stateReportFlow.tryEmit(status)
        Log.i(
            TAG,
            "state=${status.state} trackId=${status.trackId} repeat=${status.repeat} " +
                "shuffle=${status.shuffle} volume=${status.volume} muted=${status.muted} " +
                "context=${status.contextPosition}/${status.contextLength} manual=${status.manualLength} " +
                "sleepIn=${status.sleepInSecs} sleepAfterTrack=${status.sleepAfterTrack} " +
                "loop=${status.loopPoints?.let { "${it.startSecs}-${it.endSecs}" }}",
        )
        player?.onCoreState(status.state)
    }

    override fun onProgress(progress: PlayerProgress) {
        progressFlow.value = progress
        Log.i(TAG, "progress trackId=${progress.trackId} position=${progress.positionSecs}")
        player?.onCoreProgress(progress.trackId, progress.positionSecs)
    }

    override fun onError(message: String) {
        Log.e(TAG, "error: $message")
        errorFlow.tryEmit(message)
    }

    override fun onQueue(queue: QueueState) {
        queueFlow.value = queue
        Log.i(
            TAG,
            "queue current=${queue.current?.trackId} " +
                "manual=${queue.manual.map { "${it.entryId}:${it.trackId}" }} " +
                "upNext=${queue.upNext.map { it.trackId }} context=${queue.contextName} " +
                "remaining=${queue.contextRemaining}",
        )
        player?.onCoreQueue(queue)
    }

    override fun onEnded() {
        endedCount++
        Log.i(TAG, "ended")
        player?.onCoreEnded()
    }

    override fun onAppEvent(event: AppEvent) {
        if (event is AppEvent.DownloadActivity) lastDownloads = event
        if (event is AppEvent.CoverReady) player?.onCoverReady(event.trackId)
        appEventFlow.tryEmit(event)
        // ScanFinished is an object, whose toString is a hash.
        Log.i(TAG, "app event: ${if (event is AppEvent.ScanFinished) "ScanFinished" else event}")
    }

    private companion object {
        const val TAG = "MusicApp"
    }
}
