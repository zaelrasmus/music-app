/**
 * Generated cover artwork for the lab's playlists (S36g). The app's covers
 * are real images (album art, a picked file); the lab's gradients
 * (`cover.ts`) are too smooth to judge a blurred-cover backdrop by: blurring
 * a gradient changes nothing, and two hues never test contrast. So each
 * playlist gets a picture drawn by code from its name, deterministic (the
 * same art on every load and in every place that draws it): big shapes, a
 * figure-ish silhouette or orbs, strong light against dark, a hue per seed.
 *
 * One seed is deliberately bright (`BRIGHT`): a pale yellow field, the
 * worst case for white text over its blur, so the backdrop's scrims are
 * proven on it rather than on the comfortable dark covers.
 *
 * The art is an inline SVG data URL (sharp at any size, no canvas needed to
 * draw it). Colours are worked out in OKLCH and written as sRGB hex, the
 * chroma reduced until the colour fits sRGB, so a canvas reading the image
 * back (the backdrop's sampling, `playlist/covers.svelte.ts`) sees the same
 * colours the SVG asked for. The OKLCH helpers are exported for that
 * sampling.
 */

import { hash } from "./cover";

/** The bright test case (S36c): its art is mostly a pale yellow field. */
const BRIGHT = new Set(["Sunday morning"]);

export type Oklch = { l: number; c: number; h: number };

function linearToSrgb(x: number): number {
	return x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055;
}

function srgbToLinear(x: number): number {
	return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
}

/** OKLCH to sRGB channels 0-1, unclamped (out of gamut when any is outside 0-1). */
function oklchToRgb({ l, c, h }: Oklch): [number, number, number] {
	const a = c * Math.cos((h * Math.PI) / 180);
	const b = c * Math.sin((h * Math.PI) / 180);
	const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
	return [
		linearToSrgb(4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_),
		linearToSrgb(-1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_),
		linearToSrgb(-0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_),
	];
}

/** sRGB channels 0-255 to OKLCH. */
export function rgbToOklch(r: number, g: number, b: number): Oklch {
	const lr = srgbToLinear(r / 255);
	const lg = srgbToLinear(g / 255);
	const lb = srgbToLinear(b / 255);
	const l_ = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
	const m_ = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
	const s_ = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);
	const L = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
	const A = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
	const B = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
	return { l: L, c: Math.hypot(A, B), h: ((Math.atan2(B, A) * 180) / Math.PI + 360) % 360 };
}

const inGamut = (rgb: number[]) => rgb.every((v) => v >= -0.0005 && v <= 1.0005);

/** The colour as sRGB channels 0-255; chroma reduced (lightness and hue kept) until it fits. */
export function oklchRgb(colour: Oklch): [number, number, number] {
	let lo = 0;
	let hi = colour.c;
	let rgb = oklchToRgb(colour);
	if (!inGamut(rgb)) {
		for (let i = 0; i < 18; i++) {
			const mid = (lo + hi) / 2;
			if (inGamut(oklchToRgb({ ...colour, c: mid }))) lo = mid;
			else hi = mid;
		}
		rgb = oklchToRgb({ ...colour, c: lo });
	}
	return rgb.map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255)) as [number, number, number];
}

/** The colour as sRGB hex; chroma reduced (lightness and hue kept) until it fits. */
export function oklchHex(colour: Oklch): string {
	return `#${oklchRgb(colour).map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

/** A small seeded generator (mulberry32): the art's every choice comes from the name. */
function random(seed: number): () => number {
	let s = seed >>> 0;
	return () => {
		s = (s + 0x6d2b79f5) >>> 0;
		let t = Math.imul(s ^ (s >>> 15), 1 | s);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
	};
}

const col = (l: number, c: number, h: number) => oklchHex({ l, c, h: ((h % 360) + 360) % 360 });

/** A head and shoulders, the figure-ish blob, centred at `x`, standing on the bottom edge. */
function figure(x: number, top: number, scale: number, fill: string): string {
	const head = 11 * scale;
	const cy = top + head;
	const shoulders = cy + head * 1.35;
	const w = 26 * scale;
	return (
		`<circle cx="${x}" cy="${cy}" r="${head}" fill="${fill}"/>` +
		`<path d="M${x - w} 100 C${x - w} ${shoulders + 6} ${x - w * 0.55} ${shoulders} ${x} ${shoulders} ` +
		`C${x + w * 0.55} ${shoulders} ${x + w} ${shoulders + 6} ${x + w} 100 Z" fill="${fill}"/>`
	);
}

/** The picture for a seed, as SVG markup on a 100 x 100 box. */
function draw(seed: string): string {
	const h = hash(seed || "untitled");
	const rnd = random(h);
	const hue = h % 360;
	const bright = BRIGHT.has(seed);
	const style = bright ? 0 : (h >>> 11) % 4;
	const parts: string[] = [];

	if (style === 0) {
		// Sun and figure: a field, a big sun, a ground line, someone standing in front.
		const sky = bright ? col(0.93, 0.16, 98) : col(0.3 + rnd() * 0.08, 0.1, hue);
		const sun = bright ? col(0.99, 0.04, 100) : col(0.86, 0.14, hue + 160 + rnd() * 40);
		const ground = bright ? col(0.85, 0.17, 88) : col(0.18, 0.06, hue + 20);
		const person = bright ? col(0.42, 0.11, 70) : col(0.1, 0.03, hue);
		const sx = 30 + rnd() * 40;
		parts.push(`<rect width="100" height="100" fill="${sky}"/>`);
		parts.push(`<circle cx="${sx}" cy="${34 + rnd() * 10}" r="${26 + rnd() * 10}" fill="${sun}"/>`);
		parts.push(`<path d="M0 ${72 + rnd() * 6} Q50 ${62 + rnd() * 8} 100 ${70 + rnd() * 6} L100 100 L0 100 Z" fill="${ground}"/>`);
		parts.push(figure(100 - sx + (rnd() - 0.5) * 20, 46 + rnd() * 6, 0.9 + rnd() * 0.25, person));
	} else if (style === 1) {
		// Orbs: three large overlapping circles in neighbouring hues on near-black.
		parts.push(`<rect width="100" height="100" fill="${col(0.14, 0.03, hue)}"/>`);
		for (let i = 0; i < 3; i++) {
			const fill = col(0.55 + i * 0.13, 0.17, hue + i * 38);
			parts.push(`<circle cx="${20 + rnd() * 60}" cy="${20 + rnd() * 60}" r="${22 + rnd() * 16}" fill="${fill}" fill-opacity="0.92"/>`);
		}
	} else if (style === 2) {
		// Rings: wide concentric arcs, light on a deep colour, off-centre.
		const ground = col(0.26, 0.12, hue);
		const ring = col(0.88, 0.1, hue + 180);
		const accent = col(0.66, 0.2, hue + 40);
		const cx = 25 + rnd() * 50;
		const cy = 60 + rnd() * 30;
		parts.push(`<rect width="100" height="100" fill="${ground}"/>`);
		for (let i = 4; i >= 1; i--) {
			parts.push(`<circle cx="${cx}" cy="${cy}" r="${i * 15}" fill="none" stroke="${i % 2 ? ring : accent}" stroke-width="7"/>`);
		}
		parts.push(`<circle cx="${cx}" cy="${cy}" r="8" fill="${ring}"/>`);
	} else {
		// Split: a diagonal cut between a light and a dark field, a disc on the seam, a figure in the dark half.
		const light = col(0.82, 0.13, hue + 60);
		const dark = col(0.2, 0.08, hue);
		const disc = col(0.62, 0.21, hue + 200);
		const a = 20 + rnd() * 30;
		const b = 50 + rnd() * 30;
		parts.push(`<rect width="100" height="100" fill="${dark}"/>`);
		parts.push(`<path d="M0 0 L100 0 L100 ${a} L0 ${b} Z" fill="${light}"/>`);
		parts.push(`<circle cx="${30 + rnd() * 40}" cy="${(a + b) / 2}" r="${14 + rnd() * 8}" fill="${disc}"/>`);
		parts.push(figure(70 + rnd() * 10, 58, 0.8, light));
	}

	return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice">${parts.join("")}</svg>`;
}

const urls = new Map<string, string>();

/** The seed's artwork as a data URL (an `<img>` source or `url()`), drawn once per seed. */
export function artworkUrl(seed: string): string {
	let url = urls.get(seed);
	if (!url) {
		url = `data:image/svg+xml,${encodeURIComponent(draw(seed))}`;
		urls.set(seed, url);
	}
	return url;
}

/** The seed's artwork as a CSS background (a tile's `background`). */
export function artworkBackground(seed: string): string {
	return `url("${artworkUrl(seed)}") center / cover no-repeat`;
}
