import { SvelteMap, SvelteSet } from "svelte/reactivity";
import { hash } from "../../../data/cover";
import type { Palette } from "../../../data/palette";
import type { Track } from "../../../data/tracks";

/**
 * Local state and helpers for direction 03 "Studio". Nothing here is shared
 * with the other directions; the shell's data has no likes, no lyric offset
 * and no technical metadata, so this file fakes them for the lab.
 */

/** Hearted track ids. Local to the lab: the fake library has no likes. */
export const liked = new SvelteSet<number>();

/**
 * Lyric offset per track id, in ms. The app stores `offsetMs` per track with
 * the LRC sign: positive means the lyrics run late and are pulled earlier,
 * so a line's audio time is `atMs - offsetMs` (`src/lib/lyrics.svelte.ts`).
 */
export const lyricOffsets = new SvelteMap<number, number>();
export const OFFSET_STEP_MS = 100;
export const OFFSET_LIMIT_MS = 10_000;

export function nudgeOffset(trackId: number, direction: -1 | 1) {
	const next = (lyricOffsets.get(trackId) ?? 0) + direction * OFFSET_STEP_MS;
	lyricOffsets.set(trackId, Math.max(-OFFSET_LIMIT_MS, Math.min(OFFSET_LIMIT_MS, next)));
}

/** "+0.2 s", "0.0 s", "−0.3 s" (a real minus sign). */
export function formatOffset(ms: number): string {
	const secs = Math.abs(ms) / 1000;
	if (ms === 0) return "0.0 s";
	return `${ms > 0 ? "+" : "\u2212"}${secs.toFixed(1)} s`;
}

/** The sheet's gutter stamp: "m:ss.xx" (hundredths, like an LRC tag). */
export function formatStamp(ms: number): string {
	const total = Math.max(0, Math.round(ms / 10));
	const hundredths = total % 100;
	const secs = Math.floor(total / 100);
	return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}.${String(hundredths).padStart(2, "0")}`;
}

/** "1:15 AM": the queue's start column and the "Ends at" line. */
export function formatClock(date: Date): string {
	return date.toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" });
}

/** "1.2 kHz", "250 Hz". */
export function formatHz(hz: number): string {
	return hz >= 1000 ? `${(hz / 1000).toFixed(hz >= 10_000 ? 0 : 1)} kHz` : `${Math.round(hz)} Hz`;
}

export type TechSpecs = {
	codec: string;
	/** "44.1 kHz / 16-bit", or a bit rate for lossy files. */
	detail: string;
	lufs: number;
};

const FORMATS: { codec: string; detail: string }[] = [
	{ codec: "FLAC", detail: "44.1 kHz / 16-bit" },
	{ codec: "FLAC", detail: "44.1 kHz / 16-bit" },
	{ codec: "FLAC", detail: "48 kHz / 24-bit" },
	{ codec: "FLAC", detail: "96 kHz / 24-bit" },
	{ codec: "ALAC", detail: "44.1 kHz / 16-bit" },
	{ codec: "MP3", detail: "320 kbps" },
	{ codec: "AAC", detail: "256 kbps" },
	{ codec: "Opus", detail: "160 kbps" },
];

/**
 * Format and integrated loudness, fake but stable per track. The real app
 * reads the format from the file; loudness needs an analysis pass (the
 * library has no LUFS today): see REPLICATION-NOTES.md.
 */
export function techSpecs(track: Track): TechSpecs {
	const h = hash(`${track.artist}::${track.title}::tech`);
	const format = FORMATS[h % FORMATS.length];
	return { ...format, lufs: -(5.2 + ((h >>> 8) % 90) / 10) };
}

/** Deterministic 0..1 from two integers (same mixer as `data/analyser.ts`). */
function rand(a: number, b: number): number {
	let h = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35);
	h ^= h >>> 15;
	h = Math.imul(h, 0x2c1b3c6d);
	h ^= h >>> 12;
	return (h >>> 0) / 4294967296;
}

/**
 * A track's overview waveform, `count` peaks from 0 to 1. Deterministic, and
 * built from the fake analyser's own song form (its tempo, 16-beat phrases,
 * quiet intro and fading outro), so the loud stretches of the seek bar are
 * where the visualizer is loud. The real app computes it from the decoded
 * file once and caches it.
 */
export function waveformPeaks(track: Track, count: number): Float32Array {
	const seed = hash(`${track.artist}::${track.title}::beat`);
	const bpm = 76 + (seed % 72);
	const duration = track.durationSecs;
	const levels = [0.55, 0.72, 1, 0.86];
	const peaks = new Float32Array(count);
	for (let i = 0; i < count; i++) {
		const t = ((i + 0.5) / count) * duration;
		const beat = (t * bpm) / 60;
		const phrase = Math.floor(beat / 16);
		const level = levels[Math.floor(rand(phrase, seed) * levels.length)];
		const ramp = Math.min(1, t / 8) * Math.min(1, Math.max(0, (duration - t) / 10));
		const intensity = (0.3 + 0.7 * level) * (0.35 + 0.65 * ramp);
		// Texture at an eighth-note grid, so neighbouring bars differ like a real overview.
		const grain = 0.55 + 0.45 * rand(Math.floor(beat * 2), seed + 9);
		peaks[i] = Math.min(1, intensity * grain * 1.08);
	}
	return peaks;
}

/** Hz at position `x` (0..1) of the analyser's log-spaced bands: 20 Hz to 20 kHz. */
export function hzAt(x: number): number {
	return 20 * Math.pow(1000, x);
}

/** Position 0..1 of `hz` on the same log axis. */
export function xOfHz(hz: number): number {
	return Math.log(hz / 20) / Math.log(1000);
}

/** The analyser's 0..1 level as dBFS (floored at -60). */
export function toDb(level: number): number {
	return level <= 0.001 ? -60 : Math.max(-60, 20 * Math.log10(level));
}

/**
 * A 256-entry RGBA colour map from the cover palette (silence to peak), for
 * the spectrogram. The canvas converts the oklch stops to sRGB for us.
 */
export function paletteRamp(palette: Palette): Uint8ClampedArray {
	const canvas = document.createElement("canvas");
	canvas.width = 256;
	canvas.height = 1;
	const ctx = canvas.getContext("2d", { willReadFrequently: true });
	const out = new Uint8ClampedArray(256 * 4);
	if (!ctx) return out;
	const g = ctx.createLinearGradient(0, 0, 256, 0);
	g.addColorStop(0, `oklch(0.16 0.04 ${palette.hue})`);
	g.addColorStop(0.28, palette.mid);
	g.addColorStop(0.55, palette.vivid);
	g.addColorStop(0.8, palette.vivid2);
	g.addColorStop(1, `oklch(0.96 0.04 ${palette.hue2})`);
	ctx.fillStyle = g;
	ctx.fillRect(0, 0, 256, 1);
	out.set(ctx.getImageData(0, 0, 256, 1).data);
	// Fade the quiet end to transparent so the panel shows through silence.
	for (let i = 0; i < 256; i++) out[i * 4 + 3] = Math.min(255, Math.round((i / 256) * 4 * 255));
	return out;
}
