package com.kiza2.musicapp

import uniffi.music_ffi.Core
import uniffi.music_ffi.LoopPoints
import uniffi.music_ffi.RepeatMode
import uniffi.music_ffi.Sleep

/**
 * The player group of [Core] (T6): one method per desktop player command,
 * each forwarding to the core method of the same name. No logic of its own;
 * results arrive on the core [uniffi.music_ffi.Listener] (state, progress,
 * queue, errors), not as return values.
 *
 * Threading: every call blocks the calling thread on the core's runtime.
 * They are quick, but still never call them from the main thread.
 * [CorePlayer] sends them from one background thread so they keep their order.
 *
 * Not here, because Android routes audio itself: the desktop's
 * `output_status` and `set_output_device` (see android/rust/src/player.rs).
 */
class PlayerRepository(private val core: Core) {
    // --- queue ---

    fun playQueue(trackIds: List<Long>, startIndex: UInt, contextName: String? = null) =
        core.playQueue(trackIds, startIndex, contextName)

    fun playNext(trackId: Long) = core.playNext(trackId)

    fun addToQueue(trackId: Long) = core.addToQueue(trackId)

    fun removeFromQueue(entryId: ULong) = core.removeFromQueue(entryId)

    fun playQueuedEntry(entryId: ULong) = core.playQueuedEntry(entryId)

    fun playUpcoming(offset: UInt) = core.playUpcoming(offset)

    fun reorderQueue(entryId: ULong, toIndex: UInt) = core.reorderQueue(entryId, toIndex)

    fun clearQueue() = core.clearQueue()

    fun requestQueueState() = core.requestQueueState()

    fun requestPlayerState() = core.requestPlayerState()

    fun setKeepAbandoned(enabled: Boolean) = core.setKeepAbandoned(enabled)

    fun restorePlayback(trackId: Long, positionSecs: Double) = core.restorePlayback(trackId, positionSecs)

    // --- transport ---

    fun togglePlayPause() = core.togglePlayPause()

    fun resume() = core.resume()

    fun pause() = core.pause()

    fun nextTrack() = core.nextTrack()

    fun previousTrack() = core.previousTrack()

    fun stop() = core.stop()

    fun seek(positionSecs: Double) = core.seek(positionSecs)

    // --- modes ---

    fun setRepeat(mode: RepeatMode) = core.setRepeat(mode)

    fun setShuffle(shuffle: Boolean) = core.setShuffle(shuffle)

    fun setLoopQueue(on: Boolean) = core.setLoopQueue(on)

    fun setSleepTimer(sleep: Sleep?) = core.setSleepTimer(sleep)

    fun setLoopPoints(points: LoopPoints?) = core.setLoopPoints(points)

    // --- volume and sound ---

    fun setVolume(volume: Float) = core.setVolume(volume)

    fun setMuted(muted: Boolean) = core.setMuted(muted)

    fun setVolumeCeiling(db: Float) = core.setVolumeCeiling(db)

    fun setNormalize(on: Boolean) = core.setNormalize(on)

    fun setTargetLufs(lufs: Float) = core.setTargetLufs(lufs)

    fun setGapless(on: Boolean) = core.setGapless(on)

    fun setTrimSilence(on: Boolean) = core.setTrimSilence(on)

    fun setEqualizerEnabled(on: Boolean) = core.setEqualizerEnabled(on)

    fun setEqualizerBands(bands: List<Float>) = core.setEqualizerBands(bands)

    fun equalizerBands(): List<Float> = core.equalizerBands()
}
