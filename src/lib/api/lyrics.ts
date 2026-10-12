import type { Candidate } from "$lib/bindings/Candidate";
import type { Lookup } from "$lib/bindings/Lookup";
import type { TrackLyrics } from "$lib/bindings/TrackLyrics";
import { call } from "./ipc";

/** What is already stored or on disk for the track; never asks a provider. */
export const trackLyrics = (trackId: number) =>
  call<TrackLyrics | null>("track_lyrics", { trackId });
/** Asks providers; `candidates` is filled only when nothing was chosen with confidence. */
export const fetchTrackLyrics = (trackId: number) => call<Lookup>("fetch_track_lyrics", { trackId });
/** Unranked: every row the providers return. */
export const searchLyrics = (trackId: number, query: string | null) =>
  call<Candidate[]>("search_lyrics", { trackId, query });
export const pickLyrics = (trackId: number, lyricsId: number, provider: string) =>
  call<TrackLyrics | null>("pick_lyrics", { trackId, lyricsId, provider });
/** Returns the offset actually stored, after the backend clamps it. */
export const setLyricsOffset = (trackId: number, offsetMs: number) =>
  call<number>("set_lyrics_offset", { trackId, offsetMs });
