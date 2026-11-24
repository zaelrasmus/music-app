import { reducedMotion } from "$lib/fullscreen/motion.svelte";
import { readSetting, writeSetting } from "$lib/settings.svelte";

/**
 * How the player bar is arranged, how big it is, and how much of the music's
 * rhythm shows behind it. Three separate questions, each a row in Settings →
 * Appearance → Player bar. What the seek draws (a line or the waveform) is
 * the fourth row, but it lives in `extras` under its old key, because the
 * waveform store reads it there to decide whether to measure anything at all.
 *
 * Layout:
 * - `classic` (default): track info left, transport over the seek bar in a
 *   fixed centre column, the panels and volume right.
 * - `inline`: one row. Transport first, so it never moves with the title;
 *   track info; a seek bar flexing over the free width between its times;
 *   then the panels and volume.
 * - `edge`: the seek is a thin full-width line on the bar's top edge, in place
 *   of the hairline. One row below: transport left, track info centred,
 *   panels and volume right. The line has no height to give a waveform, so
 *   Edge always draws the line.
 * - `split`: track info in a fixed-width column on the left, so the title's
 *   length never moves the transport; in the middle one centred cluster,
 *   transport then the seek between its times; panels on the right.
 *
 * Size: one scale (`SCALES`) for the bar's height, cover, buttons, icons and
 * text together, so a size never grows only the buttons. `standard` is the
 * bar as it always was: 78px, a 52px cover.
 *
 * Rhythm: square spectrum columns rising from the bar's bottom edge, behind
 * everything, fed by the audio analysis the fullscreen visualizer uses.
 * `off` draws and analyses nothing. `subtle` (default) and `strong` are
 * starting points: choosing one sets the six numbers of the look
 * (`RHYTHM_PRESETS`), and Fine-tune moves them one by one. As with the title
 * bar's height, only the numbers are stored and the named look is derived
 * from them, so a fine-tuned look matches no name and reads Custom. With the
 * system's reduced motion it is off whatever is stored, and the stored choice
 * and look come back with the motion. The same columns can also show behind
 * the playing song's row (`track-row.svelte`), always in one fixed, quieter
 * design of Subtle (`ROW_LOOK`): Off turns the row's off with the bar's, but
 * Subtle/Strong and Fine-tune are the player bar's alone.
 *
 * Show rhythm in (`rhythmIn`): where the columns show while Rhythm is on,
 * the player bar, the playing song's row, or both (default, as before the
 * choice existed). `barRhythm` and `rowRhythmOn` are the answers callers
 * read. The sidebar's spectrum follows Rhythm alone.
 */

export type PlayerLayout = "classic" | "inline" | "edge" | "split";
export type PlayerSize = "compact" | "standard" | "large";
export type PlayerRhythm = "off" | "subtle" | "strong";
export type PlayerRhythmIn = "bar" | "row" | "both";

export const LAYOUTS: readonly PlayerLayout[] = ["classic", "inline", "edge", "split"];
export const SIZES: readonly PlayerSize[] = ["compact", "standard", "large"];
export const RHYTHMS: readonly PlayerRhythm[] = ["off", "subtle", "strong"];
export const RHYTHM_INS: readonly PlayerRhythmIn[] = ["bar", "row", "both"];

/** A named look: every Rhythm choice but Off. */
export type RhythmPreset = Exclude<PlayerRhythm, "off">;

/**
 * How the rhythm columns look. Alphas are the adaptive colour's at full
 * intensity (`backdropGain` 2); the foreground draws at half of them.
 */
export interface RhythmLook {
  /** One column every `pitch` px, roughly: the count is the width over it, rounded. */
  pitch: number;
  /** The gap between columns, px. */
  gap: number;
  /** The tallest a column may get, as a share of the height it fills (the bar's, or the row's). */
  height: number;
  /** The column's body. */
  fill: number;
  /** The lit line along each column's top, px, and its alpha. */
  cap: number;
  capAlpha: number;
}

/** What Subtle and Strong set. Strong is the artboard's reference look (design/player-bar-rhythm/05-columns.html). */
export const RHYTHM_PRESETS: Record<RhythmPreset, RhythmLook> = {
  subtle: { pitch: 44, gap: 2, height: 0.58, fill: 0.15, cap: 2, capAlpha: 0.45 },
  strong: { pitch: 44, gap: 2, height: 0.58, fill: 0.25, cap: 2, capAlpha: 0.7 },
};

/** Fine-tune's range and step for each number, the artboard's sliders'. */
export const RHYTHM_RANGES: Record<keyof RhythmLook, { min: number; max: number; step: number }> = {
  pitch: { min: 24, max: 64, step: 1 },
  gap: { min: 0, max: 4, step: 0.5 },
  height: { min: 0.3, max: 0.7, step: 0.01 },
  fill: { min: 0.1, max: 0.45, step: 0.01 },
  cap: { min: 0, max: 3, step: 0.5 },
  capAlpha: { min: 0.3, max: 1, step: 0.05 },
};

const LOOK_KEYS = Object.keys(RHYTHM_RANGES) as (keyof RhythmLook)[];

/**
 * The muted text lifted while rhythm columns show behind it, so it stays AA
 * over a column at Strong: L 0.72 in the dark theme (from 0.63; 0.70 fell
 * short over very light covers), 0.47 in the light (from 0.50). A fill
 * fine-tuned past about 30% goes below AA: the user's choice, which
 * Fine-tune allows. One string for the player bar and the playing song row,
 * so the two cannot drift.
 */
export const RHYTHM_TEXT_LIFT =
  "[--muted-foreground:oklch(0.47_0_0)] dark:[--muted-foreground:oklch(0.72_0_0)]";

/** One step of the scale, in px. */
export type PlayerScale = {
  /** The bar's height. */
  bar: number;
  cover: number;
  /** Ghost buttons (shuffle, skip, repeat, volume, panels). */
  ghost: number;
  /** The one icon size for every control, play's glyph included. */
  icon: number;
  /** The placeholder's glyph when nothing is playing. */
  glyph: number;
  play: number;
  title: number;
  artist: number;
  /** Times and the queue badge. */
  time: number;
  /** A time's box, wide enough for "00:00" at `time`. */
  timeBox: number;
  /** The volume bar. */
  volume: number;
  /** Inline and Edge only: the widest the track info may take. */
  info: number;
  /** Between buttons of one group (ghost buttons already pad their icons). */
  gapIn: number;
  /** A label to what it labels (cover to title, a time to the seek). */
  gapText: number;
  /** Between groups; clearly bigger than `gapIn`. */
  gapOut: number;
  /** The on-state dot under shuffle and repeat. */
  dot: number;
  /** Split only: the left column's width, and the right one's, so the cluster sits on the window's centre. */
  split: number;
  /** Waveform seek, Classic: its height under the transport. */
  wave: number;
  /** Waveform seek, Inline and Split: its height in the one row. */
  waveRow: number;
  /** Waveform seek: the "−remaining" line under the total, a step below `time`. */
  remain: number;
};

/** Standard is the bar as it was (78px, 52px cover, size-8 buttons, 13/12/11px text, 102px volume) with 18px icons. */
export const SCALES: Record<PlayerSize, PlayerScale> = {
  compact: { bar: 64, cover: 40, ghost: 28, icon: 16, glyph: 18, play: 30, title: 12, artist: 11, time: 10, timeBox: 32, volume: 88, info: 224, gapIn: 2, gapText: 8, gapOut: 16, dot: 3, split: 240, wave: 20, waveRow: 36, remain: 8.5 },
  standard: { bar: 78, cover: 52, ghost: 32, icon: 18, glyph: 20, play: 36, title: 13, artist: 12, time: 11, timeBox: 36, volume: 102, info: 256, gapIn: 4, gapText: 10, gapOut: 24, dot: 4, split: 272, wave: 26, waveRow: 44, remain: 9.5 },
  large: { bar: 96, cover: 64, ghost: 40, icon: 22, glyph: 24, play: 46, title: 15, artist: 13, time: 12, timeBox: 40, volume: 120, info: 288, gapIn: 6, gapText: 12, gapOut: 28, dot: 4, split: 304, wave: 34, waveRow: 56, remain: 10.5 },
};

class PlayerBarStore {
  layout = $state<PlayerLayout>("classic");
  size = $state<PlayerSize>("standard");
  /** Off, or the named look last chosen: what Reset returns to. */
  rhythm = $state<PlayerRhythm>("subtle");
  /** The columns as drawn, a preset's or fine-tuned. */
  look = $state<RhythmLook>({ ...RHYTHM_PRESETS.subtle });
  /** Where the columns show while Rhythm is on: the player bar, the playing song's row, or both. */
  rhythmIn = $state<PlayerRhythmIn>("both");

  /** The Rhythm as drawn: off under the system's reduced motion, whatever is stored. */
  get shownRhythm(): PlayerRhythm {
    return reducedMotion.current ? "off" : this.rhythm;
  }

  /** The Rhythm the player bar draws: off when only the song row shows it. */
  get barRhythm(): PlayerRhythm {
    return this.rhythmIn === "row" ? "off" : this.shownRhythm;
  }

  /** Whether the playing song's row draws its columns. */
  get rowRhythmOn(): boolean {
    return this.shownRhythm !== "off" && this.rhythmIn !== "bar";
  }

  /** The named look the stored numbers are, or null for a custom one. */
  get rhythmPreset(): RhythmPreset | null {
    const named = (Object.keys(RHYTHM_PRESETS) as RhythmPreset[]).find((preset) =>
      LOOK_KEYS.every((key) => Math.abs(RHYTHM_PRESETS[preset][key] - this.look[key]) < 1e-6),
    );
    return named ?? null;
  }

  /** The current step of the scale. */
  get scale(): PlayerScale {
    return SCALES[this.size];
  }

  async restore() {
    const [layout, size, rhythm, look, rhythmIn] = await Promise.all([
      readSetting<PlayerLayout>("playerBarLayout", "classic"),
      readSetting<PlayerSize>("playerBarSize", "standard"),
      readSetting<PlayerRhythm>("playerBarRhythm", "subtle"),
      readSetting<unknown>("playerBarRhythmLook", null),
      readSetting<PlayerRhythmIn>("playerBarRhythmIn", "both"),
    ]);

    // Validated rather than trusted: the store is a file on disk, and an
    // unknown layout would render no bar at all.
    this.layout = LAYOUTS.includes(layout) ? layout : "classic";
    this.size = SIZES.includes(size) ? size : "standard";
    this.rhythm = RHYTHMS.includes(rhythm) ? rhythm : "subtle";
    this.rhythmIn = RHYTHM_INS.includes(rhythmIn) ? rhythmIn : "both";
    // A profile from before Fine-tune has no look: its choice's preset is it.
    // A number missing or not a number takes the preset's; one out of range
    // is clamped, so a hand-edited file cannot draw 2000px caps.
    const preset = RHYTHM_PRESETS[this.presetToReset];
    const stored = (typeof look === "object" && look !== null ? look : {}) as Record<string, unknown>;
    const restored = { ...preset };
    for (const key of LOOK_KEYS) {
      const value = stored[key];
      if (typeof value === "number" && Number.isFinite(value)) restored[key] = clampLook(key, value);
    }
    this.look = restored;
  }

  /** The preset Reset returns to: the one last chosen, or Strong when Rhythm is off. */
  get presetToReset(): RhythmPreset {
    return this.rhythm === "off" ? "strong" : this.rhythm;
  }

  setLayout(layout: PlayerLayout) {
    this.layout = layout;
    void writeSetting("playerBarLayout", layout);
  }

  setSize(size: PlayerSize) {
    this.size = size;
    void writeSetting("playerBarSize", size);
  }

  /** Off keeps the look; Subtle or Strong sets all of it to that preset. */
  setRhythm(rhythm: PlayerRhythm) {
    this.rhythm = rhythm;
    void writeSetting("playerBarRhythm", rhythm);
    if (rhythm !== "off") this.commitLook({ ...RHYTHM_PRESETS[rhythm] });
  }

  setRhythmIn(rhythmIn: PlayerRhythmIn) {
    this.rhythmIn = rhythmIn;
    void writeSetting("playerBarRhythmIn", rhythmIn);
  }

  /** Live while a slider drags, so the columns follow the thumb. */
  previewLook(key: keyof RhythmLook, value: number) {
    this.look = { ...this.look, [key]: clampLook(key, value) };
  }

  /** The look as a decision: applied and written down. */
  commitLook(look: RhythmLook) {
    const next = { ...look };
    for (const key of LOOK_KEYS) next[key] = clampLook(key, look[key]);
    this.look = next;
    void writeSetting("playerBarRhythmLook", $state.snapshot(this.look));
  }

  /** Fine-tune's Reset: back to the preset last chosen. */
  resetLook() {
    this.commitLook({ ...RHYTHM_PRESETS[this.presetToReset] });
  }
}

/** Into its range, on its step, without the float tail a step leaves (0.15000000000000002). */
function clampLook(key: keyof RhythmLook, value: number) {
  const { min, max, step } = RHYTHM_RANGES[key];
  const snapped = Math.round(value / step) * step;
  return Number(Math.min(Math.max(snapped, min), max).toFixed(2));
}

export const playerBar = new PlayerBarStore();
