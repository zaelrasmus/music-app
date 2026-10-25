package com.kiza2.musicapp

import android.graphics.Bitmap
import android.graphics.Color
import android.media.AudioManager
import android.util.Log
import android.view.KeyEvent
import java.io.File
import uniffi.music_ffi.Direction
import uniffi.music_ffi.DownloadJobState
import uniffi.music_ffi.DownloadSnapshot
import uniffi.music_ffi.FfiException
import uniffi.music_ffi.LoopPoints
import uniffi.music_ffi.PlaybackState
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.PlaylistSort
import uniffi.music_ffi.Provider
import uniffi.music_ffi.RepeatMode
import uniffi.music_ffi.SearchKind
import uniffi.music_ffi.SearchResult
import uniffi.music_ffi.Settings
import uniffi.music_ffi.Sleep
import uniffi.music_ffi.Sort
import uniffi.music_ffi.Track

/**
 * The scripted run that exercised the bridge before the screens existed
 * (T16-T18). Debug builds only, started by MainActivity's `demo` extra
 * through [CoreHost.runDemo]; a normal launch never runs it.
 * Each step is logged as `demo: <call>` and followed by the listener's
 * state/queue/progress lines it caused, or as `demo: <call> -> <result>`
 * for calls that answer directly. Blocks: runs on its own thread.
 */
internal class StartupDemo(
    private val player: PlayerRepository,
    private val library: LibraryRepository,
    private val playlists: PlaylistRepository,
    private val discover: DiscoverRepository,
    private val downloads: DownloadRepository,
    private val app: AppRepository,
    private val events: CoreEvents,
    /** [DownloadStorage.folder], the folder startup chose for downloads. */
    private val appMusic: File?,
    /**
     * The app's cache dir, for a second cache folder to move to and back, and
     * for the image the playlist cover steps pick.
     */
    private val cacheRoot: File,
    /** For the replay steps' media keys, which go through the system to the session. */
    private val audioManager: AudioManager,
) {
    /** The radio steps' seed, a song of a few minutes; reused by the cache steps. */
    private var radioSeedId: Long? = null

    fun run(tracks: List<Track>) {
        // First: nothing in this process may have run yt-dlp before it.
        exerciseFirstPlay()
        exerciseApp()
        exerciseLibrary()?.let(::playSharedTrack)
        exercisePlaylists()
        exercisePlaylistCover()
        if (tracks.size >= 2) {
            exercisePlayer(tracks.map { it.id })
            // The player saves what it was told: volume and repeat as just set.
            show("settings() after the player steps") { describe(app.settings()) }
        } else {
            Log.w(TAG, "demo: player exercise skipped, it needs two local tracks")
        }
        val saved = exerciseDiscover()
        // Before the long play: the restore check needs it to be the last
        // track of the session.
        if (saved != null) exerciseRadio()
        // Also before the long play: these play a short track.
        exerciseDownloads()?.let(::exerciseAudioCache)
        // Also before the long play: a short queue has to end.
        exerciseReplay(tracks)
        // Also before the long play: it plays two local tracks.
        exerciseNowPlaying()
        val longId = saved?.let(::playLongTrack)
        longId?.let(::keepForCover)
        // After the YouTube play, so yt-dlp has been through its update check.
        exerciseCollections()
        if (longId != null) {
            // The resume point the restore check will put back.
            show("settings() at the end") { describe(app.settings()) }
            Log.i(TAG, "demo: done; force-stop and relaunch to see track $longId restored near 200 s")
        }
    }

    /**
     * T15: first-play latency, measured before anything else in this process
     * has run yt-dlp, so the core's in-memory stream URL cache is empty. Plays
     * the restored YouTube track (the last run's long play); on a fresh
     * install, where nothing was restored, searches and saves it first, as a
     * search screen would. Then queues a second YouTube track, which makes the
     * core prefetch its stream (`prefetch_next` runs on every queue change),
     * waits [PREFETCH_WAIT_MS] and presses Next: a prefetched track starts
     * with no new `ytdlp-shim: running` line. Each time is play call ->
     * PLAYING as this side sees it; the shim's `resolved in` lines give the
     * yt-dlp part. Leaves the player stopped.
     */
    private fun exerciseFirstPlay() {
        val restored = events.lastStatus?.trackId?.let(library::trackDetails)?.takeIf { it.source == "youtube" }
        var others = emptyList<Long>()
        val first = restored?.id ?: try {
            Log.i(TAG, "demo: first play: nothing restored, searching first")
            val found = discover.searchProvider(Provider.YOU_TUBE, YOUTUBE_QUERY, 5u)
            val chosen = found.firstOrNull { it.remoteId == LONG_VIDEO_ID } ?: run {
                Log.w(TAG, "demo: first play: $LONG_VIDEO_ID not among the results, skipped")
                return
            }
            others = found.filter { it.remoteId != LONG_VIDEO_ID }.take(1).map(discover::saveRemoteTrack)
            discover.saveRemoteTrack(chosen)
        } catch (e: FfiException) {
            Log.w(TAG, "demo: first play: search failed: ${e.message}")
            return
        }
        val next = others.firstOrNull()
            ?: library.recentlyPlayed(RECENT_LIMIT).firstOrNull { it.source == "youtube" && it.id != first }?.id
        Log.i(TAG, "demo: first play: cachedTrackIds=${downloads.cachedTrackIds()} (a cached track would skip yt-dlp)")
        // A queue that ends at its last track: Next must move on, not repeat.
        step("setRepeat(OFF)") { player.setRepeat(RepeatMode.OFF) }
        try {
            val cold = timedPlay(first, "playQueue([$first], 0) (first play, cold)") ?: return
            Log.i(TAG, "demo: first play: track $first PLAYING after $cold ms (cold)")
            if (next == null) {
                Log.w(TAG, "demo: first play: no second YouTube track saved, prefetch step skipped")
                return
            }
            step("addToQueue($next) (the core prefetches it now)") { player.addToQueue(next) }
            Thread.sleep(PREFETCH_WAIT_MS)
            Log.i(TAG, "demo: nextTrack() (to $next, prefetched)")
            val start = System.currentTimeMillis()
            player.nextTrack()
            if (waitUntilPlaying(next)) {
                Log.i(TAG, "demo: first play: next track $next PLAYING after ${System.currentTimeMillis() - start} ms (prefetched)")
            } else {
                Log.w(TAG, "demo: first play: track $next did not start within ${PLAY_TIMEOUT_MS / 1000} s")
            }
        } finally {
            step("stop()") { player.stop() }
        }
    }

    /**
     * T11: the app-wide answers a screen asks for at startup: the settings as
     * Core() restored them (the previous run's), whether anything can play,
     * and where cover files live.
     */
    private fun exerciseApp() {
        show("settings()") { describe(app.settings()) }
        show("decoderStatus()") { app.decoderStatus() }
        show("coverDir()") { app.coverDir() }
    }

    /**
     * T11: a playlist cover picked from a file (a small PNG this step writes
     * to the cache dir): set, seen on the playlist, cleared, playlist deleted.
     * The core leaves the cleared cover's file for the next sweep, so this
     * logs whether it is still there; the next startup's sweep removes it
     * (see the cover files CoreHost logs before the scan). Leaves no
     * playlist and no picked image behind.
     */
    private fun exercisePlaylistCover() {
        val coverDir = File(app.coverDir())
        playlists.listPlaylists().filter { it.name == DEMO_COVER_PLAYLIST }.forEach { leftover ->
            Log.w(TAG, "demo: removing leftover ${describe(leftover)}")
            playlists.deletePlaylist(leftover.id)
        }
        val before = playlists.listPlaylists().map(::describe)
        val picked = File(cacheRoot, DEMO_COVER_FILE)
        writeDemoImage(picked)
        val id = show("createPlaylist(\"$DEMO_COVER_PLAYLIST\")") { playlists.createPlaylist(DEMO_COVER_PLAYLIST) }.id
        var key: String? = null
        try {
            show("setPlaylistCover($id, ${picked.absolutePath})") { app.setPlaylistCover(id, picked.absolutePath) }
            key = show("getPlaylist($id).playlist.coverKey") { playlists.getPlaylist(id).playlist.coverKey }
            key?.let { showCoverFile(coverDir, it, "after the set") }
            show("clearPlaylistCover($id)") { app.clearPlaylistCover(id) }
            show("getPlaylist($id).playlist.coverKey") { playlists.getPlaylist(id).playlist.coverKey }
            key?.let { showCoverFile(coverDir, it, "after the clear (left for the next sweep)") }
        } finally {
            show("deletePlaylist($id)") { playlists.deletePlaylist(id) }
        }
        // The core refuses a playlist that is gone.
        attempt("setPlaylistCover($id, ${picked.absolutePath}) (deleted playlist)") {
            app.setPlaylistCover(id, picked.absolutePath)
        }
        picked.delete()
        val after = playlists.listPlaylists().map(::describe)
        Log.i(
            TAG,
            "demo: playlist cover residue check: ${if (after == before) "none" else "before=$before after=$after"}, " +
                "picked image deleted=${!picked.exists()}",
        )
    }

    /** A 64x64 single-colour PNG at [file], as a picked image would be. */
    private fun writeDemoImage(file: File) {
        val bitmap = Bitmap.createBitmap(64, 64, Bitmap.Config.ARGB_8888)
        bitmap.eraseColor(Color.rgb(0x2a, 0x6f, 0xdb))
        file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }
        bitmap.recycle()
    }

    private fun showCoverFile(coverDir: File, key: String, moment: String) {
        val file = File(coverDir, key)
        Log.i(TAG, "demo: cover file $key $moment: exists=${file.exists()} (${file.length()} bytes)")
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
     * T9: provider search and saving, as a search screen would: list the
     * providers, search each, save the chosen result (twice: the core returns
     * the same row) and a batch. Chooses [LONG_VIDEO_ID] from the results,
     * since the restore check needs a long track with a known duration, and
     * returns its id. These run yt-dlp over the network, so a failure is
     * logged as a warning and the YouTube steps after it are skipped.
     * Saved rows stay, as the core keeps every saved track.
     */
    private fun exerciseDiscover(): Long? {
        show("listProviders()") {
            discover.listProviders().map { "${it.id}:${it.name} kinds=${it.kinds}" }
        }
        try {
            val found = discover.searchProvider(Provider.YOU_TUBE, YOUTUBE_QUERY, 5u)
            Log.i(TAG, "demo: searchProvider(YOU_TUBE, \"$YOUTUBE_QUERY\", 5) -> ${found.map(::describe)}")
            show("searchProvider(SOUND_CLOUD, \"$SOUNDCLOUD_QUERY\", 3)") {
                discover.searchProvider(Provider.SOUND_CLOUD, SOUNDCLOUD_QUERY, 3u).map(::describe)
            }
            show("searchYtMusic(\"$YOUTUBE_QUERY\", 3)") {
                discover.searchYtMusic(YOUTUBE_QUERY, 3u).map(::describe)
            }
            val chosen = found.firstOrNull { it.remoteId == LONG_VIDEO_ID }
            if (chosen == null) {
                Log.w(TAG, "demo: $LONG_VIDEO_ID not among the results, YouTube steps skipped")
                return null
            }
            val id = show("saveRemoteTrack(${describe(chosen)})") { discover.saveRemoteTrack(chosen) }
            show("saveRemoteTrack(same result) again") { discover.saveRemoteTrack(chosen) }
            val others = found.filter { it.remoteId != LONG_VIDEO_ID }.take(2)
            show("saveRemoteTracks(${others.map { it.remoteId }})") { discover.saveRemoteTracks(others) }
            show("trackArtists(${chosen.remoteUrl})") { discover.trackArtists(chosen.remoteUrl) }
            return id
        } catch (e: FfiException) {
            Log.w(TAG, "demo: discover step failed: ${e.message}")
            return null
        }
    }

    /**
     * T9: autoplay, seeded by a music track found through the YouTube Music
     * search (a film such as [LONG_VIDEO_ID] has no YouTube mix, so no
     * station). A station built directly ([DiscoverRepository.stationFor]),
     * then the radio inside the core: enabled, the seed played as a one-track
     * queue (so it fetches a station ahead) and sought to its last seconds, so
     * the queue ends by itself and the station starts as its own context.
     * Disabled again at the end, whatever happened.
     */
    private fun exerciseRadio() {
        val seed: SearchResult
        val id: Long
        try {
            seed = discover.searchYtMusic(RADIO_QUERY, 3u).firstOrNull { it.durationSecs != null } ?: run {
                Log.w(TAG, "demo: no result for \"$RADIO_QUERY\", radio steps skipped")
                return
            }
            id = show("saveRemoteTrack(${describe(seed)})") { discover.saveRemoteTrack(seed) }
            radioSeedId = id
            show("stationFor($id, [])") {
                discover.stationFor(id, emptyList()).let { "seededBy=\"${it.seededBy}\" trackIds=${it.trackIds}" }
            }
        } catch (e: FfiException) {
            Log.w(TAG, "demo: radio seed or station failed: ${e.message}")
            return
        }
        val tail = (seed.durationSecs ?: 0.0) - RADIO_TAIL_SECS
        show("radioStatus()") { discover.radioStatus() }
        // Autoplay never runs under repeat or a looping queue: those never end.
        step("setRepeat(OFF)") { player.setRepeat(RepeatMode.OFF) }
        if (events.lastStatus?.loopQueue == true) step("setLoopQueue(false)") { player.setLoopQueue(false) }
        try {
            step("setAutoplayRadio(true)") { discover.setAutoplayRadio(true) }
            step("playQueue([$id], 0) (radio seed)") { player.playQueue(listOf(id), 0u) }
            if (!waitUntilPlaying(id)) {
                Log.w(TAG, "demo: radio seed $id did not start within ${PLAY_TIMEOUT_MS / 1000} s, radio steps skipped")
                return
            }
            step("seek($tail)") { player.seek(tail) }
            val started = waitFor(RADIO_TIMEOUT_MS) {
                val queue = events.lastQueue
                val status = events.lastStatus
                queue?.contextName?.startsWith(RADIO_CONTEXT) == true &&
                    status?.state == PlaybackState.PLAYING && status.trackId == queue.current?.trackId
            }
            val queue = events.lastQueue
            if (started && queue != null) {
                Log.i(
                    TAG,
                    "demo: radio PLAYING track ${queue.current?.trackId} \"${queue.current?.title}\", " +
                        "context=${queue.contextName}, queued=${queue.upNext.map { it.trackId }} " +
                        "+${queue.contextRemaining} more",
                )
                show("radioStatus()") { discover.radioStatus() }
                Thread.sleep(SHARED_PLAY_MS)
            } else {
                Log.w(TAG, "demo: no radio station started within ${RADIO_TIMEOUT_MS / 1000} s")
            }
        } finally {
            step("setAutoplayRadio(false)") { discover.setAutoplayRadio(false) }
            show("radioStatus()") { discover.radioStatus() }
            step("stop()") { player.stop() }
        }
    }

    /**
     * T10: the download folder, then a short YouTube result ([SHORT_VIDEO_ID],
     * found by searching) downloaded by the core's worker, moved, played from
     * disk and deleted again. Returns its id (saved, no longer downloaded),
     * or null if it could not be downloaded. Leaves no file and no playlist
     * behind, and the download folder on its default.
     */
    private fun exerciseDownloads(): Long? {
        probeSharedMusic()
        val appMusic = appMusic ?: run {
            Log.w(TAG, "demo: no app music folder (shared storage unavailable), download steps skipped")
            return null
        }
        // T10a: the app's music folder is the default Core() was given, so a
        // reset lands there too, every time (no startup re-pointing).
        val app = appMusic.absolutePath
        show("setDownloadFolder($app) (probe 2: the app's music folder)") { downloads.setDownloadFolder(app) }
        show("setDownloadFolder(null) (reset: the host default)") { downloads.setDownloadFolder(null) }
        show("downloadFolder()") { downloads.downloadFolder() }
        // A second folder beside it, for the move there and back. Created
        // first: the core only accepts a folder that exists, as one a
        // folder picker would return.
        val elsewhere = File(appMusic.parentFile, MOVE_FOLDER).apply { mkdirs() }

        val short: SearchResult
        val other: SearchResult?
        try {
            val found = discover.searchProvider(Provider.YOU_TUBE, SHORT_QUERY, 5u)
            Log.i(TAG, "demo: searchProvider(YOU_TUBE, \"$SHORT_QUERY\", 5) -> ${found.map(::describe)}")
            short = found.firstOrNull { it.remoteId == SHORT_VIDEO_ID } ?: run {
                Log.w(TAG, "demo: $SHORT_VIDEO_ID not among the results, download steps skipped")
                return null
            }
            // A second short result, queued behind the first and cancelled.
            other = found.firstOrNull { it.remoteId != SHORT_VIDEO_ID && (it.durationSecs ?: Double.MAX_VALUE) <= OTHER_MAX_SECS }
        } catch (e: FfiException) {
            Log.w(TAG, "demo: download search failed: ${e.message}")
            return null
        }
        val id = show("saveRemoteTrack(${describe(short)})") { discover.saveRemoteTrack(short) }
        val otherId = other?.let { show("saveRemoteTrack(${describe(it)})") { discover.saveRemoteTrack(it) } }
        undownload(listOfNotNull(id, otherId), "leftover")

        playlists.listPlaylists().filter { it.name == DEMO_DOWNLOADS_PLAYLIST }.forEach { leftover ->
            Log.w(TAG, "demo: removing leftover ${describe(leftover)}")
            playlists.deletePlaylist(leftover.id)
        }
        val playlist = show("createPlaylist(\"$DEMO_DOWNLOADS_PLAYLIST\")") { playlists.createPlaylist(DEMO_DOWNLOADS_PLAYLIST) }
        try {
            show("addTracksToPlaylist(${playlist.id}, ${listOfNotNull(id, otherId)})") {
                playlists.addTracksToPlaylist(playlist.id, listOfNotNull(id, otherId))
            }
            show("downloadTrack($id)") { downloads.downloadTrack(id) }
            if (otherId != null) {
                // The first is already queued or running, so only the other is added.
                show("downloadPlaylist(${playlist.id})") { downloads.downloadPlaylist(playlist.id) }
                downloads.downloadActivity().jobs.filter { it.state == DownloadJobState.QUEUED }.forEach { job ->
                    show("cancelDownload(${job.id}) (track ${job.trackId})") { downloads.cancelDownload(job.id) }
                }
            }
            show("downloadActivity()") { describe(downloads.downloadActivity()) }
            val finished = waitFor(DOWNLOAD_TIMEOUT_MS) {
                downloads.downloadActivity().jobs.any {
                    it.trackId == id && (it.state == DownloadJobState.DONE || it.state == DownloadJobState.FAILED)
                }
            }
            val job = downloads.downloadActivity().jobs.firstOrNull { it.trackId == id }
            if (!finished || job?.state != DownloadJobState.DONE) {
                Log.w(TAG, "demo: download of track $id did not finish: ${job?.state} ${job?.error}")
                return null
            }
            Log.i(TAG, "demo: download of track $id DONE")
            show("trackDetails($id)") { library.trackDetails(id)?.let(::describe) }
            showFiles(appMusic)
            show("downloadFolder()") { downloads.downloadFolder() }
            attempt("downloadTrack($id) again") { downloads.downloadTrack(id) }
            show("clearFinishedDownloads()") { downloads.clearFinishedDownloads() }
            show("downloadActivity()") { describe(downloads.downloadActivity()) }

            // Moved to another folder and back to the default, row by row.
            show("setDownloadFolder(${elsewhere.absolutePath})") { downloads.setDownloadFolder(elsewhere.absolutePath) }
            show("moveDownloads()") { downloads.moveDownloads() }
            showFiles(elsewhere)
            show("setDownloadFolder(null)") { downloads.setDownloadFolder(null) }
            show("moveDownloads()") { downloads.moveDownloads() }
            showFiles(appMusic)

            // A downloaded track plays from its file.
            step("playQueue([$id], 0) (downloaded)") { player.playQueue(listOf(id), 0u) }
            if (waitUntilPlaying(id)) {
                Log.i(TAG, "demo: downloaded track $id is PLAYING")
                Thread.sleep(SHARED_PLAY_MS)
            } else {
                Log.w(TAG, "demo: downloaded track $id did not start within ${PLAY_TIMEOUT_MS / 1000} s")
            }
            step("stop()") { player.stop() }

            show("deleteDownload($id)") { downloads.deleteDownload(id) }
            show("trackDetails($id)") { library.trackDetails(id)?.let(::describe) }
            showFiles(appMusic)
            show("downloadFolder()") { downloads.downloadFolder() }
            return id
        } finally {
            show("deletePlaylist(${playlist.id})") { playlists.deletePlaylist(playlist.id) }
            // Anything still on disk: a cancel that lost the race, or a step that failed.
            undownload(listOfNotNull(id, otherId), "left by this run")
            downloads.clearFinishedDownloads()
            attempt("setDownloadFolder(null)") { downloads.setDownloadFolder(null) }
            elsewhere.deleteRecursively()
        }
    }

    /**
     * Probe 1: the shared Music folder as the download folder, asked of the
     * core, which decides. Then, for the record, a plain write by path there
     * (the core's own write test, and an audio file name), removed again.
     */
    private fun probeSharedMusic() {
        val shared = SharedMusic.folder()
        attempt("setDownloadFolder(${shared.absolutePath}) (probe 1: the shared Music folder)") {
            downloads.setDownloadFolder(shared.absolutePath)
        }
        for (name in listOf(".music-app-write-test", "t10-probe.m4a")) {
            val file = File(shared, name)
            val result =
                try {
                    file.writeBytes(ByteArray(0))
                    if (file.delete()) "written and deleted" else "written, NOT deleted"
                } catch (e: Exception) {
                    "failed: $e"
                }
            Log.i(TAG, "demo: probe 1 plain write ${file.absolutePath} -> $result")
        }
    }

    /** Deletes the download of any of [ids] still downloaded. */
    private fun undownload(ids: List<Long>, why: String) {
        ids.filter { library.trackDetails(it)?.state == "downloaded" }.forEach { id ->
            Log.w(TAG, "demo: deleting the download of track $id ($why)")
            downloads.deleteDownload(id)
        }
    }

    /**
     * T10: the streaming cache, over the short track (saved, not downloaded).
     * A play to the end leaves a cache copy as a side effect of the decode, so
     * the second play is served from it; the core reports no hit as such, so
     * the evidence is `cachedTrackIds` before it and its start time. Then a
     * listen abandoned past half way with keep-abandoned on, which the core
     * fills in the background (the `caching` part of DownloadActivity): over
     * the radio seed, since a 19 s track is already fully cached by its own
     * decode before it can be abandoned. Then the limit and the cache folder.
     * Leaves the cache empty, and the limit, folder and keep-abandoned (off,
     * its default) as they were.
     */
    private fun exerciseAudioCache(id: Long) {
        val before = show("audioCacheStats()") { downloads.audioCacheStats() }
        show("cacheFolder()") { downloads.cacheFolder() }
        show("clearAudioCache()") { downloads.clearAudioCache() }
        show("cachedTrackIds()") { downloads.cachedTrackIds() }
        // A queue that ends by itself: no repeat, no loop, no radio (off since T9's steps).
        step("setRepeat(OFF)") { player.setRepeat(RepeatMode.OFF) }
        if (events.lastStatus?.loopQueue == true) step("setLoopQueue(false)") { player.setLoopQueue(false) }
        try {
            val ended = events.endedCount
            val first = timedPlay(id, "playQueue([$id], 0) (first play, streamed)") ?: return
            if (!waitFor(END_TIMEOUT_MS) { events.endedCount > ended }) {
                Log.w(TAG, "demo: track $id did not end within ${END_TIMEOUT_MS / 1000} s, cache steps skipped")
                return
            }
            Log.i(TAG, "demo: first play PLAYING after $first ms, played to the end")
            show("cachedTrackIds()") { downloads.cachedTrackIds() }
            show("audioCacheStats()") { downloads.audioCacheStats() }
            val second = timedPlay(id, "playQueue([$id], 0) (second play, from the cache)")
            Log.i(TAG, "demo: second play PLAYING after $second ms (first: $first ms)")
            Thread.sleep(SHARED_PLAY_MS)
            step("stop()") { player.stop() }

            show("clearAudioCache()") { downloads.clearAudioCache() }
            val abandon = radioSeedId
            val duration = abandon?.let { library.trackDetails(it)?.durationSecs }
            if (abandon != null && duration != null) {
                step("setKeepAbandoned(true)") { player.setKeepAbandoned(true) }
                timedPlay(abandon, "playQueue([$abandon], 0) (to be abandoned)") ?: return
                val at = duration * ABANDON_AT
                step("seek($at)") { player.seek(at) }
                Thread.sleep(ABANDON_PLAY_MS)
                step("stop()") { player.stop() }
                val started = waitFor(CACHE_START_TIMEOUT_MS) {
                    downloads.downloadActivity().caching.any { it.trackId == abandon }
                }
                Log.i(TAG, "demo: background fill of track $abandon ${if (started) "started" else "did not start"}")
                if (started) {
                    val filled = waitFor(CACHE_FILL_TIMEOUT_MS) { downloads.downloadActivity().caching.isEmpty() }
                    Log.i(TAG, "demo: background fill of track $abandon ${if (filled) "finished" else "not finished within ${CACHE_FILL_TIMEOUT_MS / 1000} s"}")
                }
                show("cachedTrackIds()") { downloads.cachedTrackIds() }
                show("audioCacheStats()") { downloads.audioCacheStats() }
            } else {
                Log.w(TAG, "demo: no radio seed with a duration, abandoned-listen step skipped")
            }

            // Below the core's floor on purpose: it keeps the floor.
            show("setAudioCacheLimit($SMALL_LIMIT_BYTES)") { downloads.setAudioCacheLimit(SMALL_LIMIT_BYTES) }
            show("setAudioCacheLimit(${before.limitBytes})") { downloads.setAudioCacheLimit(before.limitBytes) }

            val moved = File(cacheRoot, DEMO_CACHE_FOLDER).apply { mkdirs() }
            show("setCacheFolder(${moved.absolutePath})") { downloads.setCacheFolder(moved.absolutePath) }
            show("cacheFolder()") { downloads.cacheFolder() }
            show("cachedTrackIds()") { downloads.cachedTrackIds() }
            show("setCacheFolder(null)") { downloads.setCacheFolder(null) }
            show("cachedTrackIds()") { downloads.cachedTrackIds() }
        } finally {
            step("setKeepAbandoned(false)") { player.setKeepAbandoned(false) }
            if (downloads.audioCacheStats().limitBytes != before.limitBytes) downloads.setAudioCacheLimit(before.limitBytes)
            show("clearAudioCache()") { downloads.clearAudioCache() }
        }
    }

    /**
     * T12: play and next after the queue ended, sent as media keys -- the
     * path of the notification and a headset -- not as core calls. Each key
     * waits [PRESS_WAIT_MS] for an outside press (`adb shell cmd
     * media_session dispatch play|next`) before the demo presses it itself.
     */
    private fun exerciseReplay(tracks: List<Track>) {
        val tones = tracks.filter { it.source == "local" && (it.durationSecs ?: 0L) > REPLAY_TAIL_SECS }.take(2)
        if (tones.size < 2) {
            Log.w(TAG, "demo: replay steps skipped, they need two local tracks")
            return
        }
        val ids = tones.map { it.id }
        val last = tones.last()
        step("setRepeat(OFF)") { player.setRepeat(RepeatMode.OFF) }
        if (events.lastStatus?.loopQueue == true) step("setLoopQueue(false)") { player.setLoopQueue(false) }

        step("playQueue($ids, 1)") { player.playQueue(ids, 1u) }
        if (!waitUntilPlaying(last.id) || !playToTheEnd(last)) return
        Log.i(TAG, "demo: replay: queue ended on track ${last.id}")
        press("replay", "play", KeyEvent.KEYCODE_MEDIA_PLAY)
        Log.i(
            TAG,
            "demo: replay: play after the end -> " +
                if (waitUntilPlaying(last.id)) "PLAYING track ${last.id} again" else "not playing: ${events.lastStatus?.state}",
        )

        if (events.lastStatus?.state != PlaybackState.PLAYING || !playToTheEnd(last)) return
        Log.i(TAG, "demo: replay: queue ended on track ${last.id}")
        press("replay", "next", KeyEvent.KEYCODE_MEDIA_NEXT)
        Thread.sleep(NEXT_SETTLE_MS)
        val status = events.lastStatus
        Log.i(TAG, "demo: replay: next after the end -> state=${status?.state} trackId=${status?.trackId}")
        if (status?.state != PlaybackState.STOPPED) step("stop()") { player.stop() }
    }

    /** Seeks [track] to its last seconds and waits for the queue to end. */
    private fun playToTheEnd(track: Track): Boolean {
        val ended = events.endedCount
        val at = (track.durationSecs ?: return false) - REPLAY_TAIL_SECS.toDouble()
        step("seek($at)") { player.seek(at) }
        if (!waitFor(END_TIMEOUT_MS) { events.endedCount > ended }) {
            Log.w(TAG, "demo: track ${track.id} did not end within ${END_TIMEOUT_MS / 1000} s, replay steps skipped")
            return false
        }
        return true
    }

    /**
     * T13: what the media session shows for a local track with an embedded
     * cover ([COVER_SEARCH]) and, after Next as a media key, for one without
     * ([SHARED_SEARCH]). Each is held [NOW_PLAYING_HOLD_MS] for `adb shell
     * dumpsys media_session`; CorePlayer logs the `session item` it built.
     */
    private fun exerciseNowPlaying() {
        val covered = library.queryLibrary(COVER_SEARCH).firstOrNull { it.coverKey != null }
        val plain = library.queryLibrary(SHARED_SEARCH).firstOrNull { it.coverKey == null }
        if (covered == null || plain == null) {
            Log.w(TAG, "demo: now playing steps skipped, they need \"$COVER_SEARCH\" (with a cover) and \"$SHARED_SEARCH\" (without)")
            return
        }
        step("playQueue([${covered.id}, ${plain.id}], 0, \"Now playing\")") {
            player.playQueue(listOf(covered.id, plain.id), 0u, "Now playing")
        }
        if (!waitUntilPlaying(covered.id)) {
            Log.w(TAG, "demo: track ${covered.id} did not start within ${PLAY_TIMEOUT_MS / 1000} s, now playing steps skipped")
            return
        }
        Log.i(TAG, "demo: now playing: holding ${describe(covered)} cover=${covered.coverKey} for ${NOW_PLAYING_HOLD_MS / 1000} s")
        Thread.sleep(NOW_PLAYING_HOLD_MS)
        press("now playing", "next", KeyEvent.KEYCODE_MEDIA_NEXT)
        if (!waitUntilPlaying(plain.id)) {
            Log.w(TAG, "demo: track ${plain.id} did not start after next")
            return
        }
        Log.i(TAG, "demo: now playing: holding ${describe(plain)} cover=${plain.coverKey} for ${NOW_PLAYING_HOLD_MS / 1000} s")
        Thread.sleep(NOW_PLAYING_HOLD_MS)
        step("stop()") { player.stop() }
    }

    /**
     * T13: a remote track gets artwork once it is kept: the core fetches its
     * thumbnail into the cover store and announces CoverReady, and the
     * session should follow while it plays. Puts the library flag back
     * afterwards; the core keeps the cover.
     */
    private fun keepForCover(id: Long) {
        val track = library.trackDetails(id) ?: return
        if (track.coverKey != null) {
            Log.i(TAG, "demo: now playing: track $id already has cover ${track.coverKey}")
            return
        }
        step("setInLibrary($id, true)") { library.setInLibrary(id, true) }
        val landed = waitFor(COVER_TIMEOUT_MS) { library.trackDetails(id)?.coverKey != null }
        Log.i(
            TAG,
            "demo: now playing: cover of track $id " +
                if (landed) "landed: ${library.trackDetails(id)?.coverKey}" else "not stored within ${COVER_TIMEOUT_MS / 1000} s",
        )
        if (!track.inLibrary) step("setInLibrary($id, false)") { library.setInLibrary(id, false) }
    }

    /** Waits for an outside press of [key]; without one, dispatches it as a media key. */
    private fun press(label: String, key: String, keyCode: Int) {
        val before = events.lastStatus
        Log.i(TAG, "demo: $label: waiting ${PRESS_WAIT_MS / 1000} s for `cmd media_session dispatch $key`")
        // Every command the core gets ends with a state event.
        if (waitFor(PRESS_WAIT_MS) { events.lastStatus !== before }) {
            Log.i(TAG, "demo: $label: $key pressed outside the app")
            return
        }
        Log.i(TAG, "demo: $label: dispatching $key as a media key")
        audioManager.dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, keyCode))
        audioManager.dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_UP, keyCode))
    }

    /** Plays [id] alone; the milliseconds until it is PLAYING, or null. */
    private fun timedPlay(id: Long, call: String): Long? {
        Log.i(TAG, "demo: $call")
        val start = System.currentTimeMillis()
        player.playQueue(listOf(id), 0u)
        if (!waitUntilPlaying(id)) {
            Log.w(TAG, "demo: track $id did not start within ${PLAY_TIMEOUT_MS / 1000} s")
            return null
        }
        return System.currentTimeMillis() - start
    }

    /** The files in [dir], by path, with their sizes. */
    private fun showFiles(dir: File) {
        val files = dir.listFiles()?.map { "${it.absolutePath} (${it.length()} bytes)" }
        Log.i(TAG, "demo: files in ${dir.absolutePath}: $files")
    }

    /**
     * A YouTube play (0.6) that also sets up the restore check: the core keeps
     * a resume position only for a long track left at least 2 min in with
     * 5 min to go (`resume_position` in music_core::player), so this seeks a
     * 14:48 film to 200 s and waits for the position to be saved.
     */
    private fun playLongTrack(id: Long): Long? {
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

    private fun waitUntilPlaying(trackId: Long): Boolean =
        waitFor(PLAY_TIMEOUT_MS) {
            val status = events.lastStatus
            status?.trackId == trackId && status.state == PlaybackState.PLAYING
        }

    private fun waitFor(timeoutMs: Long, done: () -> Boolean): Boolean {
        val deadline = System.currentTimeMillis() + timeoutMs
        while (System.currentTimeMillis() < deadline) {
            if (done()) return true
            Thread.sleep(250)
        }
        return false
    }

    private fun step(call: String, action: () -> Unit) {
        Log.i(TAG, "demo: $call")
        action()
        Thread.sleep(STEP_MS)
    }

    /** A call the core may refuse: its answer or its message, logged either way. */
    private fun <T> attempt(call: String, action: () -> T) {
        try {
            show(call, action)
        } catch (e: FfiException) {
            Log.i(TAG, "demo: $call -> refused: ${e.message}")
        }
    }

    /** A call that answers directly: logged with its result, no wait. */
    private fun <T> show(call: String, action: () -> T): T {
        val result = action()
        Log.i(TAG, "demo: $call -> ${if (result is Unit) "ok" else result}")
        return result
    }

    private fun describe(track: Track) =
        "${track.id}:${track.source} \"${track.title}\" by ${track.artist} (${track.album}, ${track.durationSecs} s)"

    private fun describe(result: SearchResult) =
        "${result.provider}:${result.remoteId} \"${result.title}\" by ${result.channel} (${result.durationSecs} s)"

    private fun describe(activity: DownloadSnapshot) =
        "jobs=${activity.jobs.map { "${it.id}:track ${it.trackId} ${it.state}${it.error?.let { e -> " ($e)" } ?: ""}" }} " +
            "groups=${activity.groups.map { "${it.id}:${it.name}" }} caching=${activity.caching.map { it.trackId }}"

    private fun describe(settings: Settings) =
        "volume=${settings.volume} muted=${settings.muted} repeat=${settings.repeat} shuffle=${settings.shuffle} " +
            "keepAbandoned=${settings.keepAbandoned} autoplayRadio=${settings.autoplayRadio} " +
            "audioCacheLimitBytes=${settings.audioCacheLimitBytes} downloadFolder=${settings.downloadFolder} " +
            "cacheFolder=${settings.cacheFolder} equalizerEnabled=${settings.equalizerEnabled} " +
            "resume=${settings.resume?.let { "track ${it.trackId} at ${it.positionSecs} s" }}"

    private fun describe(playlist: Playlist) =
        "${playlist.id}:\"${playlist.name}\" tracks=${playlist.trackCount} source=${playlist.source} " +
            "rules=${playlist.artistRules.map { it.label }}"

    private companion object {
        const val TAG = "MusicApp"
        const val STEP_MS = 800L
        const val PLAY_TIMEOUT_MS = 90_000L
        const val RESUME_SAVE_MS = 7_000L
        const val SHARED_PLAY_MS = 4_000L

        // T15: longer than a resolve on the emulator (5-9 s); the phone's
        // 15-20 s first play needs more for the step to prove anything there.
        const val PREFETCH_WAIT_MS = 25_000L
        const val RECENT_LIMIT = 20u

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

        // "Sintel", Blender Foundation open movie (CC BY 3.0), 14:48; found
        // by searching, as a search screen would.
        const val LONG_VIDEO_ID = "eRsGyueVLvQ"
        const val LONG_VIDEO_SECS = 888.0
        const val YOUTUBE_QUERY = "Sintel Blender open movie"
        const val SOUNDCLOUD_QUERY = "Blender Foundation"

        // Autoplay: the seed is sought to its last seconds so the queue ends
        // by itself; the station then plays as a context named "Radio · ...".
        const val RADIO_QUERY = "Rick Astley Never Gonna Give You Up"
        const val RADIO_TAIL_SECS = 8.0
        const val RADIO_TIMEOUT_MS = 120_000L
        const val RADIO_CONTEXT = "Radio"

        // "Me at the zoo", the first YouTube upload, 19 s: a download of a
        // few hundred kB, found by searching.
        const val SHORT_VIDEO_ID = "jNQXAC9IVRw"
        const val SHORT_QUERY = "Me at the zoo"
        const val OTHER_MAX_SECS = 300.0
        const val DEMO_DOWNLOADS_PLAYLIST = "t10-demo"
        /** Beside the default download folder, for the move there and back. */
        const val MOVE_FOLDER = "t10-move"
        const val DOWNLOAD_TIMEOUT_MS = 180_000L
        const val END_TIMEOUT_MS = 60_000L
        // Past half way, so the core keeps an abandoned listen.
        const val ABANDON_AT = 0.6
        const val ABANDON_PLAY_MS = 2_000L
        const val CACHE_START_TIMEOUT_MS = 15_000L
        const val CACHE_FILL_TIMEOUT_MS = 120_000L
        const val SMALL_LIMIT_BYTES = 10_485_760UL // 10 MiB
        const val DEMO_CACHE_FOLDER = "audio-t10"

        // Replay: tracks are sought this close to their end, and each key
        // waits this long for a press from outside first.
        const val REPLAY_TAIL_SECS = 3L
        const val PRESS_WAIT_MS = 10_000L
        const val NEXT_SETTLE_MS = 3_000L

        const val DEMO_COVER_PLAYLIST = "t11-demo"
        const val DEMO_COVER_FILE = "t11-cover.png"

        // Matches the fixture "T13 Cover Fixture" (artist "Fixture Artist C"),
        // a tagged 30 s tone with an embedded cover made with the host's ffmpeg:
        //   ffmpeg -f lavfi -i sine=frequency=523:duration=30 -i cover.png -map 0:a -map 1:v
        //     -c:a libmp3lame -c:v mjpeg -id3v2_version 3 -disposition:v attached_pic
        //     -metadata title="T13 Cover Fixture" -metadata artist="Fixture Artist C" t13-cover.mp3
        // and pushed to /sdcard/Music.
        const val COVER_SEARCH = "T13 Cover"
        // Shorter than the fixture with PRESS_WAIT_MS, so Next lands before it ends.
        const val NOW_PLAYING_HOLD_MS = 15_000L
        const val COVER_TIMEOUT_MS = 60_000L
    }
}
