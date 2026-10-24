package com.kiza2.musicapp

import uniffi.music_ffi.Artist
import uniffi.music_ffi.Core
import uniffi.music_ffi.Provider
import uniffi.music_ffi.ProviderInfo
import uniffi.music_ffi.RadioStatus
import uniffi.music_ffi.SearchResult
import uniffi.music_ffi.Station

/**
 * The discover group of [Core] (T9): one method per desktop providers,
 * youtube and radio command (and the two radio commands the desktop keeps
 * with its settings), each forwarding to the core method of the same name.
 * No logic of its own; failures arrive as [uniffi.music_ffi.FfiException]
 * carrying the core's message.
 *
 * Threading: every call except [listProviders], [setAutoplayRadio] and
 * [radioStatus] blocks the calling thread on the core's runtime, and the
 * searches, [trackArtists] and [stationFor] run yt-dlp over the network, so
 * never call them from the main thread.
 *
 * Playing a result is [saveRemoteTrack] then the player's `playQueue` with
 * the id it returns, as on desktop. Autoplay runs inside the core: once
 * enabled it queues a station when a queue ends by itself, and reports what
 * it is doing as `AppEvent.RadioStatus`.
 */
class DiscoverRepository(private val core: Core) {
    // --- providers ---

    fun listProviders(): List<ProviderInfo> = core.listProviders()

    // --- search and save ---

    fun searchProvider(provider: Provider, query: String, limit: UInt? = null): List<SearchResult> =
        core.searchProvider(provider, query, limit)

    fun searchYtMusic(query: String, limit: UInt? = null): List<SearchResult> = core.searchYtMusic(query, limit)

    fun saveRemoteTrack(result: SearchResult): Long = core.saveRemoteTrack(result)

    fun saveRemoteTracks(results: List<SearchResult>): List<Long> = core.saveRemoteTracks(results)

    fun trackArtists(url: String): List<Artist> = core.trackArtists(url)

    // --- radio ---

    fun stationFor(trackId: Long, exclude: List<Long>): Station = core.stationFor(trackId, exclude)

    fun setAutoplayRadio(enabled: Boolean) = core.setAutoplayRadio(enabled)

    fun radioStatus(): RadioStatus = core.radioStatus()
}
