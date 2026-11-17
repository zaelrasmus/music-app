import type { EqPreset } from "$lib/bindings/EqPreset";
import type { OutputStatus } from "$lib/bindings/OutputStatus";
import type { PlaySource } from "$lib/bindings/PlaySource";
import type { RadioStatus } from "$lib/bindings/RadioStatus";
import type { RepeatMode } from "$lib/bindings/RepeatMode";
import type { Settings } from "$lib/bindings/Settings";
import type { Sleep } from "$lib/bindings/Sleep";
import { call } from "./ipc";

// --- the queue -------------------------------------------------------------

/**
 * Plays `trackIds` from `startIndex` as a new context. The manual queue stays.
 * `source` is what the history logs its plays as; without it, unknown.
 */
export const playQueue = (
  trackIds: number[],
  startIndex: number,
  contextName: string | null,
  source: PlaySource | null = null,
) => call("play_queue", { trackIds, startIndex, contextName, source });
export const playNext = (trackId: number) => call("play_next", { trackId });
export const addToQueue = (trackId: number) => call("add_to_queue", { trackId });
export const removeFromQueue = (entryId: number) => call("remove_from_queue", { entryId });
export const playQueuedEntry = (entryId: number) => call("play_queued_entry", { entryId });
export const playUpcoming = (offset: number) => call("play_upcoming", { offset });
export const reorderQueue = (entryId: number, toIndex: number) =>
  call("reorder_queue", { entryId, toIndex });
export const clearQueue = () => call("clear_queue");
/** Answered with a `player-queue` event, not a return value. */
export const requestQueueState = () => call("request_queue_state");

// --- transport -------------------------------------------------------------

/** Answered with `player-state` and, when a track is current, `player-progress`. */
export const requestPlayerState = () => call("request_player_state");
export const togglePlayPause = () => call("toggle_play_pause");
export const nextTrack = () => call("next_track");
export const previousTrack = () => call("previous_track");
export const stop = () => call("stop");
export const seek = (positionSecs: number) => call("seek", { positionSecs });
export const setSleepTimer = (sleep: Sleep | null) => call("set_sleep_timer", { sleep });
/** "+5 min": more time on a running clock; nothing for the end of a track or the queue. */
export const extendSleepTimer = (secs: number) => call("extend_sleep_timer", { secs });
/** Seconds into the track, start before end; `null` clears the loop. */
export const setLoopPoints = (points: [number, number] | null) =>
  call("set_loop_points", { points });

// --- how it sounds ---------------------------------------------------------

export const setVolume = (volume: number) => call("set_volume", { volume });
export const setMuted = (muted: boolean) => call("set_muted", { muted });
export const setRepeat = (mode: RepeatMode) => call("set_repeat", { mode });
export const setShuffle = (shuffle: boolean) => call("set_shuffle", { shuffle });
export const setLoopQueue = (on: boolean) => call("set_loop_queue", { on });
export const setVolumeCeiling = (db: number) => call("set_volume_ceiling", { db });
export const setNormalize = (on: boolean) => call("set_normalize", { on });
export const setTargetLufs = (lufs: number) => call("set_target_lufs", { lufs });
export const setGapless = (on: boolean) => call("set_gapless", { on });
export const setTrimSilence = (on: boolean) => call("set_trim_silence", { on });
export const setKeepAbandoned = (enabled: boolean) => call("set_keep_abandoned", { enabled });

export const equalizerBands = () => call<number[]>("equalizer_bands");
export const setEqualizerBands = (bands: number[]) => call("set_equalizer_bands", { bands });
export const setEqualizerEnabled = (on: boolean) => call("set_equalizer_enabled", { on });

/** Curves the user saved by name, oldest first; the built-ins are not among them. */
export const listEqPresets = () => call<EqPreset[]>("list_eq_presets");
/** Refused for an empty, too long, taken or built-in name, or a wrong band count. */
export const saveEqPreset = (name: string, gains: number[]) =>
  call<EqPreset>("save_eq_preset", { name, gains });
export const renameEqPreset = (id: number, name: string) =>
  call<EqPreset>("rename_eq_preset", { id, name });
/** The current curve stays as it is, even when it is this preset's. */
export const deleteEqPreset = (id: number) => call("delete_eq_preset", { id });
/** Sets the current curve to the preset's; answers with the preset. */
export const applyEqPreset = (id: number) => call<EqPreset>("apply_eq_preset", { id });

export const outputStatus = () => call<OutputStatus>("output_status");
/** `null` follows the system's default device. */
export const setOutputDevice = (id: string | null) => call("set_output_device", { id });

// --- the core's own settings and autoplay ----------------------------------

/** Already applied by the time the window opens: for drawing, not pushing back. */
export const settings = () => call<Settings>("settings");
export const setAutoplayRadio = (enabled: boolean) => call("set_autoplay_radio", { enabled });
export const radioStatus = () => call<RadioStatus>("radio_status");
