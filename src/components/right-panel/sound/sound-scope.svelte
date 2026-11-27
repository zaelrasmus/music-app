<script lang="ts">
    import { fitCanvas } from "$lib/fullscreen/motion.svelte";
    import { WAVEFORM_POINTS } from "$lib/fullscreen/visualizer-feed";
    import { onSoundFrame, soundAccent, soundInk, useSoundFeed } from "$components/right-panel/sound/sound.svelte";

    /**
     * Scope, ported from the lab's `SoundScope` (refresh S24a): the frame's
     * waveform with the last few traces lingering behind it like phosphor.
     * A faint centre line and nothing else (no graticule, ticks or Vpp readout).
     *
     * - The core sends the trace ready to draw (`visualizer.rs`): 256 points
     *   of mono over about 21 ms of the window the spectrum came from,
     *   starting on a rising zero crossing, so a steady tone stands still.
     * - The lab makes a new trace every animation frame; the core sends one
     *   about 30 times a second, unevenly. So a trace is kept only when the
     *   feed brings a different one, the newest is held at full strength
     *   until the next arrives, and the older ones fade by their age in
     *   seconds. Stamping the same trace into a fading layer every animation
     *   frame strobed, and made the persistence depend on the display's rate.
     * - The trace in the theme's foreground (Mono); with adaptive colour's
     *   Accents, `--adaptive`. The lab's Cover glow does not ship.
     * - Scaled by `active`, so a pause settles it to a flat line on the
     *   centre (the core sends zeros once nothing arrives, and a released
     *   feed reads as silence); once the trails have faded it stops redrawing.
     * - The host leaves it out under reduced motion (as the spectrum), so it
     *   has no still mode of its own.
     */

    /** Share of a replaced trace left after a sixtieth of a second: Studio's persistence (26 % erased per 60 Hz frame). */
    const KEEP = 0.74;
    /** Traces kept, newest included: more than arrive while an old one is still visible. */
    const HISTORY = 10;
    /** Below this a fading trace is not drawn. */
    const FAINTEST = 0.02;
    const PAD_Y = 6;

    const feed = useSoundFeed();

    let canvas = $state<HTMLCanvasElement | null>(null);
    /** A ring of traces; `newest` is the one on show. */
    const traces = Array.from({ length: HISTORY }, () => new Float32Array(WAVEFORM_POINTS));
    /** When each trace arrived, in `performance.now()` ms; the next one's arrival is when it starts to fade. */
    const arrived = new Float64Array(HISTORY).fill(-Infinity);
    let newest = 0;
    const incoming = new Float32Array(WAVEFORM_POINTS);
    /** Seconds the trace has been flat, so a paused scope can stop once the trails are gone. */
    let flatFor = 0;
    /** A new colour, theme or size must redraw even when stopped. */
    let lastLook = "";

    onSoundFrame((now, dt) => {
        if (!canvas) return;
        const f = feed.sample(now);

        let loudest = 0;
        let fresh = false;
        const shown = traces[newest];
        for (let s = 0; s < WAVEFORM_POINTS; s++) {
            // Compared as stored: a float32, not the number it came from.
            incoming[s] = (f.waveform[s] ?? 0) * f.active;
            if (incoming[s] !== shown[s]) fresh = true;
            loudest = Math.max(loudest, Math.abs(incoming[s]));
        }
        if (fresh) {
            newest = (newest + 1) % HISTORY;
            traces[newest].set(incoming);
            arrived[newest] = now;
        }
        flatFor = loudest < 0.002 ? flatFor + dt : 0;

        const ink = soundInk(canvas);
        const stroke = soundAccent(canvas) ?? ink.foreground;
        const look = `${canvas.clientWidth}x${canvas.clientHeight} ${ink.foreground} ${stroke}`;
        const changed = look !== lastLook;
        if (flatFor > 1 && !changed) return;
        lastLook = look;

        const fit = fitCanvas(canvas);
        if (!fit) return;
        const { ctx, width, height } = fit;
        const mid = height / 2;
        const amp = height / 2 - PAD_Y;

        ctx.clearRect(0, 0, width, height);
        ctx.fillStyle = ink.foreground;
        ctx.globalAlpha = 0.1;
        ctx.fillRect(0, Math.round(mid), width, 1);

        ctx.lineWidth = 1.5;
        ctx.lineJoin = "round";
        ctx.strokeStyle = stroke;
        // Oldest first, so the newest is drawn on top.
        for (let back = HISTORY - 1; back >= 0; back--) {
            const k = (newest - back + HISTORY) % HISTORY;
            let alpha = 1;
            if (back > 0) {
                if (arrived[k] === -Infinity) continue;
                const fadingFor = (now - arrived[(k + 1) % HISTORY]) / 1000;
                alpha = Math.pow(KEEP, fadingFor * 60);
                if (!(alpha >= FAINTEST)) continue;
            }
            const trace = traces[k];
            ctx.globalAlpha = alpha;
            ctx.beginPath();
            for (let s = 0; s < WAVEFORM_POINTS; s++) {
                const x = (s / (WAVEFORM_POINTS - 1)) * width;
                const y = mid - trace[s] * amp;
                if (s === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            }
            ctx.stroke();
        }
        ctx.globalAlpha = 1;
    });
</script>

<canvas bind:this={canvas} class="scope block w-full" aria-hidden="true"></canvas>

<style>
    .scope {
        height: 72px;
    }
</style>
