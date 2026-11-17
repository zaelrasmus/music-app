<script lang="ts">
    import { fitCanvas } from "$lib/fullscreen/motion.svelte";
    import { WAVEFORM_POINTS } from "$lib/fullscreen/visualizer-feed";
    import { onSoundFrame, soundAccent, soundInk, useSoundFeed } from "$components/right-panel/sound/sound.svelte";

    /**
     * Scope, ported from the lab's `SoundScope` (refresh S24a): the frame's
     * waveform drawn into a phosphor layer that fades instead of clearing,
     * so the last few traces linger behind the new one. A faint centre line
     * and nothing else (no graticule, ticks or Vpp readout).
     *
     * - The core sends the trace ready to draw (`visualizer.rs`): 256 points
     *   of mono over about 21 ms of the window the spectrum came from,
     *   starting on a rising zero crossing, so a steady tone stands still.
     * - The trace in the theme's foreground (Mono); with adaptive colour's
     *   Accents, `--adaptive`. The lab's Cover glow does not ship.
     * - Scaled by `active`, so a pause settles it to a flat line on the
     *   centre (the core sends zeros once nothing arrives, and a released
     *   feed reads as silence); once the trails have faded it stops redrawing.
     * - The host leaves it out under reduced motion (as the spectrum), so it
     *   has no still mode of its own.
     */

    /** Share of the phosphor erased each frame: Studio's persistence. */
    const DECAY = 0.26;
    const PAD_Y = 6;

    const feed = useSoundFeed();

    let canvas = $state<HTMLCanvasElement | null>(null);
    const trail = document.createElement("canvas");
    const trace = new Float32Array(WAVEFORM_POINTS);
    /** Seconds the trace has been flat, so a paused scope can stop once the trails are gone. */
    let flatFor = 0;
    /** A new colour, theme or size must redraw, and starts a clean phosphor. */
    let lastLook = "";

    onSoundFrame((now, dt) => {
        if (!canvas) return;
        const f = feed.sample(now);

        let loudest = 0;
        for (let s = 0; s < WAVEFORM_POINTS; s++) {
            trace[s] = (f.waveform[s] ?? 0) * f.active;
            loudest = Math.max(loudest, Math.abs(trace[s]));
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
        const tctx = trail.getContext("2d");
        if (!tctx) return;
        if (changed || trail.width !== canvas.width || trail.height !== canvas.height) {
            trail.width = canvas.width;
            trail.height = canvas.height;
        }
        const ratio = canvas.width / Math.max(1, width);
        tctx.setTransform(ratio, 0, 0, ratio, 0, 0);

        // Phosphor: fade what is there, then draw the new trace on top.
        tctx.globalCompositeOperation = "destination-out";
        tctx.fillStyle = `rgba(0, 0, 0, ${DECAY})`;
        tctx.fillRect(0, 0, width, height);
        tctx.globalCompositeOperation = "source-over";

        const mid = height / 2;
        const amp = height / 2 - PAD_Y;
        tctx.lineWidth = 1.5;
        tctx.lineJoin = "round";
        tctx.strokeStyle = stroke;
        tctx.beginPath();
        for (let s = 0; s < WAVEFORM_POINTS; s++) {
            const x = (s / (WAVEFORM_POINTS - 1)) * width;
            const y = mid - trace[s] * amp;
            if (s === 0) tctx.moveTo(x, y);
            else tctx.lineTo(x, y);
        }
        tctx.stroke();

        ctx.clearRect(0, 0, width, height);
        ctx.fillStyle = ink.foreground;
        ctx.globalAlpha = 0.1;
        ctx.fillRect(0, Math.round(mid), width, 1);
        ctx.globalAlpha = 1;
        ctx.drawImage(trail, 0, 0, width, height);
    });
</script>

<canvas bind:this={canvas} class="scope block w-full" aria-hidden="true"></canvas>

<style>
    .scope {
        height: 72px;
    }
</style>
