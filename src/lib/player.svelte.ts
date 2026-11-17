import * as playback from "$lib/api/player";
import { on } from "$lib/api/ipc";
import { toast } from "svelte-sonner";
import { sleepStore } from "$lib/sleep.svelte";
import { abLoop } from "$lib/ab-loop.svelte";
import { waveform } from "$lib/waveform.svelte";
import { cacheStore } from "$lib/cache.svelte";
import { loudnessStore } from "$lib/loudness.svelte";
import { historyStore } from "$lib/history.svelte";

import type { PlaybackState } from "$lib/bindings/PlaybackState";
import type { PlaySource } from "$lib/bindings/PlaySource";
import type { RepeatMode } from "$lib/bindings/RepeatMode";

// Generated from the core: the shapes the coordinator actually sends.
export type { PlaybackState } from "$lib/bindings/PlaybackState";
export type { RepeatMode } from "$lib/bindings/RepeatMode";
export type { PlayerStatus } from "$lib/bindings/PlayerStatus";
export type { PlayerProgress } from "$lib/bindings/PlayerProgress";

const REPEAT_CYCLE: RepeatMode[] = ["off", "all", "one"];

/**
 * Mirrors the backend player.
 *
 * Nothing here is optimistic: every field is only ever written from a
 * `player-state` event, so the UI always shows what the coordinator actually
 * decided rather than what we asked for. Preferences are persisted in the
 * action methods (not the event handler), so echoing state back never causes
 * a redundant write.
 */
class PlayerStore {
  state = $state<PlaybackState>("stopped");
  trackId = $state<number | null>(null);
  repeat = $state<RepeatMode>("off");
  shuffle = $state(false);
  volume = $state(1);
  muted = $state(false);
  contextLength = $state(0);
  contextPosition = $state(0);
  manualLength = $state(0);
  loopQueue = $state(false);
  volumeCeilingDb = $state(0);
  /** The loudness every track is corrected towards. */
  targetLufs = $state(-14);
  normalize = $state(false);
  /**
   * Whether one track hands over to the next without a gap.
   *
   * On by default. Every explicit action -- Next, a seek, reordering the queue
   * -- still goes through the ordinary path, so what this changes is only what
   * happens when a track is simply allowed to end.
   */
  gapless = $state(true);
  /**
   * Whether a track ends when its music does rather than when its file does.
   *
   * A different problem from gapless, and so a different setting. Gapless is
   * about this player putting a gap between two tracks; this is about the gap
   * already inside the recording -- a great many uploads run on for seconds
   * after the last note.
   */
  trimSilence = $state(true);
  trackGainDb = $state<number | null>(null);
  stalled = $state(false);

  /**
   * The playlist that started the current context, when one did.
   *
   * The backend only knows the context by name, and names are not unique, so
   * the id is remembered here at the moment a playlist is put on. Every other
   * `playQueue` clears it. It still only describes the queue while the
   * queue's `contextName` equals `name`: autoplay radio taking over renames
   * the context, and that is what makes the record stale. Not restored after
   * a restart -- the session comes back without it.
   */
  playlistContext = $state<{ id: number; name: string } | null>(null);

  /** Authoritative position from the backend, in seconds. */
  positionSecs = $state(0);

  /**
   * True while the user is dragging the progress handle.
   *
   * Backend ticks are ignored for the duration. Without this the 5/sec tick
   * overwrites the drag and the handle jumps backwards under the cursor.
   */
  scrubbing = $state(false);
  /** Where the handle sits mid-drag, before the seek is committed. */
  scrubSecs = $state(0);

  /**
   * What the progress bar should display right now.
   *
   * Rounded to whole seconds on purpose. The slider snaps any value that is
   * not exactly on its step and writes the snapped value *back* through its
   * change callback — indistinguishable from the user grabbing the handle.
   * With fractional positions that latched `scrubbing` on permanently and
   * froze the bar. Keeping the value on-step means no write-back happens.
   */
  get displaySecs() {
    return this.scrubbing ? this.scrubSecs : Math.round(this.positionSecs);
  }

  async listenForPlayer() {
    const unlistenState = await on("player-state", (s) => {
      const previousTrack = this.trackId;
      this.state = s.state;
      this.trackId = s.trackId;
      this.repeat = s.repeat;
      this.shuffle = s.shuffle;
      this.volume = s.volume;
      this.muted = s.muted;
      this.contextLength = s.contextLength;
      this.contextPosition = s.contextPosition;
      this.manualLength = s.manualLength;
      this.loopQueue = s.loopQueue;
      this.volumeCeilingDb = s.volumeCeilingDb;
      this.targetLufs = s.targetLufs;
      this.normalize = s.normalize;
      this.gapless = s.gapless;
      this.trimSilence = s.trimSilence;
      this.trackGainDb = s.trackGainDb;
      this.stalled = s.stalled;
      // Both are owned by the coordinator and only mirrored here, so what is
      // drawn is always what will actually happen.
      sleepStore.sync(s.sleepInSecs, s.sleepAfterTrack, s.sleepAfterQueue, s.sleepFading);
      abLoop.sync(s.loopPoints);

      // Leaving a track is when one most often becomes cached, so this is the
      // moment the badges elsewhere go stale.
      if (s.trackId !== previousTrack) {
        // A position belongs to the track it was measured in. Carrying the
        // old one over means the bar keeps counting where the last track got
        // to -- for a stream, the several seconds until the new track's first
        // tick arrives, which reads as "the song did not restart".
        //
        // Zero rather than the resume point: the backend sends that as a
        // progress tick immediately after this, and it is the only thing that
        // knows there is one.
        this.positionSecs = 0;
        // The handle cannot still be being dragged in a track that is no
        // longer playing, and leaving the flag set would freeze the bar.
        this.scrubbing = false;
        void cacheStore.refreshCached();
        void waveform.load(s.trackId);
        // The background pass may have measured things since the last track.
        void loudnessStore.refresh();
        // The track just left may have become a history entry; the backend
        // decides whether it counted, so ask rather than guess.
        void historyStore.load();
      }

      // Only when nothing is shown at all. A stopped state with a track
      // still in the bar is where the user left off -- including the one
      // restored at startup, which would otherwise be wiped the moment it
      // arrived.
      if (s.state === "stopped" && s.trackId === null) this.positionSecs = 0;
    });

    const unlistenProgress = await on("player-progress", (progress) => {
      // A tick that arrived just after a track change belongs to the old
      // track; and while scrubbing the user owns the handle, not the clock.
      if (this.scrubbing) return;
      if (progress.trackId !== this.trackId) return;
      this.positionSecs = progress.positionSecs;
    });

    // Resolution failures happen after the command returns, so they arrive
    // here rather than as a rejected command.
    const unlistenError = await on("player-error", (message) => {
      toast.error(message);
    });

    // The core restored its settings before the window opened, so nothing
    // here pushes them; it only asks for the state it would otherwise have
    // missed while these listeners were being set up.
    try {
      await playback.requestPlayerState();
    } catch (e) {
      console.debug("could not ask for the player state", e);
    }

    return () => {
      unlistenState();
      unlistenProgress();
      unlistenError();
    };
  }

  isCurrent(trackId: number) {
    return this.trackId === trackId;
  }

  /** Sends a command; a refusal is the user's to see, not an exception's. */
  private async run(command: Promise<void>) {
    try {
      await command;
    } catch (e) {
      toast.error(String(e));
    }
  }

  /**
   * Replaces the *context* queue and starts playing at `startIndex`.
   *
   * Deliberately leaves the manual queue alone — tracks the user queued are a
   * separate intention from "play this playlist", and losing them because
   * they clicked something else is the behaviour people notice.
   *
   * `contextName` is the "Next from …" heading. `source` is what the history
   * logs the plays as played from; left out, the core logs them as unknown.
   * A playlist source is also what sets `playlistContext`.
   */
  async playQueue(trackIds: number[], startIndex: number, contextName?: string, source?: PlaySource) {
    // Before the command, so the queue event it causes already finds it.
    this.playlistContext =
      source?.kind === "playlist" && contextName !== undefined ? { id: source.id, name: contextName } : null;
    await this.run(playback.playQueue(trackIds, startIndex, contextName ?? null, source ?? null));
  }

  /** Queues `trackId` to play right after the current track. */
  async playNext(trackId: number) {
    await this.run(playback.playNext(trackId));
  }

  /** Queues `trackId` behind everything already queued. */
  async addToQueue(trackId: number) {
    await this.run(playback.addToQueue(trackId));
  }

  async togglePlayPause() {
    await this.run(playback.togglePlayPause());
  }

  async next() {
    await this.run(playback.nextTrack());
  }

  async previous() {
    await this.run(playback.previousTrack());
  }

  async stop() {
    await this.run(playback.stop());
  }

  /**
   * Live while the volume slider is being dragged.
   *
   * Moves the audio and nothing else. `setVolume` persists, and persisting
   * means `store.save()`, which is a synchronous flush to settings.json --
   * fine once on release, wrong on every pointermove. `ScrubBar` says as much
   * in its own docs: `onScrub` is for cheap operations, `onCommit` is "the one
   * that costs something".
   */
  async previewVolume(volume: number) {
    await this.run(playback.setVolume(volume));
  }

  /**
   * Turns per-track loudness correction on or off.
   *
   * Applies to the track already playing, which is deliberate: judging this by
   * ear needs the same passage both ways, not a restart.
   */
  async setNormalize(on: boolean) {
    await this.run(playback.setNormalize(on));
  }

  /**
   * Turns gapless handover on or off.
   *
   * Applies from the next handover. A track already queued behind the one
   * playing stays queued -- pulling it back out would mean tearing down the
   * running player, which is a gap, to switch off gaps.
   */
  async setGapless(on: boolean) {
    await this.run(playback.setGapless(on));
  }

  /**
   * Turns trailing-silence trimming on or off.
   *
   * Applies to the track already playing: the check runs on every progress
   * tick, so switching it on part-way through still catches that track's tail.
   */
  async setTrimSilence(on: boolean) {
    await this.run(playback.setTrimSilence(on));
  }

  async setVolume(volume: number) {
    await this.run(playback.setVolume(volume));
  }

  async toggleMute() {
    const muted = !this.muted;
    await this.run(playback.setMuted(muted));
  }

  async cycleRepeat() {
    const next =
      REPEAT_CYCLE[(REPEAT_CYCLE.indexOf(this.repeat) + 1) % REPEAT_CYCLE.length];
    await this.run(playback.setRepeat(next));
  }

  async toggleShuffle() {
    const shuffle = !this.shuffle;
    await this.run(playback.setShuffle(shuffle));
  }

  /**
   * Plays the queued tracks round and round instead of consuming them.
   *
   * Deliberately not persisted. Repeat and shuffle are standing preferences;
   * this is about the handful of tracks in the queue right now, and having it
   * survive a restart that empties the queue would be a setting about nothing.
   */
  async toggleLoopQueue() {
    await this.run(playback.setLoopQueue(!this.loopQueue));
  }

  /**
   * Sets the loudest the app may get, in dB below unity.
   *
   * Applied to what is already playing, not the next track — a control
   * whose effect you cannot hear is one you cannot judge.
   */
  /**
   * The loudness every track is corrected towards.
   *
   * Heard immediately, because the gain is derived from it: moving this and
   * hearing nothing until the next track is how a setting gets called broken.
   */
  async setTargetLufs(lufs: number) {
    await this.run(playback.setTargetLufs(lufs));
  }

  async setVolumeCeiling(db: number) {
    await this.run(playback.setVolumeCeiling(db));
  }

  /** Called continuously while dragging — updates the handle, does not seek. */
  scrubTo(positionSecs: number) {
    // The slider also calls this when it normalises a value we pushed in,
    // which is not the user touching anything. Treating that as a drag would
    // latch `scrubbing` and stop the bar updating forever.
    if (positionSecs === this.displaySecs) return;

    this.scrubbing = true;
    this.scrubSecs = positionSecs;
  }

  /**
   * Called on release. Seeking on every drag event would fire a blocking
   * `try_seek` per pixel of travel.
   */
  async commitScrub(positionSecs: number) {
    this.scrubSecs = positionSecs;
    // Show the target straight away, then let ticks resume from the backend.
    this.positionSecs = positionSecs;
    this.scrubbing = false;
    await this.run(playback.seek(positionSecs));
  }
}

export const player = new PlayerStore();
