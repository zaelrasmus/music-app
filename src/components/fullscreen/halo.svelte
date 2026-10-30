<script lang="ts">
    import type { VisualizerFrame } from "$lib/api/visualizer";
    import { fitCanvas, onFrame, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { oklch, oklchParts, type Palette } from "$lib/fullscreen/palette";
    import type { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";

    /**
     * The visualizer's canvas, along the bottom edge of the window (the
     * cover's glowing border is the hero's):
     * - Full-width translucent vertical bars from the spectrum, lows on the
     *   left, coloured across the width from `vivid` through `vivid2` to
     *   `vivid3`, each with a slightly brighter top edge.
     * - A smooth line wave over the bar tops: a curve through the bar heights,
     *   smoothed across neighbours and over time so it rides the bars without
     *   jittering, a little above them. It is the one glowing thing here: a
     *   few wide, faint strokes under a bright thin one (no blur, no shadow,
     *   no additive blending), with a faint fill below it and a fainter echo
     *   line above.
     *
     * Fed by the core's analysis (`VisualizerFeed`). A pause, a stalled feed
     * or one that never started all read as silence, so the bars sink to
     * short resting blocks and the wave flattens instead of freezing. Reduced
     * motion: slow-smoothed levels, shorter bars and no drift in the wave, so
     * the music still shows, calmly.
     */
    interface Props {
        palette: Palette;
        feed: VisualizerFeed;
    }

    let { palette, feed }: Props = $props();

    let canvas = $state<HTMLCanvasElement | null>(null);

    const MAX_BARS = 64;
    const heights = new Float32Array(MAX_BARS);
    const crest = new Float32Array(MAX_BARS);
    let flow = 0;

    const stops = $derived([palette.vivid, palette.vivid2, palette.vivid3].map(oklchParts));

    /** A gradient across the width through the palette's three colours, at one alpha. */
    function across(ctx: CanvasRenderingContext2D, width: number, alpha: number): CanvasGradient {
        const gradient = ctx.createLinearGradient(0, 0, width, 0);
        stops.forEach((stop, k) => gradient.addColorStop(k / (stops.length - 1), oklch(stop, alpha)));
        return gradient;
    }

    /** A bin by fractional index, linearly interpolated. */
    function bin(f: VisualizerFrame, at: number): number {
        const last = f.bins.length - 1;
        const i = Math.max(0, Math.min(last, at));
        const lo = Math.floor(i);
        const hi = Math.min(last, lo + 1);
        const v = f.bins[lo] + (f.bins[hi] - f.bins[lo]) * (i - lo);
        return Number.isFinite(v) ? Math.max(0, Math.min(1, v)) : 0;
    }

    /** An open curve through the points (`xs`, `ys`), from the left edge to the right edge. */
    function curve(xs: number[], ys: number[], width: number): Path2D {
        const path = new Path2D();
        const n = xs.length;
        path.moveTo(-2, ys[0]);
        path.lineTo(xs[0], ys[0]);
        for (let j = 0; j < n - 1; j++) {
            path.quadraticCurveTo(xs[j], ys[j], (xs[j] + xs[j + 1]) / 2, (ys[j] + ys[j + 1]) / 2);
        }
        path.quadraticCurveTo(xs[n - 1], ys[n - 1], width + 2, ys[n - 1]);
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
        const up = still ? 2.4 : 20;
        const down = still ? 1.6 : 8;

        // ---- Bars: about one per 38px, the full width.
        const count = Math.max(20, Math.min(MAX_BARS, Math.round(width / 38)));
        const slot = width / count;
        const gap = Math.max(3, slot * 0.14);
        const zone = Math.min(220, Math.max(96, height * 0.2)) * (still ? 0.8 : 1);
        const rest = 0.08;
        for (let i = 0; i < count; i++) {
            const t = i / (count - 1);
            // Upper bins carry less energy: lift them so the row stays level.
            const target = Math.min(1, Math.pow(bin(f, 0.5 + t * 50), 1.3) * (1 + t * 0.9));
            heights[i] += (target - heights[i]) * Math.min(1, dt * (target > heights[i] ? up : down));
        }
        const top = (h: number) => height - zone * (rest + (1 - rest) * h);

        ctx.fillStyle = across(ctx, width, 0.17);
        for (let i = 0; i < count; i++) {
            const y = top(heights[i]);
            ctx.fillRect(i * slot + gap / 2, y, slot - gap, height - y);
        }
        ctx.fillStyle = across(ctx, width, 0.38);
        for (let i = 0; i < count; i++) {
            ctx.fillRect(i * slot + gap / 2, top(heights[i]), slot - gap, 2);
        }

        // ---- The wave: through the bar heights, smoothed across neighbours and in time.
        for (let i = 0; i < count; i++) {
            const left = heights[Math.max(0, i - 1)];
            const right = heights[Math.min(count - 1, i + 1)];
            const target = (left + 2 * heights[i] + right) / 4;
            crest[i] += (target - crest[i]) * Math.min(1, dt * (still ? 1.6 : 7));
        }
        flow += dt * (still ? 0 : 0.6 + energy * 0.9) * active;
        const wobble = still ? 0 : zone * 0.035 * (0.4 + energy) * active;
        const lift = zone * 0.14;
        const xs: number[] = [];
        const ys: number[] = [];
        const echo: number[] = [];
        for (let i = 0; i < count; i++) {
            xs.push((i + 0.5) * slot);
            const y = top(crest[i]) - lift;
            ys.push(y - Math.sin(i * 0.45 + flow) * wobble);
            echo.push(y - zone * 0.12 - Math.sin(i * 0.3 - flow * 0.7) * wobble * 1.4);
        }
        const line = curve(xs, ys, width);

        // A faint fill below the line, fading to nothing at the bottom.
        const under = new Path2D(line);
        under.lineTo(width + 2, height + 2);
        under.lineTo(-2, height + 2);
        under.closePath();
        const fill = ctx.createLinearGradient(0, height - zone * 1.2, 0, height);
        fill.addColorStop(0, palette.vividAlpha(0.08));
        fill.addColorStop(1, palette.vividAlpha(0));
        ctx.fillStyle = fill;
        ctx.fill(under);

        ctx.lineCap = "round";
        ctx.lineJoin = "round";
        // The echo: one faint line above.
        ctx.strokeStyle = across(ctx, width, 0.22);
        ctx.lineWidth = 1.5;
        ctx.stroke(curve(xs, echo, width));
        // The glow: wide faint strokes, then the bright line.
        for (const [lineWidth, alpha] of [
            [14, 0.06],
            [8, 0.12],
            [4, 0.24],
            [2, 0.95],
        ]) {
            ctx.strokeStyle = across(ctx, width, alpha);
            ctx.lineWidth = lineWidth;
            ctx.stroke(line);
        }
    });
</script>

<canvas bind:this={canvas} class="pointer-events-none absolute inset-0 size-full" aria-hidden="true"></canvas>
