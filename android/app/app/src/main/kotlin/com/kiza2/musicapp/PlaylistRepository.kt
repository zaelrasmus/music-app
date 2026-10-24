package com.kiza2.musicapp

import uniffi.music_ffi.AddOutcome
import uniffi.music_ffi.Collection
import uniffi.music_ffi.Core
import uniffi.music_ffi.Direction
import uniffi.music_ffi.Expansion
import uniffi.music_ffi.LibraryArtist
import uniffi.music_ffi.Playlist
import uniffi.music_ffi.PlaylistDetail
import uniffi.music_ffi.PlaylistSort
import uniffi.music_ffi.Provider
import uniffi.music_ffi.SearchKind
import uniffi.music_ffi.Sort
import uniffi.music_ffi.TagMode

/**
 * The playlists group of [Core] (T8): one method per desktop playlists and
 * collections command, each forwarding to the core method of the same name.
 * No logic of its own; failures arrive as [uniffi.music_ffi.FfiException]
 * carrying the core's message.
 *
 * Threading: every call blocks the calling thread on the core's runtime, and
 * [searchCollections] / [expandCollection] run yt-dlp over the network, so
 * never call them from the main thread.
 *
 * Playing a playlist is the player's `playQueue` with the playlist's track ids
 * and its name as the context, then [markPlaylistPlayed], as on desktop.
 */
class PlaylistRepository(private val core: Core) {
    // --- playlists ---

    fun createPlaylist(name: String): Playlist = core.createPlaylist(name)

    fun importPlaylist(name: String, source: Provider, sourceUrl: String, trackIds: List<Long>): Playlist =
        core.importPlaylist(name, source, sourceUrl, trackIds)

    fun renamePlaylist(playlistId: Long, name: String) = core.renamePlaylist(playlistId, name)

    fun deletePlaylist(playlistId: Long) = core.deletePlaylist(playlistId)

    fun listPlaylists(sort: PlaylistSort? = null, direction: Direction? = null): List<Playlist> =
        core.listPlaylists(sort, direction)

    fun getPlaylist(
        playlistId: Long,
        search: String? = null,
        tagIds: List<Long>? = null,
        mode: TagMode? = null,
        sort: Sort? = null,
        direction: Direction? = null,
    ): PlaylistDetail = core.getPlaylist(playlistId, search, tagIds, mode, sort, direction)

    fun addTracksToPlaylist(playlistId: Long, trackIds: List<Long>): AddOutcome =
        core.addTracksToPlaylist(playlistId, trackIds)

    fun removeTrackFromPlaylist(playlistId: Long, trackId: Long) = core.removeTrackFromPlaylist(playlistId, trackId)

    fun reorderPlaylistTrack(playlistId: Long, trackId: Long, newPosition: Long) =
        core.reorderPlaylistTrack(playlistId, trackId, newPosition)

    fun listLibraryArtists(): List<LibraryArtist> = core.listLibraryArtists()

    fun addPlaylistArtistRule(playlistId: Long, label: String): Playlist = core.addPlaylistArtistRule(playlistId, label)

    fun removePlaylistArtistRule(playlistId: Long, artistKey: String): Playlist =
        core.removePlaylistArtistRule(playlistId, artistKey)

    fun addPlaylistToLibrary(playlistId: Long): ULong = core.addPlaylistToLibrary(playlistId)

    fun markPlaylistPlayed(playlistId: Long) = core.markPlaylistPlayed(playlistId)

    // --- collections ---

    fun searchCollections(provider: Provider, kind: SearchKind, query: String): List<Collection> =
        core.searchCollections(provider, kind, query)

    fun expandCollection(provider: Provider, kind: SearchKind, url: String): Expansion =
        core.expandCollection(provider, kind, url)

    fun maxExpandedTracks(): UInt = core.maxExpandedTracks()
}
