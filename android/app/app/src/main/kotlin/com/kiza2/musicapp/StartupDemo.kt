package com.kiza2.musicapp

import android.util.Log
import uniffi.music_ffi.Core
import uniffi.music_ffi.Direction
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.LoopPoints
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.PlaylistSort
import uniffi.music_ffi.Provider
import uniffi.music_ffi.RepeatMode
import uniffi.music_ffi.SearchKind
import uniffi.music_ffi.Sleep
import uniffi.music_ffi.Sort
import uniffi.music_ffi.Track

/**
 * The scripted startup run that stands in for the screens until T16-T18.
 * Each step is logged as `demo: <call>` and followed by the listener's
 * state/queue/progress lines it caused, or as `demo: <call> -> <result>`
 * for calls that answer directly. Blocks: runs on the init thread.
 */
internal class StartupDemo(
    private val core: Core,
    private val player: PlayerRepository,
    private val library: LibraryRepository,
    private val playlists: PlaylistRepository,
    private val events: CoreEvents,
) {
    fun run(tracks: List<Track>) {
        exerciseLibrary()?.let(::playSharedTrack)
        exercisePlaylists()
        if (tracks.size >= 2) {
            exercisePlayer(tracks.map { it.id })
        } else {
            Log.w(TAG, "demo: player exercise skipped, it needs two local tracks")
        }
        val longId = playLongTrack()
        // After the YouTube play, so yt-dlp has been through its update check.
        exerciseCollections()
        if (longId != null) {
            Log.i(TAG, "demo: done; force-stop and relaunch to see track $longId restored near 200 s")
        }
    }

    /**
     * T7: the library group over the shared music folder (D6). Expects the
     * fixture files described at [SHARED_SEARCH] in /sdcard/Music. Returns
     * the fixture track it edited, or null if it is not in the library.
     * Leaves the library as it found it: the edit and the tag are undone.
     */
    private fun exerciseLibrary(): Long? {
        show("listLibraryFolders()") { library.listLibraryFolders() }
        show("listTracks()") { library.listTracks().map(::describe) }
        val found = library.queryLibrary(search = SHARED_SEARCH)
        show("queryLibrary(\"$SHARED_SEARCH\")") { found.map(::describe) }
        val track = found.firstOrNull()
        if (track == null) {
            Log.w(TAG, "demo: library steps skipped, no \"$SHARED_SEARCH\" track (push the fixtures to /sdcard/Music)")
            return null
        }
        val id = track.id
        show("trackDetails($id)") { library.trackDetails(id)?.let(::describe) }
        val fileTags = show("trackFileTags($id)") { library.trackFileTags(id) }

        // Edit, then put the file's tags back: the core's documented revert.
        val edited = "${track.title} (edited)"
        show("updateTrackMetadata($id, \"$edited\", ${track.artist}, ${track.album})") {
            library.updateTrackMetadata(id, edited, track.artist, track.album)
        }
        show("listTracks() after the edit") { library.listTracks().filter { it.id == id }.map(::describe) }
        if (fileTags != null) {
            show("updateTrackMetadata($id, file tags)") {
                library.updateTrackMetadata(id, fileTags.title, fileTags.artist, fileTags.album)
            }
            show("listTracks() after the revert") { library.listTracks().filter { it.id == id }.map(::describe) }
        }

        // User tags: assign, filter by it, rename, colour, then remove it again.
        val tag = show("assignTag($id, \"$DEMO_TAG\")") { library.assignTag(id, DEMO_TAG) }
        show("listTrackTags()") { library.listTrackTags().filter { it.tagId == tag.id } }
        show("queryLibrary(tagIds=[${tag.id}])") { library.queryLibrary(tagIds = listOf(tag.id)).map(::describe) }
        show("renameTag(${tag.id}, \"$DEMO_TAG-renamed\")") { library.renameTag(tag.id, "$DEMO_TAG-renamed") }
        val color = show("listTagColors()") { library.listTagColors() }.firstOrNull()
        show("setTagColor(${tag.id}, $color)") { library.setTagColor(tag.id, color) }
        show("listTags()") { library.listTags() }
        show("removeTagFromTrack($id, ${tag.id})") { library.removeTagFromTrack(id, tag.id) }
        show("deleteTag(${tag.id})") { library.deleteTag(tag.id) }

        show("groupTracksByArtist()") {
            library.groupTracksByArtist().map { group -> "${group.artist}: ${group.tracks.size}" }
        }
        show("recentlyPlayed(5)") { library.recentlyPlayed(5u).map(::describe) }
        show("artistLink($id)") { library.artistLink(id) }
        show("filedRemoteIds(YOU_TUBE, [$LONG_VIDEO_ID])") {
            library.filedRemoteIds(Provider.YOU_TUBE, listOf(LONG_VIDEO_ID))
        }
        return id
    }

    /** A file from the shared music folder through the player: decoded by ffmpeg by path. */
    private fun playSharedTrack(id: Long) {
        step("playQueue([$id], 0, \"Shared music\")") { player.playQueue(listOf(id), 0u, "Shared music") }
        if (waitUntilPlaying(id)) {
            Log.i(TAG, "demo: shared track $id is PLAYING")
            Thread.sleep(SHARED_PLAY_MS)
        } else {
            Log.w(TAG, "demo: shared track $id did not start within ${PLAY_TIMEOUT_MS / 1000} s")
        }
    }

    /**
     * T8: the playlists group over the shared fixture tracks (looked up by
     * title, see [SHARED_SEARCH]). Leaves no playlist behind: everything it
     * creates is deleted, and a leftover from a run killed half-way is
     * removed (and logged) first.
     */
    private fun exercisePlaylists() {
        val before = show("listPlaylists()") { playlists.listPlaylists().map(::describe) }
        playlists.listPlaylists().filter { it.name in DEMO_PLAYLIST_NAMES }.forEach { leftover ->
            Log.w(TAG, "demo: removing leftover ${describe(leftover)}")
            playlists.deletePlaylist(leftover.id)
        }
        val fixtures = library.queryLibrary(search = FIXTURE_SEARCH, sort = Sort.TITLE, direction = Direction.ASC)
        show("queryLibrary(\"$FIXTURE_SEARCH\")") { fixtures.map(::describe) }
        if (fixtures.size < 2) {
            Log.w(TAG, "demo: playlist steps skipped, they need both \"$FIXTURE_SEARCH\" fixtures in /sdcard/Music")
            return
        }
        val (first, second) = fixtures.map { it.id }

        val playlist = show("createPlaylist(\"$DEMO_PLAYLIST\")") { playlists.createPlaylist(DEMO_PLAYLIST) }
        val id = playlist.id
        try {
            show("addTracksToPlaylist($id, [$first, $second])") { playlists.addTracksToPlaylist(id, listOf(first, second)) }
            // Idempotent: the second add skips both.
            show("addTracksToPlaylist($id, [$first, $second]) again") {
                playlists.addTracksToPlaylist(id, listOf(first, second))
            }
            showPlaylist(id)
            show("reorderPlaylistTrack($id, $second, 0)") { playlists.reorderPlaylistTrack(id, second, 0) }
            showPlaylist(id)
            show("removeTrackFromPlaylist($id, $second)") { playlists.removeTrackFromPlaylist(id, second) }
            showPlaylist(id)
            show("addTracksToPlaylist($id, [$second])") { playlists.addTracksToPlaylist(id, listOf(second)) }
            show("getPlaylist($id, search=\"Beta\")") {
                playlists.getPlaylist(id, search = "Beta").tracks.map(::describe)
            }
            show("renamePlaylist($id, \"$DEMO_PLAYLIST_RENAMED\")") { playlists.renamePlaylist(id, DEMO_PLAYLIST_RENAMED) }
            show("listPlaylists(NAME, ASC)") {
                playlists.listPlaylists(PlaylistSort.NAME, Direction.ASC).map(::describe)
            }

            playPlaylist(id)
            show("listPlaylists(LAST_PLAYED)") { playlists.listPlaylists(PlaylistSort.LAST_PLAYED).map(::describe) }

            // An artist collection: the rule fills it from the library.
            show("listLibraryArtists()") { playlists.listLibraryArtists() }
            val artist = fixtures.first().artist
            if (artist != null) {
                val ruled = show("addPlaylistArtistRule($id, \"$artist\")") {
                    playlists.addPlaylistArtistRule(id, artist)
                }
                showPlaylist(id)
                ruled.artistRules.forEach { rule ->
                    show("removePlaylistArtistRule($id, \"${rule.artistKey}\")") {
                        playlists.removePlaylistArtistRule(id, rule.artistKey)
                    }
                }
            }
            // The fixtures are already in the library, so nothing is newly filed.
            show("addPlaylistToLibrary($id)") { playlists.addPlaylistToLibrary(id) }

            val imported = show("importPlaylist(\"$DEMO_IMPORT\", YOU_TUBE, $IMPORT_URL, [$first, $second])") {
                playlists.importPlaylist(DEMO_IMPORT, Provider.YOU_TUBE, IMPORT_URL, listOf(first, second))
            }
            show("deletePlaylist(${imported.id})") { playlists.deletePlaylist(imported.id) }
        } finally {
            show("deletePlaylist($id)") { playlists.deletePlaylist(id) }
        }
        val after = show("listPlaylists() after the deletes") { playlists.listPlaylists().map(::describe) }
        Log.i(TAG, "demo: playlists residue check: ${if (after == before) "none" else "before=$before after=$after"}")
    }

    /** As the desktop's playlist play: the player's queue with the name as context, then the play count. */
    private fun playPlaylist(id: Long) {
        val detail = playlists.getPlaylist(id)
        val ids = detail.tracks.map { it.id }
        val name = detail.playlist.name
        step("playQueue($ids, 0, \"$name\")") { player.playQueue(ids, 0u, name) }
        if (waitUntilPlaying(ids.first())) {
            Log.i(TAG, "demo: playlist $id PLAYING track ${ids.first()}, queue context=${events.lastQueue?.contextName}")
            Thread.sleep(SHARED_PLAY_MS)
        } else {
            Log.w(TAG, "demo: playlist $id did not start within ${PLAY_TIMEOUT_MS / 1000} s")
        }
        show("markPlaylistPlayed($id)") { playlists.markPlaylistPlayed(id) }
    }

    private fun showPlaylist(id: Long) {
        show("getPlaylist($id)") {
            playlists.getPlaylist(id).let { "${describe(it.playlist)} tracks=${it.tracks.map { t -> "${t.id}:${t.title}" }}" }
        }
    }

    /**
     * T8: provider collections, one call each. These run yt-dlp over the
     * network, so a failure is logged as a warning rather than ending the demo.
     */
    private fun exerciseCollections() {
        show("maxExpandedTracks()") { playlists.maxExpandedTracks() }
        try {
            val found = playlists.searchCollections(Provider.YOU_TUBE, SearchKind.PLAYLIST, COLLECTION_QUERY)
            Log.i(
                TAG,
                "demo: searchCollections(YOU_TUBE, PLAYLIST, \"$COLLECTION_QUERY\") -> " +
                    "${found.size} collections, first: ${found.firstOrNull()}",
            )
            val collection = found.firstOrNull()
            if (collection == null) {
                Log.w(TAG, "demo: no collection found to expand")
                return
            }
            show("expandCollection(YOU_TUBE, ${collection.kind}, ${collection.url})") {
                playlists.expandCollection(Provider.YOU_TUBE, collection.kind, collection.url).let { expansion ->
                    "\"${expansion.collection.title}\" items=${expansion.collection.itemCount} " +
                        "tracks=${expansion.tracks.size} first=${expansion.tracks.take(3).map { it.title }}"
                }
            }
        } catch (e: FfiException) {
            Log.w(TAG, "demo: collections step failed: ${e.message}")
        }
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
    private fun playLongTrack(): Long? {
        val id = core.addYoutubeTrack(LONG_VIDEO_ID, LONG_VIDEO_SECS)
        // Real-phone check: loop it, so a long screen-off test ends only if
        // the system stops the app, not because the queue ran out.
        step("setRepeat(ONE)") { player.setRepeat(RepeatMode.ONE) }
        step("playQueue([$id], 0) (YouTube $LONG_VIDEO_ID)") { player.playQueue(listOf(id), 0u) }
        if (!waitUntilPlaying(id)) {
            Log.w(TAG, "demo: track $id did not start within ${PLAY_TIMEOUT_MS / 1000} s, restore check skipped")
            return null
        }
        step("seek(200.0)") { player.seek(200.0) }
        // The resume point is saved at most every 5 s while playing.
        Thread.sleep(RESUME_SAVE_MS)
        return id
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

    /** A call that answers directly: logged with its result, no wait. */
    private fun <T> show(call: String, action: () -> T): T {
        val result = action()
        Log.i(TAG, "demo: $call -> ${if (result is Unit) "ok" else result}")
        return result
    }

    private fun describe(track: Track) =
        "${track.id}:${track.source} \"${track.title}\" by ${track.artist} (${track.album}, ${track.durationSecs} s)"

    private fun describe(playlist: Playlist) =
        "${playlist.id}:\"${playlist.name}\" tracks=${playlist.trackCount} source=${playlist.source} " +
            "rules=${playlist.artistRules.map { it.label }}"

    private companion object {
        const val TAG = "MusicApp"
        const val STEP_MS = 800L
        const val PLAY_TIMEOUT_MS = 90_000L
        const val RESUME_SAVE_MS = 7_000L
        const val SHARED_PLAY_MS = 4_000L

        // Matches the fixture "Android Shared Alpha" (artist "Fixture Artist A",
        // album "T7 Fixtures"), a tagged tone made with the host's ffmpeg:
        //   ffmpeg -f lavfi -i sine=440:duration=20 -metadata title="Android Shared Alpha"
        //     -metadata artist="Fixture Artist A" -metadata album="T7 Fixtures" alpha.m4a
        // and pushed to /sdcard/Music (a second one, "... Beta", is optional).
        const val SHARED_SEARCH = "Shared Alpha"
        const val DEMO_TAG = "t7-demo"

        // Both fixtures ("Android Shared Alpha" and "... Beta"), for the playlist steps.
        const val FIXTURE_SEARCH = "Android Shared"
        const val DEMO_PLAYLIST = "t8-demo"
        const val DEMO_PLAYLIST_RENAMED = "t8-demo-renamed"
        const val DEMO_IMPORT = "t8-demo-import"
        val DEMO_PLAYLIST_NAMES = setOf(DEMO_PLAYLIST, DEMO_PLAYLIST_RENAMED, DEMO_IMPORT)
        // Stored as the import's source, never fetched.
        const val IMPORT_URL = "https://www.youtube.com/playlist?list=PLt8demo"
        const val COLLECTION_QUERY = "Blender open movie"

        // "Sintel", Blender Foundation open movie (CC BY 3.0), 14:48.
        const val LONG_VIDEO_ID = "eRsGyueVLvQ"
        const val LONG_VIDEO_SECS = 888.0
    }
}
