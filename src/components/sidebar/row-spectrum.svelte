<script lang="ts">
    import { adaptive } from "$lib/adaptive.svelte";
    import { fitCanvas, onFrame } from "$lib/fullscreen/motion.svelte";
    import { BINS } from "$lib/fullscreen/visualizer-feed";
    import { useRhythmFeed } from "$components/player-bar/rhythm-feed.svelte";

    /**
     * Soft spectrum bars behind the playing source's sidebar row (refresh
     * S26): the player bar's rhythm language in the row's rounded box.
     * Ported from the design lab's `rhythm/RhythmBars.svelte` with the
     * sidebar row's values.
     *
     * - Monochrome: the foreground read from the theme on each frame, at
     *   `strength` (6% Subtle, 11% Strong, as the caller says from the
     *   player bar's Rhythm). With adaptive colour's Accents it is
     *   `--adaptive`, at `adaptive.backdropGain` times the alpha so the hue
     *   shows.
     * - One bar per 11 px of the measured width, at least 4, so the rail's
     *   40px square gets fewer bars rather than thinner ones. Each bar
     *   averages the feed's bands under it, highs lifted (the feed's treble is
     *   far quieter than its bass).
     * - Fast up, slower down, times the feed's `active`: flat on pause, and no
     *   redrawing once flat.
     * - At most 60% of the row's height, rising from its bottom edge; a
     *   vertical mask in the player bar's proportions fades their tops.
     * - Never behind text you read: every `[data-rhythm-quiet]` inside
     *   `quiet` erases the bars in its column, with soft sides. Measured from
     *   the words, not the box, and only what this canvas shows, so a label
     *   clipped away by the rail clears nothing.
     * - No drawing while the window is hidden.
     *
     * The caller mounts it only while it is shown, Rhythm is on and the
     * system allows motion, inside a stacking context at `-z-10`; the feed is
     * held only while it is mounted and the music plays.
     */

    let { strength, quiet }: { strength: number; quiet: HTMLElement | null } = $props();

    const PITCH = 11;
    const MIN_BARS = 4;
    const MAX = 0.6;
    const GAP = 3;
    const RADIUS = 4;
    /** How much of the bars is erased behind text, and the soft edge either side, px. */
    const QUIET = 0.8;
    const FEATHER = 16;
    /** The player bar's mask (solid to 20%, clear at 58% for a 55% max) scaled to `MAX`. */
    const MASK = `linear-gradient(to top, black 0%, black ${Math.round(MAX * 36)}%, transparent ${Math.round(MAX * 105)}%)`;

    const feed = useRhythmFeed();
    let canvas = $state<HTMLCanvasElement | null>(null);
    /** Sized when the bar count is known; reallocated when the width changes it. */
    let level = new Float32Array(0);
    /** True once a flat frame is on the canvas, so a paused row stops redrawing. */
    let flat = false;
    const range = typeof document === "undefined" ? null : document.createRange();

    onFrame((now, dt) => {
        if (!canvas || document.hidden) return;

        const bars = Math.max(MIN_BARS, Math.round(canvas.clientWidth / PITCH));
        if (level.length !== bars) {
            // A resize changes the count; the old levels no longer line up, start low.
            level = new Float32Array(bars);
            flat = false;
        }

        const f = feed.sample(now);
        let loudest = 0;
        for (let i = 0; i < bars; i++) {
            const from = Math.floor((i * BINS) / bars);
            const to = Math.max(from + 1, Math.floor(((i + 1) * BINS) / bars));
            let sum = 0;
            for (let b = from; b < to; b++) sum += f.bins[b] ?? 0;
            const x = bars > 1 ? i / (bars - 1) : 0;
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
        const step = width / bars;
        const bar = Math.max(1, step - GAP);
        const top = height * MAX;
        ctx.beginPath();
        for (let i = 0; i < bars; i++) {
            const h = level[i] * top;
            if (h < 0.5) continue;
            // Rounded tops only; the foot runs into the row's bottom edge.
            const r = Math.min(RADIUS, h, bar / 2);
            ctx.roundRect(i * step + GAP / 2, height - h, bar, h, [r, r, 0, 0]);
        }
        ctx.fill();

        ctx.globalCompositeOperation = "destination-out";
        const origin = canvas.getBoundingClientRect();
        for (const el of (quiet ?? canvas.parentElement)?.querySelectorAll("[data-rhythm-quiet]") ?? []) {
            const box = el.getBoundingClientRect();
            if (box.width === 0) continue;
            // The words, not the box: a truncated label's text runs past it, so take the overlap.
            range?.selectNodeContents(el);
            const text = range?.getBoundingClientRect();
            const textLeft = text && text.width > 0 ? Math.max(box.left, text.left) : box.left;
            const textRight = text && text.width > 0 ? Math.min(box.right, text.right) : box.right;
            // Only what is visible on this canvas; a label clipped away clears nothing.
            const seenLeft = Math.max(textLeft, origin.left);
            const seenRight = Math.min(textRight, origin.right);
            if (seenRight <= seenLeft) continue;
            const left = seenLeft - origin.left - FEATHER;
            const right = seenRight - origin.left + FEATHER;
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
    class="pointer-events-none absolute inset-0 h-full w-full"
    style:mask-image={MASK}
    aria-hidden="true"
></canvas>
