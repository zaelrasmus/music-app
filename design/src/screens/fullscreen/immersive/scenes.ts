import type { AnalyserFrame } from "../../../data/analyser";
import { BINS } from "../../../data/analyser";
import type { Palette } from "../../../data/palette";

/**
 * The visualizer's three generative scenes, as plain canvas painters. Each
 * keeps its own state between frames and draws one frame per call, in CSS
 * pixels on a transparent canvas (the blurred cover shows through).
 *
 * Shared rules:
 * - Motion is scaled by `f.active`: paused, everything eases down to a slow
 *   idle drift and the music-driven parts settle, never a frozen frame.
 * - `still` (reduced motion): no camera motion, no flying particles, no
 *   flashes; a calm version whose levels still follow the music.
 */

export type SceneInput = {
	ctx: CanvasRenderingContext2D;
	width: number;
	height: number;
	f: AnalyserFrame;
	palette: Palette;
	dt: number;
	still: boolean;
};

export interface ScenePainter {
	draw(input: SceneInput): void;
}

/** Average of bins `from` to `to` (exclusive). */
function band(bins: Float32Array, from: number, to: number): number {
	let sum = 0;
	for (let i = from; i < to; i++) sum += bins[i];
	return sum / Math.max(1, to - from);
}

/** Deterministic 0..1 from an integer. */
function rand(i: number): number {
	const x = Math.sin(i * 127.1 + 311.7) * 43758.5453;
	return x - Math.floor(x);
}

/** A soft round sprite: a white-hot centre, the colour, then transparent. `alpha` makes the colour at an opacity. */
function sprite(alpha: (a: number) => string, size = 64): HTMLCanvasElement {
	const c = document.createElement("canvas");
	c.width = c.height = size;
	const g = c.getContext("2d")!;
	const r = size / 2;
	const grad = g.createRadialGradient(r, r, 0, r, r, r);
	grad.addColorStop(0, "rgb(255 255 255 / 1)");
	grad.addColorStop(0.12, alpha(1));
	grad.addColorStop(0.45, alpha(0.25));
	grad.addColorStop(1, alpha(0));
	g.fillStyle = grad;
	g.fillRect(0, 0, size, size);
	return c;
}

/* ------------------------------------------------------------------ */
/* Aurora: layered flowing ribbons.                                     */
/* ------------------------------------------------------------------ */

const RIBBONS = 5;
const STARS = 110;
/** The curtains are painted at this fraction of the size, then scaled up: the upscale is the blur. */
const LOW = 0.25;

export class Aurora implements ScenePainter {
	#t = 0;
	#lift = 0;
	#levels = new Float32Array(RIBBONS);
	#buffer = document.createElement("canvas");

	draw({ ctx, width: w, height: h, f, palette, dt, still }: SceneInput) {
		// The clock never stops: paused, the ribbons drift at a fifth of the speed.
		this.#t += dt * (still ? 0.12 : 0.2 + 0.8 * f.active);
		const t = this.#t;
		// Each beat lifts the curtains a little; none with reduced motion.
		this.#lift = Math.max(f.beat * (still ? 0 : 1), this.#lift - dt * 2.2);

		ctx.clearRect(0, 0, w, h);

		// Stars, faint, in the upper sky; they twinkle with the highs.
		for (let s = 0; s < STARS; s++) {
			const x = rand(s) * w;
			const y = rand(s + 500) * h * 0.6;
			const tw = still ? 0.5 : 0.5 + 0.5 * Math.sin(t * (1 + rand(s + 900) * 3) + s);
			const a = (0.1 + 0.4 * tw * (0.4 + f.treble)) * (0.3 + 0.7 * rand(s + 1300));
			ctx.fillStyle = `rgb(255 255 255 / ${a})`;
			const size = 0.6 + rand(s + 1700) * 1.3;
			ctx.fillRect(x, y, size, size);
		}

		// Curtains on a small buffer.
		const bw = Math.max(1, Math.round(w * LOW));
		const bh = Math.max(1, Math.round(h * LOW));
		if (this.#buffer.width !== bw || this.#buffer.height !== bh) {
			this.#buffer.width = bw;
			this.#buffer.height = bh;
		}
		const b = this.#buffer.getContext("2d")!;
		b.setTransform(LOW, 0, 0, LOW, 0, 0);
		b.clearRect(0, 0, w, h);
		b.globalCompositeOperation = "lighter";

		const per = Math.floor(BINS / RIBBONS);
		const step = Math.max(8, w / 120);
		const hems: { xs: number[]; ys: number[]; level: number; colour: (a: number) => string; phase: number }[] = [];
		for (let i = 0; i < RIBBONS; i++) {
			// Ribbon 0 is the bass, lowest and widest; higher bands hang above it.
			const target = band(f.bins, i * per, (i + 1) * per + 4);
			this.#levels[i] += (target - this.#levels[i]) * Math.min(1, dt * (still ? 1.5 : 6));
			const level = this.#levels[i];

			const base = h * (0.6 - i * 0.075) - this.#lift * h * (0.03 + i * 0.006);
			const amp = h * (0.06 + 0.13 * level);
			const curtain = h * (0.2 + 0.26 * level);
			const speed = 0.3 + i * 0.11;
			const phase = i * 1.7;
			const colour = i % 2 === 0 ? palette.vividAlpha : palette.vivid2Alpha;
			const strength = 0.22 + 0.5 * level + 0.18 * this.#lift;

			const xs: number[] = [];
			const ys: number[] = [];
			for (let x = -step; x <= w + step; x += step) {
				const u = x / w;
				xs.push(x);
				ys.push(
					base +
						amp *
							(Math.sin(u * 2.4 + t * speed + phase) * 0.62 +
								Math.sin(u * 5.9 - t * speed * 1.3 + phase * 2) * 0.28 +
								Math.sin(u * 11.3 + t * speed * 2) * 0.1),
				);
			}

			// The curtain, bright at its hem and gone at the top.
			const grad = b.createLinearGradient(0, base + amp, 0, base - amp - curtain);
			grad.addColorStop(0, colour(0));
			grad.addColorStop(0.1, colour(strength));
			grad.addColorStop(0.4, colour(strength * 0.4));
			grad.addColorStop(1, colour(0));
			b.beginPath();
			b.moveTo(xs[0], ys[0] + 10);
			for (let k = 1; k < xs.length; k++) b.lineTo(xs[k], ys[k] + 10);
			for (let k = xs.length - 1; k >= 0; k--) b.lineTo(xs[k], ys[k] - curtain);
			b.closePath();
			b.fillStyle = grad;
			b.fill();
			hems.push({ xs, ys, level, colour, phase });
		}

		// Rays: thin vertical gaps cut through the curtains, drifting slowly.
		b.globalCompositeOperation = "destination-out";
		const cols = Math.ceil(bw / 2);
		for (let c = 0; c < cols; c++) {
			const u = c / cols;
			const r =
				0.5 +
				0.25 * Math.sin(u * 23 + t * 0.21) +
				0.15 * Math.sin(u * 61 - t * 0.33 + 1.3) +
				0.1 * Math.sin(u * 151 + t * 0.47 + 2.1);
			b.fillStyle = `rgb(0 0 0 / ${0.55 * r * r})`;
			b.fillRect((c * 2) / LOW, 0, 2 / LOW, h);
		}
		b.globalCompositeOperation = "source-over";

		ctx.globalCompositeOperation = "lighter";
		ctx.imageSmoothingEnabled = true;
		ctx.imageSmoothingQuality = "high";
		ctx.drawImage(this.#buffer, 0, 0, w, h);

		// Still water below: the curtains mirrored, squashed and dim, under a faint horizon line.
		const water = h * 0.68;
		ctx.save();
		ctx.beginPath();
		ctx.rect(0, water, w, h - water);
		ctx.clip();
		ctx.globalAlpha = 0.2;
		ctx.translate(0, water);
		ctx.scale(1, -0.55);
		ctx.translate(0, -water);
		ctx.drawImage(this.#buffer, 0, 0, w, h);
		ctx.restore();
		const line = ctx.createLinearGradient(0, 0, w, 0);
		line.addColorStop(0, palette.vividAlpha(0));
		line.addColorStop(0.5, palette.vividAlpha(0.18 + 0.2 * f.bass));
		line.addColorStop(1, palette.vividAlpha(0));
		ctx.fillStyle = line;
		ctx.fillRect(0, water, w, 1);

		// The hems, crisp, fading in and out along their length.
		for (const hem of hems) {
			const fadeAlong = ctx.createLinearGradient(0, 0, w, 0);
			for (let k = 0; k <= 6; k++) {
				const u = k / 6;
				const a = (0.5 + 0.5 * Math.sin(u * 5 + this.#t * 0.5 + hem.phase)) * (0.12 + 0.45 * hem.level);
				fadeAlong.addColorStop(u, hem.colour(a));
			}
			ctx.beginPath();
			ctx.moveTo(hem.xs[0], hem.ys[0]);
			for (let k = 1; k < hem.xs.length; k++) ctx.lineTo(hem.xs[k], hem.ys[k]);
			ctx.lineJoin = "round";
			ctx.strokeStyle = fadeAlong;
			ctx.lineWidth = 1.5;
			ctx.stroke();
		}

		// A horizon glow under the curtains, swelling with the bass.
		const horizon = h * 0.7;
		const glow = ctx.createRadialGradient(w / 2, horizon, 0, w / 2, horizon, w * 0.6);
		glow.addColorStop(0, palette.vividAlpha(0.08 + 0.18 * f.bass + 0.08 * this.#lift));
		glow.addColorStop(1, palette.vividAlpha(0));
		ctx.fillStyle = glow;
		ctx.fillRect(0, horizon - h * 0.3, w, h * 0.6);
		ctx.globalCompositeOperation = "source-over";
	}
}

/* ------------------------------------------------------------------ */
/* Nebula: several hundred particles in a slow vortex.                  */
/* ------------------------------------------------------------------ */

/** Faint clouds that give the vortex its body. */
const DUST = 14;

type Particle = { arm: number; r: number; a: number; z: number; tone: number; bin: number; glow: number };

export class Nebula implements ScenePainter {
	#particles: Particle[] = [];
	#spin = 0;
	#burst = 0;
	#lastBeat = -1;
	#tilt = 0;
	#sprites: HTMLCanvasElement[] = [];
	#spriteKey = "";
	#levels = new Float32Array(BINS);

	constructor(count = 720) {
		for (let i = 0; i < count; i++) {
			// Three arms, thickened by jitter; a dense core and a sparse halo.
			const r = Math.pow(rand(i * 3 + 1), 0.7);
			const jitter = (rand(i * 3 + 2) - 0.5) * (0.5 + r * 0.9);
			this.#particles.push({
				arm: i % 3,
				r,
				a: (i % 3) * ((Math.PI * 2) / 3) + jitter,
				z: rand(i * 7 + 5),
				tone: rand(i * 11 + 3) < 0.12 ? 2 : rand(i * 13) < 0.5 ? 0 : 1,
				bin: Math.floor(Math.min(r, 0.999) * BINS),
				glow: rand(i * 17 + 9),
			});
		}
	}

	#ensureSprites(palette: Palette) {
		const key = `${palette.vivid}|${palette.vivid2}`;
		if (key === this.#spriteKey) return;
		this.#spriteKey = key;
		this.#sprites = [sprite(palette.vividAlpha), sprite(palette.vivid2Alpha), sprite((a) => `oklch(0.97 0.02 90 / ${a})`)];
	}

	draw({ ctx, width: w, height: h, f, palette, dt, still }: SceneInput) {
		this.#ensureSprites(palette);
		const cx = w / 2;
		const cy = h * 0.46;
		const maxR = Math.min(w, h) * 0.62;

		if (still) {
			ctx.clearRect(0, 0, w, h);
		} else {
			// Trails: fade the last frame instead of clearing it.
			ctx.globalCompositeOperation = "destination-out";
			ctx.fillStyle = `rgb(0 0 0 / ${0.16 + 0.1 * (1 - f.active)})`;
			ctx.fillRect(0, 0, w, h);
		}

		if (!still) {
			// Speed and glow from the energy; a burst outward on each kick.
			this.#spin += dt * (0.05 + (0.18 + 0.9 * f.energy) * f.active);
			this.#tilt += dt * 0.05;
			// A kick on this beat (`beat` is exactly 0 on beats without one).
			if (f.beatIndex !== this.#lastBeat && f.beat > 0.01) this.#burst = Math.min(1, this.#burst + 0.5 + 0.5 * f.intensity);
			this.#burst = Math.max(0, this.#burst - dt * 2.6);
		}
		this.#lastBeat = f.beatIndex;
		for (let i = 0; i < BINS; i++) this.#levels[i] += (f.bins[i] - this.#levels[i]) * Math.min(1, dt * 3);

		// The core: a soft light that swells with the bass.
		ctx.globalCompositeOperation = "lighter";
		const coreR = maxR * (0.32 + 0.22 * f.bass + 0.1 * this.#burst);
		const core = ctx.createRadialGradient(cx, cy, 0, cx, cy, coreR);
		core.addColorStop(0, palette.vividAlpha(still ? 0.06 + 0.1 * f.energy : 0.05 + 0.08 * f.energy));
		core.addColorStop(1, palette.vividAlpha(0));
		ctx.fillStyle = core;
		ctx.fillRect(cx - coreR, cy - coreR, coreR * 2, coreR * 2);

		// Tilted disc; its tilt drifts slowly (camera motion: off with reduced motion).
		const squash = still ? 0.5 : 0.5 + 0.08 * Math.sin(this.#tilt);
		const roll = still ? -0.25 : -0.25 + 0.12 * Math.sin(this.#tilt * 0.7);
		const cosR = Math.cos(roll);
		const sinR = Math.sin(roll);

		// Dust: a few huge, faint clouds along the arms, turning with them.
		const dustAlpha = (still ? 0.05 : 0.018) * (0.5 + f.energy);
		for (let d = 0; d < DUST; d++) {
			const r = 0.18 + 0.6 * rand(d + 40);
			const angle = (d % 3) * ((Math.PI * 2) / 3) + this.#spin * (1.25 - 0.55 * r) + r * 2.6 + (rand(d + 80) - 0.5) * 0.6;
			const lx = Math.cos(angle) * r * maxR;
			const ly = Math.sin(angle) * r * maxR * squash;
			const size = maxR * (0.22 + 0.2 * rand(d + 120));
			ctx.globalAlpha = dustAlpha;
			ctx.drawImage(this.#sprites[d % 2], cx + lx * cosR - ly * sinR - size, cy + lx * sinR + ly * cosR - size, size * 2, size * 2);
		}

		for (const p of this.#particles) {
			// Inner particles turn faster: the arms wind gently.
			const turn = this.#spin * (1.25 - 0.55 * p.r);
			const radius = p.r * maxR * (1 + this.#burst * 0.18 * (0.4 + p.z));
			const angle = p.a + turn + p.r * 2.6;
			const lx = Math.cos(angle) * radius;
			const ly = Math.sin(angle) * radius * squash;
			const x = cx + lx * cosR - ly * sinR;
			const y = cy + lx * sinR + ly * cosR;

			const level = this.#levels[p.bin];
			const bright = still
				? 0.15 + 0.85 * level
				: (0.4 + 0.9 * f.energy + 0.6 * this.#burst) * (0.45 + 0.55 * p.glow) * (0.6 + 0.7 * level);
			const size = (1.5 + p.z * 5.5) * (1 + 0.6 * level + 0.4 * this.#burst) * (p.tone === 2 ? 0.8 : 1);
			ctx.globalAlpha = Math.min(1, bright * (0.45 + 0.55 * p.z));
			ctx.drawImage(this.#sprites[p.tone], x - size, y - size, size * 2, size * 2);
		}
		ctx.globalAlpha = 1;
		ctx.globalCompositeOperation = "source-over";
	}
}

/* ------------------------------------------------------------------ */
/* Pulse: rings from the centre on each kick.                           */
/* ------------------------------------------------------------------ */

type Ring = { age: number; strength: number; tone: number };

/** Seconds a ring lives. */
const RING_LIFE = 2.4;

export class Pulse implements ScenePainter {
	#rings: Ring[] = [];
	#lastBeat = -1;
	#count = 0;
	#levels = new Float32Array(BINS);
	#t = 0;
	/** The cover's bump, 0..1; the view scales the cover with it. */
	bump = 0;
	/** The cover's radius in CSS px, set by the view. */
	coverRadius = 120;

	draw({ ctx, width: w, height: h, f, palette, dt, still }: SceneInput) {
		const cx = w / 2;
		const cy = h * 0.46;
		const cr = this.coverRadius;
		const reach = Math.hypot(w, h) * 0.55;
		this.#t += dt * (0.15 + 0.85 * f.active);
		for (let i = 0; i < BINS; i++) this.#levels[i] += (f.bins[i] - this.#levels[i]) * Math.min(1, dt * (still ? 3 : 14));

		ctx.clearRect(0, 0, w, h);
		ctx.globalCompositeOperation = "lighter";

		// The glow behind the cover, with the bass.
		const glowR = cr * (1.9 + 0.9 * f.bass);
		const glow = ctx.createRadialGradient(cx, cy, cr * 0.8, cx, cy, glowR);
		glow.addColorStop(0, palette.vividAlpha(0.18 + 0.3 * f.bass));
		glow.addColorStop(1, palette.vividAlpha(0));
		ctx.fillStyle = glow;
		ctx.beginPath();
		ctx.arc(cx, cy, glowR, 0, Math.PI * 2);
		ctx.fill();

		if (still) {
			// Calm: four fixed rings, each lit by its band; nothing expands.
			this.bump = 0;
			for (let k = 0; k < 4; k++) {
				const level = band(this.#levels, k * 16, k * 16 + 16);
				const r = cr + 34 + k * Math.min(w, h) * 0.075;
				ctx.strokeStyle = (k % 2 ? palette.vivid2Alpha : palette.vividAlpha)(0.12 + 0.6 * level);
				ctx.lineWidth = 1.5 + 5 * level;
				ctx.beginPath();
				ctx.arc(cx, cy, r, 0, Math.PI * 2);
				ctx.stroke();
			}
		} else {
			// A new ring on every kick.
			// A kick on this beat (`beat` is exactly 0 on beats without one).
			if (f.beatIndex !== this.#lastBeat && f.beat > 0.01) {
				this.#rings.push({ age: 0, strength: Math.min(1, 0.45 + f.intensity * 0.7), tone: this.#count++ % 2 });
			}
			this.bump = Math.max(f.beat, this.bump - dt * 3);

			for (const ring of this.#rings) ring.age += dt;
			this.#rings = this.#rings.filter((ring) => ring.age < RING_LIFE);
			for (const ring of this.#rings) {
				const u = ring.age / RING_LIFE;
				// Fast out of the cover, slowing as it spreads.
				const r = cr + (reach - cr) * (1 - Math.pow(1 - u, 2.2));
				const fadeOut = Math.pow(1 - u, 1.6) * ring.strength;
				const colour = ring.tone === 0 ? palette.vividAlpha : palette.vivid2Alpha;
				ctx.strokeStyle = colour(0.16 * fadeOut);
				ctx.lineWidth = 26 * (1 - u) + 6;
				ctx.beginPath();
				ctx.arc(cx, cy, r, 0, Math.PI * 2);
				ctx.stroke();
				ctx.strokeStyle = colour(0.85 * fadeOut);
				ctx.lineWidth = 1 + 3 * (1 - u);
				ctx.stroke();
			}
		}
		this.#lastBeat = f.beatIndex;

		// The spectrum as a ring of dots hugging the cover, mirrored left and right.
		const dots = 48;
		for (let k = 0; k < dots; k++) {
			const bin = Math.floor((k / dots) * (BINS * 0.8));
			const level = this.#levels[bin];
			for (const side of [-1, 1]) {
				const angle = -Math.PI / 2 + side * ((k + 0.5) / dots) * Math.PI;
				const spin = still ? 0 : this.#t * 0.05;
				const out = cr + 14 + level * Math.min(w, h) * 0.07;
				const x = cx + Math.cos(angle + spin) * out;
				const y = cy + Math.sin(angle + spin) * out;
				ctx.fillStyle = (k % 2 ? palette.vivid2Alpha : palette.vividAlpha)(0.35 + 0.65 * level);
				ctx.beginPath();
				ctx.arc(x, y, 1.6 + 2.2 * level, 0, Math.PI * 2);
				ctx.fill();
			}
		}
		ctx.globalCompositeOperation = "source-over";
	}
}
