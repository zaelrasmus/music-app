<script lang="ts">
    import { fitCanvas, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import { onSoundFrame, soundAccent, soundInk, useSoundFeed } from "$components/right-panel/sound/sound.svelte";

    /**
     * Meters, ported from the lab's `SoundMeters` (refresh S24a): an L and an
     * R LED ladder on the same dB scale (−48 to 0), lit left to right in
     * discrete segments, the hot end marked, a peak-hold segment that hangs
     * 1.2 s and falls, and the held peak in small tabular figures at the end
     * of each ladder. No scale, ticks or rack frame. Segments always (port
     * L12: "meters, always constant as segments"); the lab's thin Lines do
     * not ship.
     *
     * - The core's channel levels are already on this scale: RMS over its
     *   window, 0..1 from −48 to 0 dB (`visualizer.rs`), so a level is the
     *   lit fraction as it comes and its dB is read back from it.
     * - About one segment per 6px (4px lit, 2px gap), so a wider panel gets
     *   a finer ladder rather than fatter segments.
     * - Lit segments in the muted foreground, the hot end (from −12 dB) in
     *   the full foreground; no red or amber (Mono). Unlit segments are the
     *   faint foreground, the peak segment the full one, drawn at full height
     *   (the rest are inset 2px) so it does not vanish into the hot end.
     *   With adaptive colour's Accents the lit segments below the hot end
     *   are `--adaptive` instead of the muted grey.
     * - Reduced motion keeps the meters with heavier smoothing: a meter that
     *   eases is information, not decoration.
     * - The levels are scaled by `active`, so a pause empties the ladders; the
     *   canvases stop redrawing once both are empty.
     */

    const FLOOR = -48;
    const PITCH = 6;
    const GAP = 2;
    /** How far the ordinary segments sit inside the ladder's height, px. */
    const INSET = 2;
    const CHANNELS = ["L", "R"] as const;

    const feed = useSoundFeed();

    const canvases: HTMLCanvasElement[] = $state([]);
    let figures = $state(["−∞", "−∞"]);
    /** The peaks the figures show, so a new high can be shown at once. */
    const shownPeaks = [FLOOR, FLOOR];
    const shown = [0, 0];
    const peaks = [FLOOR, FLOOR];
    const holds = [0, 0];
    let sinceFigures = 1;
    /** True once both ladders are drawn empty, so a paused tab stops redrawing. */
    let empty = false;
    /** A new theme or size must redraw even empty ladders. */
    let lastLook = "";

    const toDb = (level: number) => FLOOR + Math.min(1, Math.max(0, level)) * -FLOOR;
    const frac = (db: number) => Math.min(1, Math.max(0, (db - FLOOR) / -FLOOR));
    const figure = (db: number) => (db <= FLOOR + 0.5 ? "−∞" : db.toFixed(1).replace("-", "−"));

    onSoundFrame((now, dt) => {
        const f = feed.sample(now);
        const still = reducedMotion.current;
        const levels = [f.left * f.active, f.right * f.active];
        for (let c = 0; c < 2; c++) {
            shown[c] += (levels[c] - shown[c]) * Math.min(1, dt * (still ? 4 : 30));
            const db = toDb(shown[c]);
            if (db >= peaks[c]) {
                peaks[c] = db;
                holds[c] = 1.2;
            } else if ((holds[c] -= dt) < 0) {
                peaks[c] = Math.max(db, peaks[c] - dt * (still ? 6 : 14));
            }
        }

        // A new high shows at once; a falling peak updates four times a
        // second, so the figures can be read.
        sinceFigures += dt;
        if (sinceFigures > 0.25 || peaks[0] > shownPeaks[0] + 0.05 || peaks[1] > shownPeaks[1] + 0.05) {
            sinceFigures = 0;
            shownPeaks[0] = peaks[0];
            shownPeaks[1] = peaks[1];
            const next = [figure(peaks[0]), figure(peaks[1])];
            if (next[0] !== figures[0] || next[1] !== figures[1]) figures = next;
        }

        const first = canvases[0];
        if (!first) return;
        const ink = soundInk(first);
        // The lit segments under the hot end.
        const lower = soundAccent(first) ?? ink.muted;
        const look = `${first.clientWidth}x${first.clientHeight} ${ink.foreground} ${lower}`;
        const nowEmpty =
            peaks[0] <= FLOOR + 0.5 && peaks[1] <= FLOOR + 0.5 && toDb(Math.max(shown[0], shown[1])) <= FLOOR + 0.5;
        if (nowEmpty && empty && look === lastLook) return;
        empty = nowEmpty;
        lastLook = look;

        for (let c = 0; c < 2; c++) {
            const canvas = canvases[c];
            if (!canvas) continue;
            const fit = fitCanvas(canvas);
            if (!fit) continue;
            const { ctx, width, height } = fit;
            ctx.clearRect(0, 0, width, height);

            const count = Math.max(8, Math.floor((width + GAP) / PITCH));
            const pitch = (width + GAP) / count;
            const seg = pitch - GAP;
            const lit = frac(toDb(shown[c]));
            const held = peaks[c] > FLOOR + 0.5 ? Math.min(count - 1, Math.floor(frac(peaks[c]) * count)) : -1;

            for (let s = 0; s < count; s++) {
                const at = (s + 0.5) / count;
                const db = FLOOR + at * -FLOOR;
                ctx.globalAlpha = 1;
                if (s === held) {
                    ctx.fillStyle = ink.foreground;
                } else if (at <= lit) {
                    ctx.fillStyle = db > -12 ? ink.foreground : lower;
                } else {
                    ctx.fillStyle = ink.foreground;
                    ctx.globalAlpha = 0.08;
                }
                ctx.beginPath();
                const inset = s === held ? 0 : INSET;
                ctx.roundRect(s * pitch, inset, seg, height - inset * 2, 1);
                ctx.fill();
            }
            ctx.globalAlpha = 1;
        }
    });
</script>

<div class="flex flex-col gap-2.5" aria-hidden="true">
    {#each CHANNELS as channel, c (channel)}
        <div class="flex items-center gap-3">
            <span class="text-muted-foreground w-3 text-[10px] font-medium">{channel}</span>
            <canvas bind:this={canvases[c]} class="ladder block min-w-0 flex-1"></canvas>
            <span class="figure text-muted-foreground text-right text-[11px] tabular-nums">{figures[c]}</span>
        </div>
    {/each}
</div>

<style>
    .ladder {
        height: 14px;
    }

    /* Wide enough for "−48.0", so the ladder does not shift as the figure changes. */
    .figure {
        width: 2.5rem;
    }
</style>
