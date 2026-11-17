import * as playback from "$lib/api/player";
import { coreSettings } from "$lib/settings.svelte";
import { toast } from "svelte-sonner";
import { SvelteSet } from "svelte/reactivity";

import type { EqPreset } from "$lib/bindings/EqPreset";
export type { EqPreset } from "$lib/bindings/EqPreset";

/** How far a band may be pushed, matching `equalizer.rs`. */
export const MAX_GAIN_DB = 12;

/** The grid a band moves on: a key press, and where a drag lands. */
export const GAIN_STEP_DB = 0.5;

export type Preset = {
  name: string;
  /** One gain per band, low to high. */
  gains: number[];
};

/** The core's limit for a saved preset's name (`eq_presets::NAME_MAX`), in characters. */
export const PRESET_NAME_MAX = 24;

/**
 * Curves worth having without building one by hand.
 *
 * Named for what they do to the music rather than for a genre where possible:
 * "Bass boost" is a promise anyone can check, where "Rock" is a guess about
 * what someone wants. The two genre names that survive are the ones people
 * actually look for in a list like this.
 *
 * Kept gentle. A preset that adds 12 dB looks impressive in a screenshot and
 * spends the whole track being undone by the limiter.
 *
 * The core refuses these names for a saved preset (`eq_presets::BUILT_IN_NAMES`
 * repeats them): keep the two lists in step.
 */
export const PRESETS: Preset[] = [
  { name: "Flat", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  { name: "Bass boost", gains: [6, 5, 4, 2, 0, 0, 0, 0, 0, 0] },
  { name: "Vocal", gains: [-2, -2, -1, 1, 3, 3, 2, 1, 0, -1] },
  { name: "Treble", gains: [0, 0, 0, 0, 0, 1, 2, 4, 5, 5] },
  { name: "Loudness", gains: [5, 4, 2, 0, -1, -1, 0, 2, 4, 5] },
  { name: "Electronic", gains: [4, 3, 1, 0, -1, 0, 1, 2, 3, 4] },
  { name: "Rock", gains: [3, 2, 0, -1, -1, 1, 2, 3, 3, 2] },
];

/** A short label for a centre frequency: 63, 1k, 16k. */
export function bandLabel(hz: number): string {
  if (hz >= 1000) {
    const k = hz / 1000;
    return `${Number.isInteger(k) ? k : k.toFixed(1)}k`;
  }
  return `${Math.round(hz)}`;
}

/**
 * The ten-band equaliser.
 *
 * Band centres come from the backend rather than being repeated here: they are
 * the frequencies the filters actually sit at, and a label that drifts away
 * from its filter is worse than no label.
 *
 * Every change goes straight to the audio thread's shared atomics, so dragging
 * a slider is heard immediately — there is no decode restart and nothing to
 * debounce. The core saves the curve, and merges a burst of changes into one
 * write, so dragging is not a write per pixel.
 *
 * Curves the user saved by name (`saved`) live in the core and follow the
 * built-ins. A saved preset is a starting point, not a link: applying one sets
 * the gains as a built-in does, and moving a band or deleting the preset
 * leaves the curve where it is, then "Custom".
 */
class EqualizerStore {
  centres = $state<number[]>([]);
  gains = $state<number[]>(new Array(10).fill(0));
  enabled = $state(false);
  saved = $state<EqPreset[]>([]);
  /**
   * Saved presets deleted but still undoable: drawn nowhere, kept in the core
   * until their undo notice closes (`deleteLater`, as tags do).
   */
  #pending = new SvelteSet<number>();
  /** Each pending delete's commit and the undo notice that will run it. */
  #commits = new Map<number, { commit: () => Promise<void>; notice: string | number }>();

  /** The saved presets as the panel shows them: without the ones waiting to be deleted. */
  readonly shownSaved = $derived(
    this.#pending.size === 0 ? this.saved : this.saved.filter((p) => !this.#pending.has(p.id)),
  );

  /**
   * Which preset the current curve matches, if any: a built-in first, then a
   * saved one. Names are unique across both (the core refuses a built-in's).
   */
  readonly activePreset = $derived(
    [...PRESETS, ...this.shownSaved].find((preset) =>
      preset.gains.every((gain, i) => gain === this.gains[i]),
    )?.name ?? null,
  );

  /** True when the curve would do nothing even if switched on. */
  readonly isFlat = $derived(this.gains.every((gain) => gain === 0));


  async restore() {
    try {
      this.centres = await playback.equalizerBands();
    } catch {
      // Labels are cosmetic; a failure here must not stop the panel working.
      this.centres = [];
    }

    // Read, not pushed: the core restored the curve before the window
    // opened, and only one with a gain for every band.
    const saved = await coreSettings();
    if (saved?.equalizerGains && saved.equalizerGains.length === this.gains.length) {
      this.gains = saved.equalizerGains.map((gain) =>
        Math.max(-MAX_GAIN_DB, Math.min(MAX_GAIN_DB, gain)),
      );
    }
    this.enabled = saved?.equalizerEnabled ?? false;
    await this.loadSaved();
  }

  async loadSaved() {
    try {
      this.saved = await playback.listEqPresets();
    } catch {
      // The built-ins still work; the saved ones come back on the next load.
    }
  }

  private async push() {
    try {
      await playback.setEqualizerBands(this.gains);
    } catch {
      // The engine keeps whatever it had; the panel already shows the intent.
    }
  }

  async setBand(index: number, db: number) {
    // Snapped, so a dragged curve can land back on a preset and match it.
    const clamped =
      Math.round(Math.max(-MAX_GAIN_DB, Math.min(MAX_GAIN_DB, db)) / GAIN_STEP_DB) * GAIN_STEP_DB || 0;
    // A drag reports every pixel; only a new step is worth sending.
    if (clamped === this.gains[index]) return;
    // A new array rather than a mutation, so `$derived` sees the change.
    this.gains = this.gains.map((gain, i) => (i === index ? clamped : gain));
    await this.push();
  }

  /**
   * The same for a built-in and a saved preset: the panel shows the curve at
   * once, and the engine gets every band. A saved one is applied by the core
   * from what it stored; if that fails (deleted meanwhile), the curve shown is
   * pushed as any other.
   */
  async applyPreset(preset: Preset | EqPreset) {
    this.gains = [...preset.gains];
    if (!("id" in preset)) return this.push();
    try {
      await playback.applyEqPreset(preset.id);
    } catch {
      await this.push();
    }
  }

  /**
   * A preset waiting on its undo still holds its name in the core, though no
   * chip shows it. Taking that name again is a choice too: the delete runs now
   * and its notice closes. Matched as the core matches names (`name_key`).
   */
  private async freeName(name: string) {
    const key = name.trim().toLowerCase();
    const waiting = this.saved.find(
      (p) => this.#pending.has(p.id) && p.name.trim().toLowerCase() === key,
    );
    const pending = waiting && this.#commits.get(waiting.id);
    if (!pending) return;
    await pending.commit();
    toast.dismiss(pending.notice);
  }

  /** Saves the current curve under `name`. Answers the core's refusal, or null once saved. */
  async savePreset(name: string): Promise<string | null> {
    try {
      await this.freeName(name);
      const preset = await playback.saveEqPreset(name, this.gains);
      this.saved = [...this.saved, preset];
      return null;
    } catch (e) {
      return String(e);
    }
  }

  /** Renames a saved preset; its curve is untouched. Answers the core's refusal, or null. */
  async renamePreset(id: number, name: string): Promise<string | null> {
    try {
      await this.freeName(name);
      const preset = await playback.renameEqPreset(id, name);
      this.saved = this.saved.map((p) => (p.id === id ? preset : p));
      return null;
    } catch (e) {
      return String(e);
    }
  }

  /**
   * Deletes a saved preset with a way back, as tags are (`tagStore.deleteLater`):
   * its chip goes at once and an undo notice says so; the delete runs only
   * when that notice closes. Undo puts it back untouched, in its place. The
   * curve is never touched: deleting the preset that is on leaves "Custom".
   * A window closed meanwhile keeps the preset.
   */
  deleteLater(preset: EqPreset) {
    this.#pending.add(preset.id);
    const commit = async () => {
      // Once: the notice closing after an early commit finds nothing to do.
      if (this.#commits.get(preset.id)?.commit !== commit) return;
      this.#commits.delete(preset.id);
      try {
        await playback.deleteEqPreset(preset.id);
        this.saved = this.saved.filter((p) => p.id !== preset.id);
      } catch (e) {
        // Shown again: it still exists, and hiding it until a restart would say otherwise.
        toast.error(String(e));
      } finally {
        this.#pending.delete(preset.id);
      }
    };
    const notice = toast(`Deleted “${preset.name}”`, {
      description: "The curve stays as it is.",
      action: {
        label: "Undo",
        onClick: () => {
          this.#commits.delete(preset.id);
          this.#pending.delete(preset.id);
        },
      },
      onAutoClose: () => void commit(),
      onDismiss: () => void commit(),
    });
    this.#commits.set(preset.id, { commit, notice });
  }

  async reset() {
    await this.applyPreset(PRESETS[0]);
  }

  async setEnabled(on: boolean) {
    this.enabled = on;
    try {
      await playback.setEqualizerEnabled(on);
    } catch {
      // Leave the toggle showing what was asked for; the next change retries.
    }
  }
}

export const equalizer = new EqualizerStore();
