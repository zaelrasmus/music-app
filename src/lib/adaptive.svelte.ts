import { mode } from "mode-watcher";
import {
  IMMERSION_PARTS,
  IMMERSIVE_TOKENS,
  steeped,
  type ImmersionPart,
  type ImmersionParts,
} from "$lib/adaptive-theme";
import { coverSeed } from "$lib/cover";
import { covers } from "$lib/covers.svelte";
import { readArtworkPalette } from "$lib/fullscreen/artwork-palette";
import { reducedMotion } from "$lib/fullscreen/motion.svelte";
import { useNowPlaying } from "$lib/fullscreen/now-playing.svelte";
import { oklch, oklchParts, paletteFor, type Oklch } from "$lib/fullscreen/palette";
import { readSetting, writeSetting } from "$lib/settings.svelte";

/**
 * Adaptive colour (port S13, refresh S45): the playing track's cover colours
 * a few playback places, so colour means "what is playing now". Ported from
 * the lab's `adaptive.svelte.ts`; the lab's per-place toggles and its
 * transition slider are constants here, all on and `FADE` ms.
 *
 * Level (Settings → Appearance → Adaptive colour, default Accents):
 * - `off`: the window as before, black and white.
 * - `accents`, Layer 1: the seek bar's played part (Line, Edge and the
 *   waveform), the volume fill, the playing bars (the current row in lists,
 *   the queue, the sidebar row's spectrum and the player bar's rhythm, at
 *   `backdropGain` times their alpha), the lyrics Spotlight on the sung line,
 *   and the Sound tab's EQ curve, the spectrum behind it and the meters.
 * - `ambient`, Layer 1 and Layer 2: also a soft wash behind the player bar
 *   from its cover (`BAR_WASH`% at full intensity) and a tint over the right
 *   panel (`PANEL_TINT`%).
 * - `immersive`, Ambient and Steeped (adaptive immersion S5): the theme's
 *   neutral tokens lean to the colour's hue, like a theme generated from the
 *   cover: surfaces, primary text (still near-white), muted text and icons,
 *   borders, and the hover and selected fills (`$lib/adaptive-theme`, after
 *   `design/adaptive-immersion/03-steeped.html`). Every tinted text is lifted
 *   until it keeps AA on the worst surface it sits on. Fine-tune switches each
 *   part off on its own (S6, `parts`).
 * Layer 3 (refresh S45d) kept body text, selection, focus, toggles, the Play
 * button and the window background grey; Immersive reverses that for text,
 * the window and hover / selected fills (adaptive immersion S4), while Play,
 * the focus ring, destructive, `--signal` and the tag colours keep theirs.
 * The other levels still never touch Layer 3, and a playlist page's backdrop
 * keeps the playlist's colour (S45e).
 *
 * The colour (S45a): the cover the player bar shows, read by the fullscreen
 * player's palette code (`readArtworkPalette`), its first colour lifted to
 * read as light (OKLCH L >= `LIGHT_FLOOR`, as the playlist page's glow). A
 * track with no artwork shows its generated gradient, whose colour is known
 * (`paletteFor`, the same hue). A near-grey cover has no colour (L25): every
 * place then looks exactly as with Off, the seek bar included. A picture
 * that cannot be read (a remote thumbnail without CORS) is treated the same,
 * rather than borrowing a colour the cover does not show. Until a new cover
 * is read the previous colour stays, so a song change never flashes grey.
 *
 * Intensity (Fine-tune, 0-100, default 100): Layer 1 is the colour mixed with
 * the foreground (100: the colour, 0: the foreground); Layer 2 scales with it.
 *
 * Published on the document root by `useAdaptiveColour` (mounted once, in
 * `+layout.svelte`), as registered custom properties so the song change
 * crossfades over `FADE` ms, canvases included (they read the computed value
 * each frame); instant under reduced motion:
 * - `--adaptive-source`: the colour, or the foreground when there is none.
 * - `--adaptive-glow`: the colour, or transparent: the washes' ink.
 * - `--adaptive`: Layer 1's ink, the source mixed with the foreground by
 *   Intensity (registered too, so its computed value is a plain colour).
 * - `--adaptive-bar-wash`, `--adaptive-panel-tint`: Layer 2's strengths, %.
 * A place reads them only while `accents` or `ambient` is true; otherwise it
 * draws exactly what it drew before this feature.
 *
 * Immersive overrides the stylesheet's own tokens on the root (`--background`,
 * `--foreground`, ... `IMMERSIVE_TOKENS`), registered in `layout.css` so they
 * crossfade with the song; with another level, no colour (a grey cover, no
 * track), Intensity 0 or a part switched off they are removed, and the
 * stylesheet's tokens apply exactly as before. A theme switch recomputes them.
 */

export type AdaptiveLevel = "off" | "accents" | "ambient" | "immersive";

const LEVELS: AdaptiveLevel[] = ["off", "accents", "ambient", "immersive"];

/** Every Steeped part on: Immersive as designed. */
const ALL_PARTS: ImmersionParts = { surfaces: true, primary: true, muted: true, borders: true, fills: true };

export const INTENSITY_RANGE = { min: 0, max: 100 } as const;

/** The crossfade on a song change, ms (refresh S45e: about 600-800). */
const FADE = 700;
/** The player bar wash's strength at its cover, % of the colour at full intensity (S45c: about 3-6%). */
const BAR_WASH = 6;
/** The right panel tint's strength at its top, % of the colour at full intensity. */
const PANEL_TINT = 5;
/** A colour with less OKLCH chroma than this is grey (the palette's own grey cut). */
const GREY_CHROMA = 0.04;
/** The colour's least OKLCH lightness, so a dark cover still reads as light (the playlist glow's floor). */
const LIGHT_FLOOR = 0.72;

/** A cover colour as the adaptive colour: lifted to read as light; null when near grey. */
function lifted(colour: Oklch): string | null {
  return colour.c < GREY_CHROMA ? null : oklch({ ...colour, l: Math.max(colour.l, LIGHT_FLOOR) });
}

class AdaptiveStore {
  level = $state<AdaptiveLevel>("accents");
  /** In `INTENSITY_RANGE`. */
  intensity = $state(100);
  /** The playing cover's colour; null with nothing playing, a grey cover or one that cannot be read. */
  colour = $state<string | null>(null);

  /** True when Layer 1's places take the colour now. */
  get accents(): boolean {
    return this.level !== "off" && this.colour !== null;
  }

  /** Steeped's parts on (Fine-tune, under Immersive). */
  parts = $state<ImmersionParts>({ ...ALL_PARTS });

  /** True when Layer 2's places take the colour now; Immersive includes Ambient. */
  get ambient(): boolean {
    return (this.level === "ambient" || this.level === "immersive") && this.colour !== null;
  }

  /** True when the theme's neutrals lean to the colour now. */
  get immersive(): boolean {
    return this.level === "immersive" && this.colour !== null;
  }

  /**
   * The alpha factor for a backdrop drawn in `--adaptive` (rhythm bars, the
   * EQ spectrum): the colour is far darker than the white foreground, so at
   * the foreground's low alpha its hue reads as grey. 2 at full intensity,
   * back to 1 at intensity 0 (the foreground) or with no colour.
   */
  get backdropGain(): number {
    return this.accents ? 1 + this.intensity / 100 : 1;
  }

  async restore() {
    const [level, intensity, parts] = await Promise.all([
      readSetting<AdaptiveLevel>("adaptiveColour", "accents"),
      readSetting<number>("adaptiveIntensity", 100),
      readSetting<unknown>("adaptiveImmersion", {}),
    ]);

    // Validated rather than trusted: the settings file is on disk and editable.
    this.level = LEVELS.includes(level) ? level : "accents";
    this.intensity = Number.isFinite(intensity) ? clamp(intensity) : 100;
    // A part missing or not a boolean is on.
    const from = (typeof parts === "object" && parts !== null ? parts : {}) as Record<string, unknown>;
    const restored = { ...ALL_PARTS };
    for (const part of IMMERSION_PARTS) {
      if (typeof from[part] === "boolean") restored[part] = from[part];
    }
    this.parts = restored;
  }

  setLevel(level: AdaptiveLevel) {
    this.level = level;
    void writeSetting("adaptiveColour", level);
  }

  /** Live while the slider drags, so the colour follows the thumb. */
  previewIntensity(intensity: number) {
    this.intensity = clamp(intensity);
  }

  /** The intensity as a decision: applied and written down. */
  commitIntensity(intensity: number) {
    this.intensity = clamp(intensity);
    void writeSetting("adaptiveIntensity", this.intensity);
  }

  /** One Steeped part on or off. */
  setPart(part: ImmersionPart, on: boolean) {
    this.parts = { ...this.parts, [part]: on };
    void writeSetting("adaptiveImmersion", $state.snapshot(this.parts));
  }
}

function clamp(intensity: number) {
  return Math.min(Math.max(Math.round(intensity), INTENSITY_RANGE.min), INTENSITY_RANGE.max);
}

export const adaptive = new AdaptiveStore();

/**
 * Registered, so a transition can interpolate them and a canvas reads a plain
 * colour from `getComputedStyle`. Once per document: registering twice throws
 * (a hot reload of this module).
 */
function register(name: string, initial: string) {
  try {
    CSS.registerProperty({ name, syntax: "<color>", inherits: true, initialValue: initial });
  } catch {
    // Already registered.
  }
}

/**
 * Follows the playing cover into `adaptive.colour` and publishes the custom
 * properties on the document root. Call once, during the layout's
 * initialisation.
 */
export function useAdaptiveColour() {
  register("--adaptive-source", "white");
  register("--adaptive-glow", "transparent");
  register("--adaptive", "white");

  const now = useNowPlaying();
  /** The picture the player bar shows: stored artwork first, then the provider's thumbnail. */
  const art = $derived(now.track ? (covers.url(now.track.coverKey) ?? now.track.remoteThumbnailUrl) : null);
  const seed = $derived(now.track ? coverSeed(now.track) : null);

  $effect(() => {
    const url = art;
    if (seed === null) {
      adaptive.colour = null;
      return;
    }
    if (url === null) {
      // The generated gradient's first colour (`coverGradient`, `paletteFor`'s hue).
      adaptive.colour = lifted({ l: 0.66, c: 0.16, h: paletteFor(seed).hue });
      return;
    }
    let current = true;
    void readArtworkPalette(url).then((palette) => {
      if (current) adaptive.colour = palette ? lifted(oklchParts(palette.vivid)) : null;
    });
    return () => {
      current = false;
    };
  });

  /** The theme the tokens were last computed for, so a switch does not fade. */
  let wasDark: boolean | null = null;
  $effect(() => {
    const root = document.documentElement.style;
    const colour = adaptive.colour;
    const intensity = adaptive.intensity;
    root.setProperty("--adaptive-source", colour ?? "var(--foreground)");
    root.setProperty("--adaptive-glow", colour ?? "transparent");
    root.setProperty("--adaptive", `color-mix(in oklab, var(--adaptive-source) ${intensity}%, var(--foreground))`);
    root.setProperty("--adaptive-bar-wash", `${(BAR_WASH * intensity) / 100}%`);
    root.setProperty("--adaptive-panel-tint", `${(PANEL_TINT * intensity) / 100}%`);

    // Immersive: the theme's own tokens, overridden while there is something to steep them in.
    const dark = (mode.current ?? (document.documentElement.classList.contains("dark") ? "dark" : "light")) === "dark";
    const tokens =
      adaptive.immersive && colour !== null && intensity > 0
        ? steeped(oklchParts(colour), dark ? "dark" : "light", intensity, adaptive.parts).tokens
        : {};
    for (const name of IMMERSIVE_TOKENS) {
      if (name in tokens) root.setProperty(name, tokens[name]);
      else root.removeProperty(name);
    }

    // `layout.css` already shortens every transition under reduced motion; this says it here too.
    // The theme's tokens fade only under Immersive and not on a theme switch, which is instant
    // for every other token (mode-watcher turns transitions off for it).
    const switched = wasDark !== null && wasDark !== dark;
    wasDark = dark;
    const fading = [
      "--adaptive-source",
      "--adaptive-glow",
      ...(adaptive.level === "immersive" && !switched ? IMMERSIVE_TOKENS : []),
    ];
    root.setProperty(
      "transition",
      reducedMotion.current ? "none" : fading.map((name) => `${name} ${FADE}ms ease-in-out`).join(", "),
    );
  });
}
