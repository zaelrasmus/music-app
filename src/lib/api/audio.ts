import type { CacheStats } from "$lib/bindings/CacheStats";
import type { DecoderStatus } from "$lib/bindings/DecoderStatus";
import type { Status } from "$lib/bindings/Status";
import { call } from "./ipc";

// --- the streaming cache ---------------------------------------------------

export const audioCacheStats = () => call<CacheStats>("audio_cache_stats");
export const setAudioCacheLimit = (limitBytes: number) =>
  call<CacheStats>("set_audio_cache_limit", { limitBytes });
/** Streamed copies only: downloads are not touched. */
export const clearAudioCache = () => call<CacheStats>("clear_audio_cache");
export const cachedTrackIds = () => call<number[]>("cached_track_ids");

// --- what is known about a track's audio -----------------------------------

export const measureTrack = (trackId: number) =>
  call<number | null>("measure_track", { trackId });
export const measuredTrackIds = () => call<number[]>("measured_track_ids");
/** Peaks, 0-255; `null` for a track with no file to measure. */
export const trackWaveform = (trackId: number) =>
  call<number[] | null>("track_waveform", { trackId });

// --- the tools playback depends on -----------------------------------------

export const decoderStatus = () => call<DecoderStatus>("decoder_status");
export const ytDlpStatus = () => call<Status>("yt_dlp_status");
export const updateYtDlp = () => call<Status>("update_yt_dlp");
