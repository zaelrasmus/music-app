import { hash } from "./cover";
import { CENTRES, equalizer } from "./equalizer.svelte";
import { player } from "./player.svelte";

/**
 * A fake audio analyser for visualizers. Nothing plays in the lab, so it
 * synthesises what an FFT of a song would look like: a tempo per track, kick on
 * every beat, snare on 2 and 4, hats on the eighths, a bass line and two
 * melody notes per bar, and louder and quieter phrases. It follows the fake
 * player: it seeks with it, and every level falls away when playback pauses.
 *
 * The real app has no such feed yet (the Rust engine exposes no spectrum or
 * samples); see REPLICATION.md, "Visualizer audio feed".
 *
 * Usage, once per animation frame (`onFrame` in screens/fullscreen/shared):
 *
 *   const f = analyser.sample();
 *   f.bins[i]   // 0..1, BINS log-spaced bands, low to high
 *   f.beat      // 1 on a kick, decays to 0 before the next
 *
 * The frame object is reused; copy what you keep.
 *
 * The fake equaliser bends the bands when it is on and not flat (S27a), so a
 * moved band shows in every spectrum drawn from this feed. Off or flat, the
 * step is skipped and the frame is exactly what it was before the EQ existed.
 */

export const BINS = 64;
export const WAVEFORM_SAMPLES = 512;

/**
 * Each band's place on the EQ's band axis (0 = the 31.5 Hz band, 9 = 16 kHz),
 * fractional between two bands. The bands are log-spaced from 20 Hz to
 * 20 kHz and the EQ's centres are one octave apart, so the place is the
 * octave distance from the first centre, clamped to the outer bands.
 */
const EQ_PLACE = Float32Array.from({ length: BINS }, (_, i) => Math.min(CENTRES.length - 1, Math.max(0, eqPlace(i))));

/** A band's centre in Hz: log-spaced from 20 Hz to 20 kHz. */
export function binHz(i: number): number {
	return 20 * Math.pow(1000, i / (BINS - 1));
}

/**
 * A band's place on the EQ's band axis, unclamped: octaves above the first
 * EQ centre (below 0 under 31.5 Hz, above 9 over 16 kHz). The panel's EQ
 * graph draws the feed on this axis, so a bar sits under the band that moves it.
 */
export function eqPlace(i: number): number {
	return Math.log2(binHz(i) / CENTRES[0]);
}

/** The EQ's gain at each band as an amplitude multiplier, from the two nearest centres. */
function eqMultipliers(gains: readonly number[], into: Float32Array) {
	for (let i = 0; i < BINS; i++) {
		const place = EQ_PLACE[i];
		const lo = Math.floor(place);
		const hi = Math.min(lo + 1, gains.length - 1);
		const db = gains[lo] + (gains[hi] - gains[lo]) * (place - lo);
		into[i] = Math.pow(10, db / 20);
	}
}

export type AnalyserFrame = {
	/** Smoothed band levels, 0..1, low to high frequency (log-spaced). */
	bins: Float32Array;
	/** One short window of the signal, -1..1, like an oscilloscope. */
	waveform: Float32Array;
	/** Averages of the low, middle and high bands, 0..1. */
	bass: number;
	mid: number;
	treble: number;
	/** Average of every band, 0..1. */
	energy: number;
	/** Channel levels, 0..1, for meters. */
	left: number;
	right: number;
	/** 1 on a kick, decaying to 0. */
	beat: number;
	/** Beats since the start of the track. */
	beatIndex: number;
	/** 0..1 through the current beat. */
	beatPhase: number;
	bpm: number;
	/** How loud the current phrase is, 0..1 (intro and outro are quiet). */
	intensity: number;
	/** Song time in seconds, smoother than the player's 250 ms tick. */
	time: number;
	/** 1 while playing, easing to 0 after a pause. Multiply motion by it. */
	active: number;
};

/** Deterministic 0..1 from two integers. */
function rand(a: number, b: number): number {
	let h = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35);
	h ^= h >>> 15;
	h = Math.imul(h, 0x2c1b3c6d);
	h ^= h >>> 12;
	return (h >>> 0) / 4294967296;
}

function gauss(x: number, centre: number, width: number): number {
	const d = (x - centre) / width;
	return Math.exp(-d * d);
}

/** Smooth wobble per band, cheap enough for 64 bands at 60 fps. */
function wobble(i: number, t: number): number {
	return 0.5 + 0.5 * Math.sin(i * 12.9898 + t * (1.7 + (i % 7) * 0.31)) * Math.sin(i * 4.1 + t * 0.9);
}

/** Ease `current` towards `target`: fast up, slow down, like a meter's ballistics. */
function ballistic(current: number, target: number, dt: number, up: number, down: number): number {
	const rate = target > current ? up : down;
	return current + (target - current) * Math.min(1, dt * rate);
}

class FakeAnalyser {
	readonly frame: AnalyserFrame = {
		bins: new Float32Array(BINS),
		waveform: new Float32Array(WAVEFORM_SAMPLES),
		bass: 0,
		mid: 0,
		treble: 0,
		energy: 0,
		left: 0,
		right: 0,
		beat: 0,
		beatIndex: 0,
		beatPhase: 0,
		bpm: 120,
		intensity: 0,
		time: 0,
		active: 0,
	};

	#lastNow = 0;
	#songTime = 0;
	#trackId: number | null = null;
	#seed = 0;
	#raw = new Float32Array(BINS);
	#eq = new Float32Array(BINS);

	/** Advance to `now` (ms, `performance.now()`) and return the frame. Idempotent within a frame. */
	sample(now: number = performance.now()): AnalyserFrame {
		const f = this.frame;
		if (now === this.#lastNow) return f;
		const dt = this.#lastNow === 0 ? 1 / 60 : Math.min((now - this.#lastNow) / 1000, 0.1);
		this.#lastNow = now;

		const track = player.track;
		if (player.trackId !== this.#trackId) {
			this.#trackId = player.trackId;
			this.#seed = track ? hash(`${track.artist}::${track.title}::beat`) : 0;
			this.#songTime = player.positionSecs;
		}

		// The player ticks every 250 ms; run a smooth clock and resync on a seek.
		if (player.playing) {
			this.#songTime += dt;
			if (Math.abs(this.#songTime - player.positionSecs) > 0.6) this.#songTime = player.positionSecs;
		} else {
			this.#songTime = player.positionSecs;
		}
		f.active = ballistic(f.active, player.playing && track ? 1 : 0, dt, 6, 1.6);

		const t = this.#songTime;
		const duration = track?.durationSecs ?? 1;
		const seed = this.#seed;
		const bpm = 76 + (seed % 72);
		const beatF = (t * bpm) / 60;
		const beatIndex = Math.floor(beatF);
		const phase = beatF - beatIndex;
		const beatInBar = beatIndex % 4;
		const bar = Math.floor(beatIndex / 4);

		// Phrase loudness: 16-beat phrases, a quiet intro and a fading outro.
		const phraseLevels = [0.55, 0.72, 1, 0.86];
		const phrase = Math.floor(beatIndex / 16);
		const level = phraseLevels[Math.floor(rand(phrase, seed) * phraseLevels.length)];
		const ramp = Math.min(1, t / 8) * Math.min(1, Math.max(0, (duration - t) / 10));
		const intensity = (0.3 + 0.7 * level) * (0.35 + 0.65 * ramp);

		const kickOn = intensity > 0.62 || beatInBar % 2 === 0;
		const kick = kickOn ? Math.exp(-phase * 7) : 0;
		const snare = beatInBar % 2 === 1 && intensity > 0.5 ? Math.exp(-phase * 9) : 0;
		const hat = Math.exp(-((beatF * 2) % 1) * 14) * 0.6;
		const bassX = 0.05 + 0.07 * rand(beatIndex, seed + 1);
		const noteA = 0.28 + 0.24 * rand(bar, seed + 2);
		const noteB = 0.42 + 0.22 * rand(bar, seed + 3);
		const tremolo = 0.75 + 0.25 * Math.sin(t * 5.3);

		const raw = this.#raw;
		// `audible`: on, not flat, and Compare not held (held, the feed is the flat one).
		const eq = equalizer.audible ? this.#eq : null;
		if (eq) eqMultipliers(equalizer.gains, eq);
		for (let i = 0; i < BINS; i++) {
			const x = i / (BINS - 1);
			let v = (0.5 - 0.32 * x) * intensity * (0.62 + 0.38 * wobble(i, t));
			v += kick * gauss(x, 0.04, 0.06) * 0.95;
			v += 0.6 * intensity * gauss(x, bassX, 0.03);
			v += snare * (0.42 * gauss(x, 0.46, 0.17) + 0.18 * wobble(i * 3, t * 4));
			v += hat * gauss(x, 0.86, 0.1) * 0.62 * intensity;
			v += 0.5 * intensity * tremolo * gauss(x, noteA, 0.025);
			v += 0.38 * intensity * tremolo * gauss(x, noteB, 0.022);
			if (eq) v *= eq[i];
			raw[i] = Math.min(1, Math.max(0, v)) * f.active;
		}

		let bass = 0;
		let mid = 0;
		let treble = 0;
		for (let i = 0; i < BINS; i++) {
			f.bins[i] = ballistic(f.bins[i], raw[i], dt, 32, 7);
			if (i < 9) bass += f.bins[i];
			else if (i < 37) mid += f.bins[i];
			else treble += f.bins[i];
		}
		f.bass = bass / 9;
		f.mid = mid / 28;
		f.treble = treble / (BINS - 37);
		f.energy = (bass + mid + treble) / BINS;

		const loud = Math.min(1, f.energy * 1.6 + kick * 0.25 * f.active);
		f.left = ballistic(f.left, loud * (0.92 + 0.08 * Math.sin(t * 0.7)), dt, 24, 3);
		f.right = ballistic(f.right, loud * (0.92 + 0.08 * Math.cos(t * 0.9)), dt, 24, 3);

		const mA = 1 + rand(bar, seed + 4);
		const mB = 1.5 + rand(bar, seed + 5);
		for (let s = 0; s < WAVEFORM_SAMPLES; s++) {
			const u = s / WAVEFORM_SAMPLES;
			let w = kick * 0.62 * Math.sin(2 * Math.PI * (u * 1.2 + t * 0.3));
			w += 0.32 * intensity * Math.sin(2 * Math.PI * (u * mA * 8 + t * 3));
			w += 0.22 * intensity * tremolo * Math.sin(2 * Math.PI * (u * mB * 14 + t * 5));
			w += snare * 0.24 * (wobble(s, t * 40) - 0.5) * 2;
			w += hat * 0.08 * Math.sin(s * 2.7 + t * 90);
			f.waveform[s] = Math.max(-1, Math.min(1, w)) * f.active;
		}

		f.beat = kick * f.active;
		f.beatIndex = beatIndex;
		f.beatPhase = phase;
		f.bpm = bpm;
		f.intensity = intensity * f.active;
		f.time = t;
		return f;
	}
}

export const analyser = new FakeAnalyser();
