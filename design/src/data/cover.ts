/**
 * Cover art for tracks that have none. Copied from the app's
 * `src/lib/cover.ts` unchanged (comments trimmed), so every tile here is the
 * tile the app paints for the same artist and title.
 */

/** FNV-1a over UTF-16 code units (`charCodeAt`). Exported for `palette.ts`. */
export function hash(text: string): number {
	let h = 0x811c9dc5;
	for (let i = 0; i < text.length; i++) {
		h ^= text.charCodeAt(i);
		h = Math.imul(h, 0x01000193);
	}
	return h >>> 0;
}

/** A CSS gradient for one track. */
export function coverGradient(seed: string): string {
	const h = hash(seed || "untitled");

	const hue = h % 360;
	// A second hue close enough to look like one object lit from an angle,
	// rather than two unrelated colours meeting in the middle.
	const shift = 24 + ((h >>> 9) % 44);
	const angle = 110 + ((h >>> 17) % 60);

	const from = `oklch(0.66 0.16 ${hue})`;
	const to = `oklch(0.48 0.19 ${(hue + shift) % 360})`;

	return `linear-gradient(${angle}deg, ${from}, ${to})`;
}

/** The text a track's art is derived from. */
export function coverSeed(track: { title: string; artist?: string | null }): string {
	return `${track.artist ?? ""}::${track.title}`;
}
