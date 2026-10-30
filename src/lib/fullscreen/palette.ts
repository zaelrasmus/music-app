/**
 * Colours for the fullscreen player's backdrop and visualizer, taken from the
 * track's generated cover.
 *
 * v1 derives them from the cover *seed* -- the same hash and hues as
 * `coverGradient` in `$lib/cover`, so a track with no artwork gets exactly the
 * colours of its tile. A track with real artwork still gets its seed's
 * colours, which need not match the picture; sampling the artwork itself (a
 * few dominant colours of a downscaled copy) is the follow-up.
 *
 * Every colour stays inside sRGB (chroma <= 0.16 at these lightnesses), as in
 * the design lab (`design/src/data/palette.ts`).
 */
export type Palette = {
  /** The cover's first hue, 0-360. */
  hue: number;
  /** The cover's second hue. */
  hue2: number;
  /** Bright and saturated: highlights, active lyric glow, visualizer peaks. */
  vivid: string;
  /** The second hue at the same strength. */
  vivid2: string;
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

/** FNV-1a, the same as `$lib/cover`'s, so the hues land where the tile's do. */
function hash(text: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
}

export function paletteFor(seed: string): Palette {
  const h = hash(seed || "untitled");
  const hue = h % 360;
  const shift = 24 + ((h >>> 9) % 44);
  const hue2 = (hue + shift) % 360;
  return {
    hue,
    hue2,
    vivid: `oklch(0.74 0.14 ${hue})`,
    vivid2: `oklch(0.66 0.15 ${hue2})`,
    mid: `oklch(0.52 0.12 ${hue})`,
    deep: `oklch(0.2 0.05 ${hue})`,
    deep2: `oklch(0.24 0.07 ${hue2})`,
    vividAlpha: (alpha) => `oklch(0.74 0.14 ${hue} / ${alpha})`,
    vivid2Alpha: (alpha) => `oklch(0.66 0.15 ${hue2} / ${alpha})`,
  };
}
