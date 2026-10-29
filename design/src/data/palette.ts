import { hash } from "./cover";

/**
 * Colours taken from a track's cover, for backdrops and visualizers.
 *
 * The lab's covers are `coverGradient`, so the palette is derived from the same
 * hash and lands on the same two hues the tile shows. The real app gets them
 * from the artwork (a few dominant colours of a downscaled cover); a cover with
 * no artwork falls back to exactly this.
 *
 * Every colour stays inside sRGB (chroma <= 0.16 at these lightnesses) so the
 * native gradients match (REPLICATION.md, "oklch gradients").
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
	/** A softer dark tint of the second hue, for a backdrop's second blob. */
	deep2: string;
	/** `vivid` as an `oklch(L C H / ` prefix: append `alpha)` for a translucent copy. */
	vividAlpha: (alpha: number) => string;
	vivid2Alpha: (alpha: number) => string;
};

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
