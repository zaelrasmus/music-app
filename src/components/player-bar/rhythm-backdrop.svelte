<script lang="ts">
    import { adaptive } from "$lib/adaptive.svelte";
    import { fitCanvas, onFrame } from "$lib/fullscreen/motion.svelte";
    import { BINS } from "$lib/fullscreen/visualizer-feed";
    import { useRhythmFeed } from "./rhythm-feed.svelte";

    /**
     * The player bar's rhythm backdrop: soft spectrum bars rising from the
     * bar's bottom edge, behind everything, so the music's rhythm can be felt
     * without going fullscreen. Monochrome, low contrast, behind and never
     * beside, never behind text you read, settles on pause.
     *
     * - 48 bars across the bar's whole width, low to high, each the average of
     *   the feed's bands under it. Highs are lifted a little: the feed's
     *   treble is much quieter than its bass, and flat-lined right-hand bars
     *   read as a broken meter, not as a quiet song.
     * - The foreground colour, read from the theme on each frame so the light
     *   theme gets dark bars, at `strength` (9% Subtle, 16% Strong). With
     *   adaptive colour's Accents it is `--adaptive` instead, at
     *   `adaptive.backdropGain` times the alpha so the hue shows.
     * - Our own ballistics on top of the feed's: fast up, slower down, so it
     *   breathes with the beat instead of flickering with every band.
     * - At most 55% of the bar's height, and a vertical mask fades their tops
     *   out from a fifth of the height, so the bulk of the motion sits in the
     *   strip under the text.
     * - Never behind text you read: the bar marks its text blocks (title and
     *   artist, the times) with `data-rhythm-quiet`, and the bars are mostly
     *   erased in those columns, with soft sides. Measured from the page, so
     *   it follows every layout and size without a table per layout.
     * - No drawing while the document is hidden, nor once everything has
     *   settled flat after a pause.
     *
     * The caller mounts it only when Rhythm is on and the system allows
     * motion, as the bar's first child. It sits at `-z-10` inside the bar,
     * which is its own stacking context, so the bars paint under every control.
     */

    let { strength }: { strength: number } = $props();

    const BARS = 48;
    /** The tallest a bar may get, as a share of the bar's height. */
    const MAX = 0.55;
    const GAP = 3;
    const RADIUS = 4;
    /** How much of the bars is erased behind text, and the soft edge either side, px. */
    const QUIET = 0.8;
    const FEATHER = 16;

    const feed = useRhythmFeed();
    let canvas = $state<HTMLCanvasElement | null>(null);
    const level = new Float32Array(BARS);
    /** True once a flat frame is on the canvas, so a paused bar stops redrawing. */
    let flat = false;

    onFrame((now, dt) => {
        if (!canvas || document.hidden) return;

        const f = feed.sample(now);
        let loudest = 0;
        for (let i = 0; i < BARS; i++) {
            const from = Math.floor((i * BINS) / BARS);
            const to = Math.max(from + 1, Math.floor(((i + 1) * BINS) / BARS));
            let sum = 0;
            for (let b = from; b < to; b++) sum += f.bins[b] ?? 0;
            const x = i / (BARS - 1);
            const target = Math.min(1, (sum / (to - from)) * (1 + 1.4 * x)) * f.active;
            level[i] += (target - level[i]) * Math.min(1, dt * (target > level[i] ? 18 : 4));
            loudest = Math.max(loudest, level[i]);
        }
        if (loudest < 0.002 && flat) return;

        const fit = fitCanvas(canvas);
        if (!fit) return;
        const { ctx, width, height } = fit;
        ctx.clearRect(0, 0, width, height);
        flat = loudest < 0.002;
        if (flat) return;

        const style = getComputedStyle(canvas);
        const accent = adaptive.accents && style.getPropertyValue("--adaptive").trim();
        ctx.fillStyle = accent || style.getPropertyValue("--foreground").trim() || "white";
        ctx.globalAlpha = accent ? strength * adaptive.backdropGain : strength;
        const slot = width / BARS;
        const bar = Math.max(1, slot - GAP);
        const top = height * MAX;
        ctx.beginPath();
        for (let i = 0; i < BARS; i++) {
            const h = level[i] * top;
            if (h < 0.5) continue;
            // Rounded tops only; the foot runs into the bar's bottom edge.
            const r = Math.min(RADIUS, h, bar / 2);
            ctx.roundRect(i * slot + GAP / 2, height - h, bar, h, [r, r, 0, 0]);
        }
        ctx.fill();

        ctx.globalCompositeOperation = "destination-out";
        const origin = canvas.getBoundingClientRect();
        for (const el of canvas.parentElement?.querySelectorAll("[data-rhythm-quiet]") ?? []) {
            const r = el.getBoundingClientRect();
            if (r.width === 0) continue;
            const left = r.left - origin.left - FEATHER;
            const right = r.right - origin.left + FEATHER;
            const fade = ctx.createLinearGradient(left, 0, right, 0);
            const edge = Math.min(0.5, FEATHER / (right - left));
            fade.addColorStop(0, "rgba(0,0,0,0)");
            fade.addColorStop(edge, "black");
            fade.addColorStop(1 - edge, "black");
            fade.addColorStop(1, "rgba(0,0,0,0)");
            ctx.globalAlpha = QUIET;
            ctx.fillStyle = fade;
            ctx.fillRect(left, 0, right - left, height);
        }
        ctx.globalCompositeOperation = "source-over";
        ctx.globalAlpha = 1;
    });
</script>

<canvas
    bind:this={canvas}
    class="pointer-events-none absolute inset-0 -z-10 h-full w-full [mask-image:linear-gradient(to_top,black_0%,black_20%,transparent_58%)]"
    aria-hidden="true"
></canvas>
