/**
 * Playlist covers in the lab (S36g) and what the playlist page's backdrop
 * reads from them (S36a).
 *
 * "Covers: Artwork / Gradient" (default Artwork, `?plCovers=`): Artwork is
 * the generated picture (`data/artwork.ts`), Gradient the app's generated
 * gradient (`data/cover.ts`), kept to compare against. Every place that
 * draws a playlist's cover reads `playlistCover`, so the sidebar's rows, the
 * rail, the flyout, the page's cover and its docked thumbnail show the same
 * object. Track covers stay gradients: they are not what the backdrop is
 * about.
 *
 * Tones (`coverTones`): what the backdrop needs from a cover, worked out
 * once per cover and kept for the session.
 * - `colour`, the Colour backdrop (Spotify's way): the cover's dominant
 *   colour with its OKLCH lightness capped at `COLOUR_CAP` and its chroma
 *   kept (reduced only as far as sRGB needs at that lightness), so white
 *   text holds over it whatever the cover. Artwork is sampled: drawn into a
 *   48px canvas, its pixels binned by hue, the bin with the most chroma
 *   (pixels x chroma: a big pale field loses to a smaller vivid shape, as
 *   the eye picks it) averaged in OKLab. Near-grey covers fall back to the
 *   average colour. A gradient needs no sampling: its first colour is known
 *   (`coverGradient`'s `oklch(0.66 0.16 hue)`).
 * - `light`, the Toolbar backdrop Hint's glow (S43c): the same dominant
 *   colour, not darkened but lifted to at least `LIGHT_FLOOR` OKLCH
 *   lightness, as a light is; at the glow's 6-60% over the dark surface the
 *   capped `colour` lifts it by a few sRGB levels only, which cannot be seen.
 * - `light2`, the Hint's second spot (S44b): the cover's second colour,
 *   lifted the same way. Artwork: the hue bin with the most chroma weight
 *   at least `SECOND_APART` degrees from the dominant one, if it holds at
 *   least `SECOND_SHARE` of the dominant bin's weight (else the cover has
 *   no second colour and `light2` is `light`). A gradient: its second
 *   colour (`coverGradient`'s `oklch(0.48 0.19 hue + shift)`), lifted.
 * - `blur`, the Blurred cover backdrop: a CSS background for a layer the
 *   size of the page's column. Artwork is pre-blurred once into a 64px
 *   canvas (blur 7px at that size, the picture overscanned so the blur
 *   does not pull in transparent edges, saturation lifted 20% so the
 *   darkening on top does not grey it) and shown scaled to cover the
 *   column: at ~720px that is a ~80px blur, which a CSS `filter: blur()`
 *   on a full-column layer would recompute on every scroll frame the layer
 *   moves in. The blur is heavy on purpose: what sits behind the header's
 *   right half is the cover's colours spread out, not whichever corner of
 *   it lands there (a near-black corner made a bright cover's header read
 *   black, L62). Then its light is evened out, colours kept (each pixel's
 *   OKLCH lightness moved to `PICTURE_L` keeping `PICTURE_SPREAD` of its
 *   distance from the picture's mean; hue and chroma as they were): the
 *   page's profile (bright header, dark band, rows between, S36b) is made
 *   by the shade over it, and a picture whose dark half happens to sit
 *   behind the header would turn that profile upside down. A dark cover
 *   is lifted the same way, so it is a colour behind the header, not black.
 *   The browser's smooth upscale of an already blurred 64px image adds no
 *   visible grid. A gradient is its own blur.
 *
 * - `head` and `shade`, how much of the window's surface goes over the
 *   blurred cover, as alphas, for reference 1's profile (S36b, L61): `head`
 *   behind the header brings the picture's brightest to grey `HEAD_TARGET`
 *   (bright: the header's text has its own scrim, `PlaylistHeader`, so the
 *   picture is not darkened for it); `shade` behind the rows brings it to
 *   grey `SHADE_TARGET` (80; the page's muted text over a backdrop, the
 *   foreground at 78%, holds 4.5:1 up to ~90, S36c). Both are worked out
 *   from the blurred image's 98th-percentile luminance as the grey `v` with
 *   that luminance, alpha = (v - target) / (v - surface): as much as this
 *   cover needs, no more, so a dark cover keeps its colour and a bright one
 *   is brought to the same levels. Because every cover's header peaks at
 *   the same grey, one scrim strength behind the title fits them all. A
 *   gradient's are worked out from its known lighter colour (OKLCH L 0.66).
 *
 * Until a cover's tones arrive (an image decode, a frame or two) the
 * backdrop draws nothing.
 */

import { SvelteMap } from "svelte/reactivity";
import { artworkBackground, artworkUrl, oklchHex, oklchRgb, rgbToOklch, type Oklch } from "../../../data/artwork";
import { coverGradient, hash } from "../../../data/cover";

export type CoverStyle = "artwork" | "gradient";
const STYLES: readonly CoverStyle[] = ["artwork", "gradient"];

/** The Colour backdrop's lightness cap (S36a): white text keeps ~8:1 over it. */
export const COLOUR_CAP = 0.42;

/** One store for the playlist page's lab switches (S35f, S36), `design-lab:playlist`. */
const KEY = "design-lab:playlist";
const params = new URLSearchParams(location.search);

function saved(): Record<string, unknown> {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		return raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
	} catch {
		return {};
	}
}

/** A switch's first value: the URL's for one visit, else the saved one, else the default. */
export function initialPref<T extends string>(param: string, key: string, values: readonly T[], fallback: T): T {
	return values.find((v) => v === params.get(param)) ?? values.find((v) => v === saved()[key]) ?? fallback;
}

/** A slider's first value, as `initialPref`: a whole number, clamped to its range. */
export function initialNumber(param: string, key: string, min: number, max: number, fallback: number): number {
	for (const raw of [params.get(param), saved()[key]]) {
		const n = Number(raw);
		if (raw !== null && raw !== undefined && raw !== "" && Number.isFinite(n)) return Math.min(max, Math.max(min, Math.round(n)));
	}
	return fallback;
}

/** Remembers one switch, keeping the others' saved values. */
export function savePref(key: string, value: string) {
	try {
		localStorage.setItem(KEY, JSON.stringify({ ...saved(), [key]: value }));
	} catch {
		// The lab keeps working without storage.
	}
}

class Covers {
	#style = $state<CoverStyle>(initialPref("plCovers", "covers", STYLES, "artwork"));

	get style() {
		return this.#style;
	}
	set style(value: CoverStyle) {
		this.#style = value;
		savePref("covers", value);
	}
}

export const covers = new Covers();

/** A playlist cover as a CSS background, in the lab's current style. */
export function playlistCover(seed: string): string {
	return covers.style === "artwork" ? artworkBackground(seed) : coverGradient(seed);
}

export type CoverTones = {
	/** The Colour backdrop's colour, hex. */
	colour: string;
	/** The Hint glow's colour (S43c), hex: the dominant colour, lifted to `LIGHT_FLOOR`. */
	light: string;
	/** The second spot's colour (S44b), hex: the cover's second colour, lifted the same way; `light` when it has none. */
	light2: string;
	/** The Blurred cover backdrop's layer, a CSS background. */
	blur: string;
	/** The surface's alpha over the blurred cover behind the header, 0-1. */
	head: number;
	/** The surface's alpha over the blurred cover behind the rows (and wherever text has no scrim of its own), 0-1. */
	shade: number;
};

/** The grey (sRGB 0-255) the brightest of a blurred cover is brought down to behind the rows. */
const SHADE_TARGET = 80;
/** The grey the brightest of a blurred cover is brought down to behind the header: plainly the brightest part of the page. */
export const HEAD_TARGET = 125;
/** The dark theme's surface, `--background` oklch(0.115 0 0), as a grey. */
const SURFACE = 7;

const toLinear = (v: number) => {
	const s = v / 255;
	return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
};

/** The grey (0-255) with a relative luminance. */
function greyOf(luminance: number): number {
	const s = luminance <= 0.0031308 ? 12.92 * luminance : 1.055 * luminance ** (1 / 2.4) - 0.055;
	return s * 255;
}

/** The surface's alpha bringing a grey down to `target`; none for a cover already darker. */
function alphaFor(grey: number, target: number): number {
	return Math.min(0.9, Math.max(0, (grey - target) / (grey - SURFACE)));
}

function levels(grey: number): Pick<CoverTones, "head" | "shade"> {
	return { head: alphaFor(grey, HEAD_TARGET), shade: alphaFor(grey, SHADE_TARGET) };
}

const tones = new SvelteMap<string, CoverTones>();
const started = new Set<string>();

/** The cover's tones in the current style; undefined until sampled (then reactive). */
export function coverTones(seed: string): CoverTones | undefined {
	if (covers.style === "gradient") {
		// Known without sampling; computed on the spot (no state written while deriving).
		const h = hash(seed || "untitled");
		const from: Oklch = { l: 0.66, c: 0.16, h: h % 360 };
		// `coverGradient`'s second colour: the same hue shift.
		const to: Oklch = { l: 0.48, c: 0.19, h: ((h % 360) + 24 + ((h >>> 9) % 44)) % 360 };
		return {
			colour: capped(from),
			light: lit(from),
			light2: lit(to),
			blur: coverGradient(seed),
			...levels(greyOf(0.66 ** 3)),
		};
	}
	const known = tones.get(seed);
	if (!known && !started.has(seed)) {
		started.add(seed);
		sample(seed).then((t) => tones.set(seed, t));
	}
	return known;
}

function capped(colour: Oklch): string {
	return oklchHex({ ...colour, l: Math.min(colour.l, COLOUR_CAP) });
}

/** The Hint glow's least OKLCH lightness: a dark cover's colour still reads as light, not shade (S43c). */
const LIGHT_FLOOR = 0.72;

/** The colour lifted to `LIGHT_FLOOR`, hex. Also the adaptive colour's lift (S45a, `adaptive.svelte.ts`). */
export function lit(colour: Oklch): string {
	return oklchHex({ ...colour, l: Math.max(colour.l, LIGHT_FLOOR) });
}

/** The second colour's hue, at least this far from the dominant one, degrees (three 20-degree bins). */
const SECOND_APART = 60;
/** The second colour's bin, at least this share of the dominant bin's weight: less is a speck, not a colour. */
const SECOND_SHARE = 0.15;

const SAMPLE = 48;
const BLUR = 64;
/** The blurred picture's mean OKLCH lightness once evened out. */
const PICTURE_L = 0.6;
/** How much of each pixel's distance from the mean lightness the evened-out picture keeps. */
const PICTURE_SPREAD = 0.45;

async function sample(seed: string): Promise<CoverTones> {
	const image = new Image();
	image.src = artworkUrl(seed);
	await image.decode();

	const canvas = document.createElement("canvas");
	canvas.width = canvas.height = SAMPLE;
	const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
	ctx.drawImage(image, 0, 0, SAMPLE, SAMPLE);
	const data = ctx.getImageData(0, 0, SAMPLE, SAMPLE).data;

	// Hue bins of 20 degrees, each summing OKLab and a weight of chroma.
	const bins = Array.from({ length: 18 }, () => ({ w: 0, l: 0, a: 0, b: 0 }));
	let sum = { l: 0, a: 0, b: 0 };
	for (let i = 0; i < data.length; i += 4) {
		const p = rgbToOklch(data[i], data[i + 1], data[i + 2]);
		const a = p.c * Math.cos((p.h * Math.PI) / 180);
		const b = p.c * Math.sin((p.h * Math.PI) / 180);
		sum = { l: sum.l + p.l, a: sum.a + a, b: sum.b + b };
		if (p.c < 0.04) continue;
		const bin = bins[Math.floor(p.h / 20) % 18];
		bin.w += p.c;
		bin.l += p.l * p.c;
		bin.a += a * p.c;
		bin.b += b * p.c;
	}
	const top = bins.reduce((best, bin) => (bin.w > best.w ? bin : best));
	const n = data.length / 4;
	const lab = top.w > 0 ? { l: top.l / top.w, a: top.a / top.w, b: top.b / top.w } : { l: sum.l / n, a: sum.a / n, b: sum.b / n };
	const toOklch = (p: { l: number; a: number; b: number }): Oklch => ({
		l: p.l,
		c: Math.hypot(p.a, p.b),
		h: ((Math.atan2(p.b, p.a) * 180) / Math.PI + 360) % 360,
	});
	const dominant = toOklch(lab);

	// The second colour: the strongest bin far enough round the wheel from the first.
	const topIndex = bins.indexOf(top);
	const apart = (i: number) => {
		const d = Math.abs(i - topIndex) * 20;
		return Math.min(d, 360 - d) >= SECOND_APART;
	};
	const second = bins
		.filter((bin, i) => apart(i) && bin.w >= top.w * SECOND_SHARE)
		.reduce<(typeof bins)[number] | null>((best, bin) => (!best || bin.w > best.w ? bin : best), null);
	const secondary = top.w > 0 && second ? toOklch({ l: second.l / second.w, a: second.a / second.w, b: second.b / second.w }) : null;

	const blurCanvas = document.createElement("canvas");
	blurCanvas.width = blurCanvas.height = BLUR;
	const blurCtx = blurCanvas.getContext("2d")!;
	blurCtx.filter = "blur(7px) saturate(1.2)";
	blurCtx.drawImage(image, -20, -20, BLUR + 40, BLUR + 40);

	const pixels = blurCtx.getImageData(0, 0, BLUR, BLUR);
	const blurred = pixels.data;
	const lch: Oklch[] = [];
	for (let i = 0; i < blurred.length; i += 4) lch.push(rgbToOklch(blurred[i], blurred[i + 1], blurred[i + 2]));
	const meanL = lch.reduce((s, p) => s + p.l, 0) / lch.length;
	const lums: number[] = [];
	lch.forEach((p, k) => {
		const [r, g, b] = oklchRgb({ ...p, l: PICTURE_L + (p.l - meanL) * PICTURE_SPREAD });
		blurred.set([r, g, b], k * 4);
		lums.push(0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b));
	});
	blurCtx.putImageData(pixels, 0, 0);
	lums.sort((a, b) => a - b);
	const bright = lums[Math.floor(lums.length * 0.98)];

	return {
		colour: capped(dominant),
		light: lit(dominant),
		light2: secondary ? lit(secondary) : lit(dominant),
		blur: `url("${blurCanvas.toDataURL()}") center / cover no-repeat`,
		...levels(greyOf(bright)),
	};
}
