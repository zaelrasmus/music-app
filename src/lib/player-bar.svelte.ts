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
 * Rhythm: soft spectrum bars rising from the bar's bottom edge, behind
 * everything, fed by the audio analysis the fullscreen visualizer uses.
 * `subtle` (default) at about 9% of the foreground, `strong` at about 16%,
 * `off` draws and analyses nothing. With the system's reduced motion it is
 * off whatever is stored, and the stored choice comes back with the motion.
 */

export type PlayerLayout = "classic" | "inline" | "edge" | "split";
export type PlayerSize = "compact" | "standard" | "large";
export type PlayerRhythm = "off" | "subtle" | "strong";

export const LAYOUTS: readonly PlayerLayout[] = ["classic", "inline", "edge", "split"];
export const SIZES: readonly PlayerSize[] = ["compact", "standard", "large"];
export const RHYTHMS: readonly PlayerRhythm[] = ["off", "subtle", "strong"];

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
  rhythm = $state<PlayerRhythm>("subtle");

  /** The current step of the scale. */
  get scale(): PlayerScale {
    return SCALES[this.size];
  }

  async restore() {
    const [layout, size, rhythm] = await Promise.all([
      readSetting<PlayerLayout>("playerBarLayout", "classic"),
      readSetting<PlayerSize>("playerBarSize", "standard"),
      readSetting<PlayerRhythm>("playerBarRhythm", "subtle"),
    ]);

    // Validated rather than trusted: the store is a file on disk, and an
    // unknown layout would render no bar at all.
    this.layout = LAYOUTS.includes(layout) ? layout : "classic";
    this.size = SIZES.includes(size) ? size : "standard";
    this.rhythm = RHYTHMS.includes(rhythm) ? rhythm : "subtle";
  }

  setLayout(layout: PlayerLayout) {
    this.layout = layout;
    void writeSetting("playerBarLayout", layout);
  }

  setSize(size: PlayerSize) {
    this.size = size;
    void writeSetting("playerBarSize", size);
  }

  setRhythm(rhythm: PlayerRhythm) {
    this.rhythm = rhythm;
    void writeSetting("playerBarRhythm", rhythm);
  }
}

export const playerBar = new PlayerBarStore();
