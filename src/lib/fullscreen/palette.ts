/**
 * Colours for the fullscreen player's backdrop and visualizer.
 *
 * Two sources, one shape:
 * - `paletteFor(seed)`: from the cover *seed* -- the same hash and hues as
 *   `coverGradient` in `$lib/cover`, so a track with no artwork gets exactly
 *   the colours of its tile. Always available, and the fallback.
 * - `paletteFromColours(colours)`: from colours measured in the real artwork
 *   (`readArtworkPalette` in `./artwork-palette`), when its pixels can be read.
 *
 * Every colour is written `oklch(L C H)` and kept near sRGB (chroma <= 0.16 at
 * these lightnesses), as in the design lab (`design/src/data/palette.ts`).
 */
export type Palette = {
  /** The cover's first hue, 0-360. */
  hue: number;
  /** The cover's second hue. */
  hue2: number;
  /** Bright and saturated: highlights, the cover's border, visualizer peaks. */
  vivid: string;
  /** The second colour at the same strength. */
  vivid2: string;
  /** A third accent, for gradients that run through three colours. */
  vivid3: string;
  /** Mid tone: bars, rings, fills. */
  mid: string;
  /** Very dark tint of the cover: the backdrop's base. */
  deep: string;
  /** A softer dark tint of the second hue, for the backdrop's second blob. */
  deep2: string;
  /** `vivid` with an alpha. */
  vividAlpha: (alpha: number) => string;
  vivid2Alpha: (alpha: number) => string;
};

/** A colour in OKLCH: lightness 0..1, chroma 0..~0.4, hue in degrees. */
export type Oklch = { l: number; c: number; h: number };

/** FNV-1a, the same as `$lib/cover`'s, so the hues land where the tile's do. */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

/** `oklch(L C H)`, or `oklch(L C H / alpha)` when an alpha is given. */
export function oklch({ l, c, h }: Oklch, alpha?: number): string {
  const body = `${l.toFixed(3)} ${c.toFixed(3)} ${(((h % 360) + 360) % 360).toFixed(1)}`;
  return alpha === undefined ? `oklch(${body})` : `oklch(${body} / ${alpha})`;
}

/** The parts of an `oklch(L C H)` string; the palette's colours are written this way. */
export function oklchParts(colour: string): Oklch {
  const m = colour.match(/oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)/);
  return m ? { l: Number(m[1]), c: Number(m[2]), h: Number(m[3]) } : { l: 0.74, c: 0.14, h: 0 };
}

/** The palette from up to three colours, strongest first. */
function build(one: Oklch, two: Oklch, three: Oklch): Palette {
  return {
    hue: one.h,
    hue2: two.h,
    vivid: oklch(one),
    vivid2: oklch(two),
    vivid3: oklch(three),
    mid: oklch({ l: 0.52, c: Math.min(one.c, 0.12), h: one.h }),
    deep: oklch({ l: 0.2, c: Math.min(one.c, 0.05), h: one.h }),
    deep2: oklch({ l: 0.24, c: Math.min(two.c, 0.07), h: two.h }),
    vividAlpha: (alpha) => oklch(one, alpha),
    vivid2Alpha: (alpha) => oklch(two, alpha),
  };
}

export function paletteFor(seed: string): Palette {
  const h = hash(seed || "untitled");
  const hue = h % 360;
  const shift = 24 + ((h >>> 9) % 44);
  const hue2 = (hue + shift) % 360;
  return build(
    { l: 0.74, c: 0.14, h: hue },
    { l: 0.66, c: 0.15, h: hue2 },
    { l: 0.7, c: 0.14, h: (hue - shift / 2 + 360) % 360 },
  );
}

/**
 * The palette from colours measured in the artwork, strongest first (one to
 * three). Hues are kept; lightness and chroma are pulled into the range the
 * player draws with, so a dark cover still gives a visible border and a pale
 * one does not glare. Missing colours are made by turning the hue.
 */
export function paletteFromColours(colours: Oklch[]): Palette {
  const tame = ({ l, c, h }: Oklch, lift: number): Oklch => ({
    l: Math.min(0.86, Math.max(0.62, l + lift)),
    c: Math.min(0.16, c * 1.1),
    h,
  });
  const one = tame(colours[0], 0.04);
  const two = colours[1] ? tame(colours[1], 0) : { ...one, l: one.l - 0.08, h: one.h + 32 };
  const three = colours[2] ? tame(colours[2], 0) : { ...two, l: (one.l + two.l) / 2, h: one.h - 28 };
  return build(one, two, three);
}
