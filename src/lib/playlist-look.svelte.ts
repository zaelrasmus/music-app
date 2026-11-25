import { readSetting, writeSetting } from "$lib/settings.svelte";

/**
 * The playlist page's look, Settings → Appearance → Playlist page →
 * Fine-tune: the hybrid artboard's tuning controls
 * (design/playlist-header/04-hybrid.html) as the user's own, plus the space
 * between the title block and the toolbar. The defaults are the artboard's
 * defaults, the look the page was built at, so nothing changes until a
 * slider moves. A page opened from Search draws the same backdrop and head,
 * so it follows the same look. Stored as one object (`playlistLook`).
 *
 * - `gap`: the title block's last line to the toolbar's 36px row at rest,
 *   px (`page-header.svelte`'s `gap`). The band keeps its own air over the
 *   row (under the bar, or a tall bar's docking padding), so below that air
 *   the toolbar comes no closer.
 * - `blur`: the picture's softening on top of its pre-blur, px
 *   (`playlist-backdrop.svelte`). The artboard's Blur is the whole blur at
 *   page scale (about 110 for the pre-blur); this adds to it, up to about
 *   the artboard's 160 at the top of its range.
 * - `headShade`: the grey the blurred cover's brightest is brought down to
 *   behind the header (`cover-tones.svelte.ts`); 88 keeps the header's
 *   muted text AA, above it a bright cover can fall short.
 * - `sheet`, `frost`, `hairline`: the sheet from the toolbar's top down,
 *   the surface's %, the frost's px (0: none), the 1px line along its top.
 * - `reach`: px below the toolbar's bottom where the backdrop is gone, faded
 *   out over its last `REACH_FADE` px.
 * - `evenLight`: the picture's light evened out (and its saturation lifted)
 *   when it is pre-blurred; off, the picture as drawn. A picture is read
 *   again when it changes (cached per setting).
 */
export interface PlaylistLook {
  gap: number;
  blur: number;
  headShade: number;
  sheet: number;
  frost: number;
  reach: number;
  hairline: boolean;
  evenLight: boolean;
}

export type PlaylistLookNumber = { [K in keyof PlaylistLook]: PlaylistLook[K] extends number ? K : never }[keyof PlaylistLook];
export type PlaylistLookSwitch = Exclude<keyof PlaylistLook, PlaylistLookNumber>;

/** The page as built: the artboard's defaults, and the head's 16px between the title and the toolbar. */
export const PLAYLIST_LOOK_DEFAULTS: PlaylistLook = {
  gap: 16,
  blur: 8,
  headShade: 88,
  sheet: 60,
  frost: 12,
  reach: 320,
  hairline: true,
  evenLight: true,
};

/** Fine-tune's range and step for each number: the artboard's sliders', the gap's and the blur's around today's. */
export const PLAYLIST_LOOK_RANGES: Record<PlaylistLookNumber, { min: number; max: number; step: number }> = {
  gap: { min: 0, max: 64, step: 2 },
  blur: { min: 0, max: 120, step: 2 },
  headShade: { min: 40, max: 160, step: 2 },
  sheet: { min: 30, max: 85, step: 1 },
  frost: { min: 0, max: 40, step: 1 },
  reach: { min: 200, max: 720, step: 10 },
};

/** The px over which the backdrop fades out, ending `reach` below the toolbar. */
export const REACH_FADE = 160;

const NUMBER_KEYS = Object.keys(PLAYLIST_LOOK_RANGES) as PlaylistLookNumber[];
const SWITCH_KEYS: PlaylistLookSwitch[] = ["hairline", "evenLight"];
const KEY = "playlistLook";

class PlaylistLookStore {
  look = $state<PlaylistLook>({ ...PLAYLIST_LOOK_DEFAULTS });

  /** Every value at its default: Reset has nothing to do. */
  get isDefault(): boolean {
    return (
      NUMBER_KEYS.every((key) => this.look[key] === PLAYLIST_LOOK_DEFAULTS[key]) &&
      SWITCH_KEYS.every((key) => this.look[key] === PLAYLIST_LOOK_DEFAULTS[key])
    );
  }

  async restore() {
    const stored = await readSetting<unknown>(KEY, null);
    // Validated rather than trusted: the store is a file on disk. A value
    // missing, of the wrong type, not finite or out of range takes its
    // default, so a hand-edited file cannot draw a 5000px fade.
    const from = (typeof stored === "object" && stored !== null ? stored : {}) as Record<string, unknown>;
    const restored = { ...PLAYLIST_LOOK_DEFAULTS };
    for (const key of NUMBER_KEYS) {
      const value = from[key];
      const { min, max } = PLAYLIST_LOOK_RANGES[key];
      if (typeof value === "number" && Number.isFinite(value) && value >= min && value <= max) {
        restored[key] = snap(key, value);
      }
    }
    for (const key of SWITCH_KEYS) {
      const value = from[key];
      if (typeof value === "boolean") restored[key] = value;
    }
    this.look = restored;
  }

  /** Live while a slider drags, so the page follows the thumb. */
  preview(key: PlaylistLookNumber, value: number) {
    this.look = { ...this.look, [key]: snap(key, value) };
  }

  /** The look as a decision: applied and written down. */
  commit(look: PlaylistLook = this.look) {
    const next = { ...look };
    for (const key of NUMBER_KEYS) next[key] = snap(key, look[key]);
    this.look = next;
    void writeSetting(KEY, $state.snapshot(this.look));
  }

  /** A switch: applied and written down at once. */
  setSwitch(key: PlaylistLookSwitch, on: boolean) {
    this.commit({ ...this.look, [key]: on });
  }

  /** Fine-tune's Reset: back to the page as built. */
  reset() {
    this.commit({ ...PLAYLIST_LOOK_DEFAULTS });
  }
}

/** Into its range, on its step, without the float tail a step leaves. */
function snap(key: PlaylistLookNumber, value: number) {
  const { min, max, step } = PLAYLIST_LOOK_RANGES[key];
  const snapped = Math.round(value / step) * step;
  return Number(Math.min(Math.max(snapped, min), max).toFixed(2));
}

export const playlistLook = new PlaylistLookStore();
