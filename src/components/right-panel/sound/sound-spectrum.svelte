<script lang="ts">
    import { adaptive } from "$lib/adaptive.svelte";
    import { fitCanvas } from "$lib/fullscreen/motion.svelte";
    import { BINS } from "$lib/fullscreen/visualizer-feed";
    import { onSoundFrame, soundAccent, soundInk, useSoundFeed } from "$components/right-panel/sound/sound.svelte";

    /**
     * The spectrum behind the equalizer's curve, ported from the lab's
     * `SoundSpectrum`: the only spectrum in the Sound stack (refresh S28c).
     * Bars with peak-hold caps, laid on the equalizer's band axis and toned
     * down so the curve stays the thing you read:
     *
     * - Each bar is a pair of the core's 64 bands (log-spaced, 30 Hz to
     *   16 kHz, `visualizer.rs`), placed on the curve's octave axis, so a
     *   bar sits under the EQ point that moves it. The core's tap reads the
     *   samples after the equalizer (`engine.rs`), so a moved band bends
     *   the bars under it.
     * - Highs are lifted (×1 to ×2) as in the player bar's backdrop: treble
     *   is far quieter than bass.
     * - Fast attack, slow release, times `active`, so it breathes with the
     *   beat and settles on pause; it stops redrawing once flat. Caps hang
     *   0.7 s, then fall.
     * - Every slot keeps a faint 3px stub, so a silent spectrum still reads
     *   as one and the area does not jump when the music starts.
     * - Bars stop at `REACH` of the height, so the loudest lows never sit on
     *   a +12 dB point.
     *
     * The theme's foreground at low alpha; with adaptive colour's Accents,
     * `--adaptive` at `adaptive.backdropGain` times the alphas so the hue
     * shows. The host leaves it out under reduced motion; it fills its
     * positioned parent.
     */

    interface Props {
        /** The equalizer's lowest centre, Hz: the first slot of the axis. */
        lowest: number;
        /** Slots on the axis, one octave each. */
        slots: number;
    }

    let { lowest, slots }: Props = $props();

    /** The core's analysed span, Hz (`visualizer.rs`). */
    const LOWEST_HZ = 30;
    const HIGHEST_HZ = 16_000;

    const PAIRS = BINS / 2;
    const GAP = 3;
    const STUB = 3;
    const ATTACK = 18;
    const RELEASE = 4;
    const HOLD = 0.7;
    const FALL = 0.5;
    const REACH = 0.85;
    const BAR_ALPHA = 0.11;
    const CAP_ALPHA = 0.3;
    const STUB_ALPHA = 0.06;

    /** A band edge in octaves above the axis's first centre; `i` from 0 to `BINS`. */
    function octave(i: number): number {
        return Math.log2((LOWEST_HZ * Math.pow(HIGHEST_HZ / LOWEST_HZ, i / BINS)) / lowest);
    }

    const feed = useSoundFeed();

    let canvas = $state<HTMLCanvasElement | null>(null);
    const level = new Float32Array(PAIRS);
    const peak = new Float32Array(PAIRS);
    const hold = new Float32Array(PAIRS);
    /** True once a flat frame is drawn, so a paused spectrum stops redrawing. */
    let flat = false;
    /** A new theme or size must redraw even a flat spectrum. */
    let lastLook = "";

    onSoundFrame((now, dt) => {
        if (!canvas) return;
        const f = feed.sample(now);
        let loudest = 0;
        for (let i = 0; i < PAIRS; i++) {
            const target =
                Math.min(1, ((f.bins[2 * i] + f.bins[2 * i + 1]) / 2) * (1 + i / (PAIRS - 1))) * f.active;
            level[i] += (target - level[i]) * Math.min(1, dt * (target > level[i] ? ATTACK : RELEASE));
            if (level[i] >= peak[i]) {
                peak[i] = level[i];
                hold[i] = HOLD;
            } else if ((hold[i] -= dt) < 0) {
                peak[i] = Math.max(level[i], peak[i] - dt * FALL);
            }
            loudest = Math.max(loudest, peak[i]);
        }
        const accent = soundAccent(canvas);
        const ink = accent ?? soundInk(canvas).foreground;
        const gain = accent ? adaptive.backdropGain : 1;
        const look = `${canvas.clientWidth}x${canvas.clientHeight} ${ink} ${gain}`;
        const nowFlat = loudest < 0.004;
        if (nowFlat && flat && look === lastLook) return;
        flat = nowFlat;
        lastLook = look;

        const fit = fitCanvas(canvas);
        if (!fit) return;
        const { ctx, width, height } = fit;
        ctx.clearRect(0, 0, width, height);

        // One slot is an octave, width / slots; a pair of bands spans this much of it.
        const slot = width / slots;
        const bar = Math.max(1, slot * (octave(2) - octave(0)) - GAP);
        const radius = Math.min(bar / 2, 3);
        const room = height * REACH - 4;
        const left = (i: number) => (octave(2 * i + 1) + 0.5) * slot - bar / 2;

        ctx.fillStyle = ink;
        ctx.globalAlpha = STUB_ALPHA * gain;
        ctx.beginPath();
        for (let i = 0; i < PAIRS; i++) ctx.roundRect(left(i), height - STUB, bar, STUB, STUB / 2);
        ctx.fill();

        ctx.globalAlpha = BAR_ALPHA * gain;
        ctx.beginPath();
        for (let i = 0; i < PAIRS; i++) {
            const h = level[i] * room;
            if (h < STUB) continue;
            ctx.roundRect(left(i), height - h, bar, h, Math.min(radius, h / 2));
        }
        ctx.fill();

        ctx.globalAlpha = CAP_ALPHA * gain;
        ctx.beginPath();
        for (let i = 0; i < PAIRS; i++) {
            const h = peak[i] * room;
            if (h < STUB + 2) continue;
            ctx.roundRect(left(i), Math.round(height - h) - 3, bar, 2, 1);
        }
        ctx.fill();
        ctx.globalAlpha = 1;
    });
</script>

<canvas bind:this={canvas} class="absolute inset-0 block size-full" aria-hidden="true"></canvas>
