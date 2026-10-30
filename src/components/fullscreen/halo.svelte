<script lang="ts">
    import type { VisualizerFrame } from "$lib/api/visualizer";
    import { fitCanvas, onFrame, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import type { Palette } from "$lib/fullscreen/palette";
    import type { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";

    /**
     * Visualizer "Halo", simplified: one canvas over the backdrop, plain
     * fills and strokes only (no blur, no shadow, no additive blending).
     * - 96 solid round-cap bars around the cover, 48 per side mirrored left /
     *   right, lows at the top (the kick is a crown). Each bar has one solid
     *   colour, stepped from `vivid` at the top to `vivid2` at the bottom;
     *   they stand on a faint hairline circle.
     * - One faint filled wave along the bottom edge from the low bins, lows in
     *   the middle, falling off to the edges. The core sends no waveform, so
     *   the wave is drawn from the spectrum's low end.
     *
     * Fed by the core's analysis (`VisualizerFeed`). A pause, a stalled feed
     * or one that never started all read as silence, so the bars sink to
     * short resting ticks and the wave flattens instead of freezing. Reduced
     * motion: slow-smoothed levels and shorter bars, so the music still
     * shows, calmly.
     *
     * Ported from the design lab (`design/src/screens/fullscreen/mix/MixHalo.svelte`).
     */
    interface Props {
        /** The cover's box; the bars are drawn around it, wherever it is. */
        disc: HTMLElement | null;
        palette: Palette;
        feed: VisualizerFeed;
    }

    let { disc, palette, feed }: Props = $props();

    let canvas = $state<HTMLCanvasElement | null>(null);

    const SIDE = 48;
    const heights = new Float32Array(SIDE);
    const wave = new Float32Array(64);
    let flow = 0;

    /** `oklch(L C H)` as numbers; the palette's colours are written this way. */
    function oklchParts(colour: string): [number, number, number] {
        const m = colour.match(/oklch\(\s*([\d.]+)\s+([\d.]+)\s+([\d.]+)/);
        return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : [0.74, 0.14, 0];
    }

    /** One colour per bar, top to bottom: `vivid` to `vivid2` by the short way round the hue circle. */
    const barColours = $derived.by(() => {
        const [l1, c1, h1] = oklchParts(palette.vivid);
        const [l2, c2, h2] = oklchParts(palette.vivid2);
        const dh = ((h2 - h1 + 540) % 360) - 180;
        return Array.from({ length: SIDE }, (_, i) => {
            const t = i / (SIDE - 1);
            return `oklch(${(l1 + (l2 - l1) * t).toFixed(3)} ${(c1 + (c2 - c1) * t).toFixed(3)} ${((h1 + dh * t + 360) % 360).toFixed(1)})`;
        });
    });

    /** A bin by fractional index, linearly interpolated. */
    function bin(f: VisualizerFrame, at: number): number {
        const last = f.bins.length - 1;
        const i = Math.max(0, Math.min(last, at));
        const lo = Math.floor(i);
        const hi = Math.min(last, lo + 1);
        const v = f.bins[lo] + (f.bins[hi] - f.bins[lo]) * (i - lo);
        return Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0;
    }

    /** A smooth closed wave through `values` (0..1) along the bottom edge. */
    function wavePath(values: Float32Array, width: number, height: number, lift: number, wobble: number, shift: number) {
        const path = new Path2D();
        const n = values.length;
        const step = width / (n - 1);
        const y = (j: number) =>
            height -
            lift * (0.1 + 0.9 * values[j]) -
            Math.sin(j * 0.32 + shift) * wobble -
            Math.sin(j * 0.11 - shift * 0.6) * wobble * 0.8;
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

    onFrame((now, dt) => {
        if (!canvas) return;
        const fit = fitCanvas(canvas);
        if (!fit) return;
        const { ctx, width, height } = fit;
        const f = feed.sample(now);
        const active = Math.max(0, Math.min(1, f.active || 0));
        const energy = Math.max(0, Math.min(1, f.energy || 0));
        const still = reducedMotion.current;
        ctx.clearRect(0, 0, width, height);

        // Smoothing: meter-like when moving, slow and calm when motion is reduced.
        const up = still ? 2.4 : 22;
        const down = still ? 1.6 : 9;

        // ---- Cover geometry, read every frame so the bars follow the glide.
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

        // ---- The wave, drawn first: the bars and the cover sit in front of it.
        const n = wave.length;
        for (let j = 0; j < n; j++) {
            const d = Math.abs(j / (n - 1) - 0.5) * 2;
            const target = Math.min(1, bin(f, 1 + d * 14) * 1.25) * (1 - 0.55 * d * d);
            wave[j] += (target - wave[j]) * Math.min(1, dt * (target > wave[j] ? up : down) * 0.6);
        }
        flow += dt * (still ? 0.15 : 0.5 + energy * 0.8) * active;
        const lift = height * 0.11;
        const wobble = height * 0.007 * (0.4 + energy) * (0.3 + 0.7 * active);
        const fill = ctx.createLinearGradient(0, height - lift, 0, height);
        fill.addColorStop(0, palette.vividAlpha(0.14));
        fill.addColorStop(1, palette.vividAlpha(0.04));
        ctx.fillStyle = fill;
        ctx.fill(wavePath(wave, width, height, lift, wobble, flow));

        // ---- Bars.
        const gap = Math.max(8, r * 0.06);
        const inner = r + gap;
        const reach = r * 0.34;
        const barWidth = Math.max(2, ((Math.PI * 2 * inner) / (SIDE * 2)) * 0.42);

        // The hairline the bars stand on.
        ctx.strokeStyle = palette.vividAlpha(0.2);
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.arc(cx, cy, inner - barWidth, 0, Math.PI * 2);
        ctx.stroke();

        ctx.lineCap = "round";
        ctx.lineWidth = barWidth;
        for (let i = 0; i < SIDE; i++) {
            const t = i / (SIDE - 1);
            // Upper bins carry less energy: lift them so the ring stays round.
            const target = Math.min(1, Math.pow(bin(f, 0.5 + t * 46), 1.45) * (1.1 + t * 0.9));
            heights[i] += (target - heights[i]) * Math.min(1, dt * (target > heights[i] ? up : down));
            const length = reach * (0.06 + 0.94 * heights[i]) * (still ? 0.8 : 1);
            const a = ((i + 0.5) / SIDE) * Math.PI;
            const sx = Math.sin(a);
            const sy = -Math.cos(a);
            ctx.strokeStyle = barColours[i];
            ctx.beginPath();
            ctx.moveTo(cx + sx * inner, cy + sy * inner);
            ctx.lineTo(cx + sx * (inner + length), cy + sy * (inner + length));
            ctx.moveTo(cx - sx * inner, cy + sy * inner);
            ctx.lineTo(cx - sx * (inner + length), cy + sy * (inner + length));
            ctx.stroke();
        }
    });
</script>

<canvas bind:this={canvas} class="pointer-events-none absolute inset-0 size-full" aria-hidden="true"></canvas>
