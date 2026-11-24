<script lang="ts">
    import { adaptive } from "$lib/adaptive.svelte";
    import type { RhythmLook } from "$lib/player-bar.svelte";
    import { fitCanvas, onFrame } from "$lib/fullscreen/motion.svelte";
    import { BINS } from "$lib/fullscreen/visualizer-feed";
    import { useRhythmFeed } from "./rhythm-feed.svelte";

    /**
     * The player bar's rhythm backdrop: wide square columns rising from the
     * bar's bottom edge, across its whole width and behind everything, the
     * text included, so the music's rhythm can be felt without going
     * fullscreen. Settles on pause.
     *
     * - About one column every `look.pitch` px, low to high, each the average
     *   of the feed's bands under it. Highs are lifted a little: the feed's
     *   treble is much quieter than its bass, and flat-lined right-hand
     *   columns read as a broken meter, not as a quiet song.
     * - Each column a dim body (`look.fill`) under a lit cap (`look.capAlpha`,
     *   `look.cap` px) that replaces the body's top pixels rather than adding
     *   to them. Square, edges snapped to device pixels, at most
     *   `look.height` of the bar's height. Nothing is masked or erased: the
     *   bar lifts its muted text and its empty tracks instead, to keep them
     *   legible over a column.
     * - With adaptive colour's Accents, `--adaptive` at `look`'s alphas times
     *   `adaptive.backdropGain / 2`; otherwise the foreground, read from the
     *   theme on each frame so the light theme gets dark columns, at half.
     * - Our own ballistics on top of the feed's: fast up, slower down, so it
     *   breathes with the beat instead of flickering with every band.
     * - No drawing while the document is hidden, nor once everything has
     *   settled flat after a pause.
     *
     * `look` is Settings → Appearance → Player bar → Rhythm's, a preset or
     * fine-tuned (`playerBar.look`), or the playing song row's fixed design,
     * always Subtle and quieter (`ROW_LOOK` in `track-row.svelte`); it is read
     * on every frame, so a slider redraws live.
     *
     * The caller mounts it only when Rhythm is on, the system allows motion
     * and Show rhythm in includes it (`playerBar.barRhythm` for the bar,
     * `playerBar.rowRhythmOn` for the row), as the first child of what it fills:
     * the bar, or the playing song's row. It sits at `-z-10` inside it, which
     * must be its own stacking context, so the columns paint under every
     * control. Its heights are shares of its own box, so in a row they rise to
     * `look.height` of the row; the row clips them to its rounded corners.
     */

    let { look }: { look: RhythmLook } = $props();

    /** The most columns drawn, however wide the window. */
    const MAX_COLUMNS = 128;
    /** The fewest, however narrow. */
    const MIN_COLUMNS = 4;

    const feed = useRhythmFeed();
    let canvas = $state<HTMLCanvasElement | null>(null);
    const level = new Float32Array(MAX_COLUMNS);
    /** True once a flat frame is on the canvas, so a paused bar stops redrawing. */
    let flat = false;

    onFrame((now, dt) => {
        if (!canvas || document.hidden) return;

        const n = Math.min(
            MAX_COLUMNS,
            Math.max(MIN_COLUMNS, Math.round(canvas.clientWidth / Math.max(1, look.pitch))),
        );
        const f = feed.sample(now);
        let loudest = 0;
        for (let i = 0; i < n; i++) {
            const from = Math.min(BINS - 1, Math.floor((i * BINS) / n));
            const to = Math.min(BINS, Math.max(from + 1, Math.floor(((i + 1) * BINS) / n)));
            let sum = 0;
            for (let b = from; b < to; b++) sum += f.bins[b] ?? 0;
            const x = i / (n - 1);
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
        const gain = (accent ? adaptive.backdropGain : 1) / 2;

        // In device pixels, so every edge lands on a whole one.
        const dpr = canvas.width / Math.max(1, width);
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        const H = canvas.height;
        const top = height * look.height * dpr;
        const capH = Math.round(look.cap * dpr);
        const slot = (width / n) * dpr;
        const body = new Path2D();
        const caps = new Path2D();
        for (let i = 0; i < n; i++) {
            const h = Math.round(level[i] * top);
            if (h < 1) continue;
            const x0 = Math.round(i * slot);
            const x1 = Math.round((i + 1) * slot - look.gap * dpr);
            if (x1 <= x0) continue;
            // The cap takes the body's top pixels, so it is exactly its own alpha.
            const c = Math.min(capH, h);
            if (h > c) body.rect(x0, H - h + c, x1 - x0, h - c);
            if (c > 0) caps.rect(x0, H - h, x1 - x0, c);
        }
        ctx.globalAlpha = look.fill * gain;
        ctx.fill(body);
        ctx.globalAlpha = look.capAlpha * gain;
        ctx.fill(caps);
        ctx.globalAlpha = 1;
    });
</script>

<canvas
    bind:this={canvas}
    class="pointer-events-none absolute inset-0 -z-10 h-full w-full"
    aria-hidden="true"
></canvas>
