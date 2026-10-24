package com.kiza2.musicapp

import uniffi.music_ffi.ArtistGroup
import uniffi.music_ffi.ArtistLink
import uniffi.music_ffi.Core
import uniffi.music_ffi.Direction
import uniffi.music_ffi.FileTags
import uniffi.music_ffi.LibraryFolder
import uniffi.music_ffi.Provider
import uniffi.music_ffi.ScanSummary
import uniffi.music_ffi.Sort
import uniffi.music_ffi.Tag
import uniffi.music_ffi.TagMode
import uniffi.music_ffi.Track
import uniffi.music_ffi.TrackTag

/**
 * The library group of [Core] (T7): one method per desktop library, tracks,
 * tags and search command, each forwarding to the core method of the same
 * name. No logic of its own; failures arrive as [uniffi.music_ffi.FfiException]
 * carrying the core's message.
 *
 * Threading: every call blocks the calling thread on the core's runtime, and
 * [rescanLibrary] reads every file in every folder, so never call them from
 * the main thread. Scan progress arrives on the core listener as `AppEvent`s.
 *
 * Folders are registered by path (D6): see [SharedMusic] for the shared music
 * folder and the permission it needs.
 */
class LibraryRepository(private val core: Core) {
    // --- library folders ---

    fun addLibraryFolder(path: String): LibraryFolder = core.addLibraryFolder(path)

    fun listLibraryFolders(): List<LibraryFolder> = core.listLibraryFolders()

    fun removeLibraryFolder(id: Long) = core.removeLibraryFolder(id)

    // --- tracks ---

    fun artistLink(trackId: Long): ArtistLink = core.artistLink(trackId)

    fun listTracks(): List<Track> = core.listTracks()

    fun trackDetails(trackId: Long): Track? = core.trackDetails(trackId)

    fun recentlyPlayed(limit: UInt? = null): List<Track> = core.recentlyPlayed(limit)

    fun setInLibrary(trackId: Long, inLibrary: Boolean) = core.setInLibrary(trackId, inLibrary)

    fun rescanLibrary(): ScanSummary? = core.rescanLibrary()

    fun trackFileTags(trackId: Long): FileTags? = core.trackFileTags(trackId)

    fun updateTrackMetadata(trackId: Long, title: String, artist: String?, album: String?) =
        core.updateTrackMetadata(trackId, title, artist, album)

    fun setManyInLibrary(trackIds: List<Long>, inLibrary: Boolean): ULong =
        core.setManyInLibrary(trackIds, inLibrary)

    fun filedRemoteIds(provider: Provider, remoteIds: List<String>): List<String> =
        core.filedRemoteIds(provider, remoteIds)

    fun setManyArtists(trackIds: List<Long>, artist: String?): ULong = core.setManyArtists(trackIds, artist)

    // --- tags ---

    fun assignTag(trackId: Long, name: String): Tag = core.assignTag(trackId, name)

    fun removeTagFromTrack(trackId: Long, tagId: Long) = core.removeTagFromTrack(trackId, tagId)

    fun listTags(): List<Tag> = core.listTags()

    fun listTrackTags(): List<TrackTag> = core.listTrackTags()

    fun renameTag(tagId: Long, name: String): Tag = core.renameTag(tagId, name)

    fun setTagColor(tagId: Long, color: String?): Tag = core.setTagColor(tagId, color)

    fun listTagColors(): List<String> = core.listTagColors()

    fun deleteTag(tagId: Long) = core.deleteTag(tagId)

    // --- search ---

    fun queryLibrary(
        search: String? = null,
        tagIds: List<Long> = emptyList(),
        mode: TagMode? = null,
        sort: Sort? = null,
        direction: Direction? = null,
    ): List<Track> = core.queryLibrary(search, tagIds, mode, sort, direction)

    fun groupTracksByArtist(): List<ArtistGroup> = core.groupTracksByArtist()
}
