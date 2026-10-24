package com.kiza2.musicapp

import android.util.Log
import uniffi.music_ffi.Core
import uniffi.music_ffi.LoopPoints
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.RepeatMode
import uniffi.music_ffi.Sleep
import uniffi.music_ffi.TrackInfo

/**
 * The scripted startup run that stands in for the screens until T16-T18.
 * Each step is logged as `demo: <call>` and followed by the listener's
 * state/queue/progress lines it caused. Blocks: runs on the init thread.
 */
internal class StartupDemo(
    private val core: Core,
    private val player: PlayerRepository,
    private val events: CoreEvents,
) {
    fun run(tracks: List<TrackInfo>) {
        if (tracks.size >= 2) {
            exercisePlayer(tracks.map { it.id })
        } else {
            Log.w(TAG, "demo: player exercise skipped, it needs two local tracks")
        }
        playLongTrack()
    }

    /** T6: one call per player feature, each answered by an event. */
    private fun exercisePlayer(ids: List<Long>) {
        step("playQueue($ids, 0, \"Demo tones\")") { player.playQueue(ids, 0u, "Demo tones") }
        step("addToQueue(${ids[1]})") { player.addToQueue(ids[1]) }
        step("playNext(${ids[0]})") { player.playNext(ids[0]) }
        // Entry ids come from the last queue event, as a queue screen's would.
        events.lastQueue?.manual?.lastOrNull()?.entryId?.let { entry ->
            step("reorderQueue($entry, 0)") { player.reorderQueue(entry, 0u) }
        }
        events.lastQueue?.manual?.lastOrNull()?.entryId?.let { entry ->
            step("removeFromQueue($entry)") { player.removeFromQueue(entry) }
        }
        step("seek(5.0)") { player.seek(5.0) }
        step("setVolume(0.6)") { player.setVolume(0.6f) }
        step("setMuted(true)") { player.setMuted(true) }
        step("setMuted(false)") { player.setMuted(false) }
        step("setShuffle(true)") { player.setShuffle(true) }
        step("setShuffle(false)") { player.setShuffle(false) }
        step("setRepeat(ALL)") { player.setRepeat(RepeatMode.ALL) }
        step("setSleepTimer(In(600))") { player.setSleepTimer(Sleep.In(600.0)) }
        step("setSleepTimer(EndOfTrack)") { player.setSleepTimer(Sleep.EndOfTrack) }
        step("setSleepTimer(null)") { player.setSleepTimer(null) }
        // B before A on purpose: the core orders them.
        step("setLoopPoints(8.0, 3.0)") { player.setLoopPoints(LoopPoints(8.0, 3.0)) }
        step("setLoopPoints(null)") { player.setLoopPoints(null) }
        step("clearQueue()") { player.clearQueue() }
    }

    /**
     * A YouTube play (0.6) that also sets up the restore check: the core keeps
     * a resume position only for a long track left at least 2 min in with
     * 5 min to go (`resume_position` in music_core::player), so this seeks a
     * 14:48 film to 200 s and waits for the position to be saved.
     */
    private fun playLongTrack() {
        val id = core.addYoutubeTrack(LONG_VIDEO_ID, LONG_VIDEO_SECS)
        // Real-phone check: loop it, so a long screen-off test ends only if
        // the system stops the app, not because the queue ran out.
        step("setRepeat(ONE)") { player.setRepeat(RepeatMode.ONE) }
        step("playQueue([$id], 0) (YouTube $LONG_VIDEO_ID)") { player.playQueue(listOf(id), 0u) }
        if (!waitUntilPlaying(id)) {
            Log.w(TAG, "demo: track $id did not start within ${PLAY_TIMEOUT_MS / 1000} s, restore check skipped")
            return
        }
        step("seek(200.0)") { player.seek(200.0) }
        // The resume point is saved at most every 5 s while playing.
        Thread.sleep(RESUME_SAVE_MS)
        Log.i(TAG, "demo: done; force-stop and relaunch to see track $id restored near 200 s")
    }

    private fun waitUntilPlaying(trackId: Long): Boolean {
        val deadline = System.currentTimeMillis() + PLAY_TIMEOUT_MS
        while (System.currentTimeMillis() < deadline) {
            val status = events.lastStatus
            if (status?.trackId == trackId && status.state == PlaybackState.PLAYING) return true
            Thread.sleep(250)
        }
        return false
    }

    private fun step(call: String, action: () -> Unit) {
        Log.i(TAG, "demo: $call")
        action()
        Thread.sleep(STEP_MS)
    }

    private companion object {
        const val TAG = "MusicApp"
        const val STEP_MS = 800L
        const val PLAY_TIMEOUT_MS = 90_000L
        const val RESUME_SAVE_MS = 7_000L

        // "Sintel", Blender Foundation open movie (CC BY 3.0), 14:48.
        const val LONG_VIDEO_ID = "eRsGyueVLvQ"
        const val LONG_VIDEO_SECS = 888.0
    }
}
