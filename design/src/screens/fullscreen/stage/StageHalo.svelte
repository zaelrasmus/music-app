<script lang="ts">
	import { analyser, BINS, type AnalyserFrame } from "../../../data/analyser";
	import type { Palette } from "../../../data/palette";
	import { fitCanvas, onFrame, reducedMotion } from "../shared/motion.svelte";

	/**
	 * Visualizer "Halo", one canvas over the backdrop:
	 * - a soft glow ring around the disc that swells with the energy and
	 *   blooms on each kick;
	 * - 96 radial bars, 48 per side mirrored left / right, lows at the top
	 *   (the kick is a crown), coloured `vivid` at the top to `vivid2` at the
	 *   bottom with a blurred copy under them for bloom;
	 * - shock rings that leave the disc on strong kicks;
	 * - a "horizon" along the bottom edge: two filled waves from the low and
	 *   low-mid bins with a glowing crest, and a few motes rising off it.
	 * Everything is multiplied by `frame.active`, so a pause lets it sink to a
	 * calm ring of short ticks and a flat horizon instead of freezing.
	 * Reduced motion: no shock rings, no motes, no bloom flash; bars and
	 * horizon follow slow-smoothed levels, so the music still shows.
	 */
	interface Props {
		/** The disc's box; the ring is drawn around it, wherever it is. */
		disc: HTMLElement | null;
		palette: Palette;
	}

	let { disc, palette }: Props = $props();

	let canvas = $state<HTMLCanvasElement | null>(null);

	const SIDE = 48;
	const heights = new Float32Array(SIDE);
	const horizonA = new Float32Array(72);
	const horizonB = new Float32Array(72);

	type Shock = { age: number; strength: number };
	const shocks: Shock[] = [];
	let lastKick = -1;
	let bloom = 0;
	let flow = 0;

	type Mote = { x: number; y: number; vy: number; sway: number; size: number; life: number; age: number };
	const motes: Mote[] = [];

	/** A bin by fractional index, linearly interpolated. */
	function bin(f: AnalyserFrame, at: number): number {
		const i = Math.max(0, Math.min(BINS - 1, at));
		const lo = Math.floor(i);
		const hi = Math.min(BINS - 1, lo + 1);
		return f.bins[lo] + (f.bins[hi] - f.bins[lo]) * (i - lo);
	}

	function spawn(width: number, height: number, anywhere: boolean): Mote {
		const life = 5 + Math.random() * 6;
		return {
			x: Math.random() * width,
			y: height - Math.random() * height * (anywhere ? 0.5 : 0.08),
			vy: 10 + Math.random() * 26,
			sway: Math.random() * Math.PI * 2,
			size: 0.6 + Math.random() * 1.6,
			life,
			age: anywhere ? Math.random() * life : 0,
		};
	}

	/** A smooth closed-bottom wave through `values` (0..1) along the bottom edge. */
	function horizonPath(values: Float32Array, width: number, height: number, lift: number, wobble: number, shift: number) {
		const path = new Path2D();
		const n = values.length;
		const step = width / (n - 1);
		const y = (j: number) =>
			height - lift * (0.1 + 0.9 * values[j]) - Math.sin(j * 0.32 + shift) * wobble - Math.sin(j * 0.11 - shift * 0.6) * wobble * 0.8;
		path.moveTo(-2, height + 2);
		path.lineTo(-2, y(0));
		for (let j = 0; j < n - 1; j++) {
			const x0 = j * step;
			const x1 = (j + 1) * step;
			path.quadraticCurveTo(x0, y(j), (x0 + x1) / 2, (y(j) + y(j + 1)) / 2);
		}
		path.lineTo(width + 2, y(n - 1));
		path.lineTo(width + 2, height + 2);
		path.closePath();
		return path;
	}

	function crestPath(values: Float32Array, width: number, height: number, lift: number, wobble: number, shift: number) {
		const path = new Path2D();
		const n = values.length;
		const step = width / (n - 1);
		const y = (j: number) =>
			height - lift * (0.1 + 0.9 * values[j]) - Math.sin(j * 0.32 + shift) * wobble - Math.sin(j * 0.11 - shift * 0.6) * wobble * 0.8;
		path.moveTo(-2, y(0));
		for (let j = 0; j < n - 1; j++) {
			const x0 = j * step;
			const x1 = (j + 1) * step;
			path.quadraticCurveTo(x0, y(j), (x0 + x1) / 2, (y(j) + y(j + 1)) / 2);
		}
		path.lineTo(width + 2, y(n - 1));
		return path;
	}

	onFrame((now, dt) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width, height } = fit;
		const f = analyser.sample(now);
		const still = reducedMotion.current;
		ctx.clearRect(0, 0, width, height);

		// Smoothing: meter-like when moving, slow and calm when motion is reduced.
		const up = still ? 2.4 : 22;
		const down = still ? 1.6 : 9;

		// ---- Horizon levels: lows in the middle, falling off to the edges.
		const n = horizonA.length;
		for (let j = 0; j < n; j++) {
			const u = j / (n - 1);
			const d = Math.abs(u - 0.5) * 2;
			const window = 1 - 0.55 * d * d;
			const a = Math.min(1, bin(f, 1 + d * 14) * 1.25) * window;
			const b = Math.min(1, bin(f, 6 + (1 - d) * 18) * 1.4) * (0.6 + 0.4 * window);
			horizonA[j] += (a - horizonA[j]) * Math.min(1, dt * (a > horizonA[j] ? up * 0.6 : down * 0.6));
			horizonB[j] += (b - horizonB[j]) * Math.min(1, dt * (b > horizonB[j] ? up * 0.5 : down * 0.5));
		}
		flow += dt * (still ? 0.15 : 0.55 + f.energy * 0.9) * f.active;

		// ---- Disc geometry, read every frame so the ring follows the glide.
		let cx = width / 2;
		let cy = height * 0.42;
		let r = Math.min(width, height) * 0.2;
		if (disc) {
			const box = canvas.getBoundingClientRect();
			const rect = disc.getBoundingClientRect();
			if (rect.width > 0 && box.width > 0) {
				// The shell's enter transition scales the window; work in canvas pixels.
				const k = width / box.width;
				cx = (rect.left + rect.width / 2 - box.left) * k;
				cy = (rect.top + rect.height / 2 - box.top) * k;
				r = (rect.width / 2) * k;
			}
		}

		// ---- Kick detection for the bloom and the shock rings.
		const kicked = f.beatIndex !== lastKick && f.beat > 0.55 && f.active > 0.5;
		if (f.beatIndex !== lastKick && f.beat > 0.55) lastKick = f.beatIndex;
		if (kicked && !still) {
			shocks.push({ age: 0, strength: Math.min(1, f.beat * (0.55 + f.intensity * 0.6)) });
			if (shocks.length > 5) shocks.shift();
		}
		const bloomTarget = still ? f.energy * 0.6 : f.beat * 0.85 + f.energy * 0.5;
		bloom += (bloomTarget - bloom) * Math.min(1, dt * (still ? 1.5 : bloomTarget > bloom ? 30 : 5));

		const gap = Math.max(8, r * 0.06);
		const inner = r + gap;
		const reach = r * 0.34;

		// ---- Horizon, drawn first: the ring and the disc sit in front of it.
		const lift = height * 0.12;
		const wobble = height * 0.008 * (0.4 + f.energy) * (0.3 + 0.7 * f.active);
		const back = horizonPath(horizonB, width, height, lift * 0.85, wobble * 1.3, flow * 1.4 + 1.7);
		const front = horizonPath(horizonA, width, height, lift, wobble, flow);
		const fillB = ctx.createLinearGradient(0, height - lift * 1.1, 0, height);
		fillB.addColorStop(0, palette.vivid2Alpha(0.16));
		fillB.addColorStop(1, palette.vivid2Alpha(0.02));
		const fillA = ctx.createLinearGradient(0, height - lift * 1.1, 0, height);
		fillA.addColorStop(0, palette.vividAlpha(0.3));
		fillA.addColorStop(0.55, palette.vividAlpha(0.12));
		fillA.addColorStop(1, palette.vividAlpha(0.05));
		ctx.save();
		ctx.globalCompositeOperation = "lighter";
		ctx.fillStyle = fillB;
		ctx.fill(back);
		ctx.fillStyle = fillA;
		ctx.fill(front);
		const crest = crestPath(horizonA, width, height, lift, wobble, flow);
		ctx.lineJoin = "round";
		ctx.filter = "blur(10px)";
		ctx.strokeStyle = palette.vividAlpha(0.55);
		ctx.lineWidth = 6;
		ctx.stroke(crest);
		ctx.filter = "none";
		ctx.strokeStyle = palette.vividAlpha(0.6);
		ctx.lineWidth = 1.4;
		ctx.stroke(crest);
		// The glow pooling along the very bottom edge, brighter with the bass.
		const pool = ctx.createLinearGradient(0, height - lift * 0.9, 0, height);
		pool.addColorStop(0, palette.vividAlpha(0));
		pool.addColorStop(1, palette.vividAlpha(0.1 + 0.22 * Math.min(1, f.bass * 1.3)));
		ctx.fillStyle = pool;
		ctx.fillRect(0, height - lift * 0.9, width, lift * 0.9);
		ctx.restore();

		// ---- Motes rising off the horizon.
		if (!still) {
			const want = Math.round(70 * Math.min(1, width / 1400));
			while (motes.length < want) motes.push(spawn(width, height, true));
			ctx.save();
			ctx.globalCompositeOperation = "lighter";
			for (let i = 0; i < motes.length; i++) {
				const m = motes[i];
				const speed = (0.35 + f.energy * 1.8) * f.active;
				m.age += dt * (0.25 + 0.75 * f.active);
				m.y -= m.vy * dt * speed;
				m.sway += dt * 0.8 * f.active;
				if (m.age > m.life || m.y < height * 0.35 || m.x > width) {
					motes[i] = spawn(width, height, false);
					continue;
				}
				const lifeFade = Math.sin((m.age / m.life) * Math.PI);
				const alpha = lifeFade * (0.15 + 0.5 * f.active) * (0.6 + bloom * 0.6);
				ctx.fillStyle = i % 3 === 0 ? palette.vivid2Alpha(alpha) : palette.vividAlpha(alpha);
				ctx.beginPath();
				ctx.arc(m.x + Math.sin(m.sway) * 6, m.y, m.size, 0, Math.PI * 2);
				ctx.fill();
			}
			ctx.restore();
		} else if (motes.length > 0) {
			motes.length = 0;
		}

		// ---- Glow ring.
		ctx.save();
		ctx.globalCompositeOperation = "lighter";
		const glow = ctx.createRadialGradient(cx, cy, r * 0.92, cx, cy, inner + reach * 1.9);
		const g = 0.16 + 0.34 * Math.min(1, bloom);
		glow.addColorStop(0, palette.vividAlpha(0));
		glow.addColorStop(0.1, palette.vividAlpha(g));
		glow.addColorStop(0.42, palette.vivid2Alpha(g * 0.35));
		glow.addColorStop(1, palette.vivid2Alpha(0));
		ctx.fillStyle = glow;
		ctx.beginPath();
		ctx.arc(cx, cy, inner + reach * 1.9, 0, Math.PI * 2);
		ctx.fill();
		ctx.restore();

		// ---- Bars.
		const path = new Path2D();
		for (let i = 0; i < SIDE; i++) {
			const t = i / (SIDE - 1);
			// Upper bins carry less energy: lift them so the ring stays round.
			const target = Math.min(1, Math.pow(bin(f, 0.5 + t * 46), 1.45) * (1.1 + t * 0.9));
			const rate = target > heights[i] ? up : down;
			heights[i] += (target - heights[i]) * Math.min(1, dt * rate);
			const length = reach * (0.06 + 0.94 * heights[i]) * (still ? 0.8 : 1);
			const a = ((i + 0.5) / SIDE) * Math.PI;
			const sx = Math.sin(a);
			const sy = -Math.cos(a);
			path.moveTo(cx + sx * inner, cy + sy * inner);
			path.lineTo(cx + sx * (inner + length), cy + sy * (inner + length));
			path.moveTo(cx - sx * inner, cy + sy * inner);
			path.lineTo(cx - sx * (inner + length), cy + sy * (inner + length));
		}
		const colours = ctx.createConicGradient(-Math.PI / 2, cx, cy);
		colours.addColorStop(0, palette.vivid);
		colours.addColorStop(0.5, palette.vivid2);
		colours.addColorStop(1, palette.vivid);
		const barWidth = Math.max(2, ((Math.PI * 2 * inner) / (SIDE * 2)) * 0.42);
		ctx.save();
		ctx.lineCap = "round";
		ctx.strokeStyle = colours;
		ctx.globalCompositeOperation = "lighter";
		ctx.filter = `blur(${Math.round(barWidth * 1.6)}px)`;
		ctx.globalAlpha = 0.45 + 0.4 * Math.min(1, bloom);
		ctx.lineWidth = barWidth * 2.4;
		ctx.stroke(path);
		ctx.filter = "none";
		ctx.globalAlpha = 0.95;
		ctx.lineWidth = barWidth;
		ctx.stroke(path);
		ctx.restore();

		// A hairline track the bars stand on.
		ctx.save();
		ctx.strokeStyle = palette.vividAlpha(0.22 + 0.2 * Math.min(1, bloom));
		ctx.lineWidth = 1;
		ctx.beginPath();
		ctx.arc(cx, cy, inner - barWidth, 0, Math.PI * 2);
		ctx.stroke();
		ctx.restore();

		// ---- Shock rings on strong kicks.
		ctx.save();
		ctx.globalCompositeOperation = "lighter";
		for (let i = shocks.length - 1; i >= 0; i--) {
			const s = shocks[i];
			s.age += dt;
			const life = 1.1;
			if (s.age > life || still) {
				shocks.splice(i, 1);
				continue;
			}
			const k = s.age / life;
			const ease = 1 - Math.pow(1 - k, 3);
			const radius = inner + reach * 0.3 + ease * reach * 2.2;
			ctx.strokeStyle = palette.vividAlpha((1 - k) * (1 - k) * 0.42 * s.strength);
			ctx.lineWidth = 1 + (1 - k) * 3;
			ctx.beginPath();
			ctx.arc(cx, cy, radius, 0, Math.PI * 2);
			ctx.stroke();
		}
		ctx.restore();
	});
</script>

<canvas bind:this={canvas} class="pointer-events-none absolute inset-0 size-full" aria-hidden="true"></canvas>
