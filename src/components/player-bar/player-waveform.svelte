<script lang="ts">
    import { fitCanvas, onFrame, reducedMotion } from "$lib/fullscreen/motion.svelte";

    /**
     * The player bar's waveform seek: the fullscreen Studio's waveform,
     * redrawn bar-sized and monochrome. The peaks are mirrored around a
     * baseline, the played part is the foreground, the rest the muted
     * foreground, faded; no cover palette and no glow. The colours are read
     * from the theme's CSS variables on each frame, so the light theme gets
     * dark bars without a second code path.
     *
     * The peaks are the waveform store's, measured once per local track. A
     * track with no shape (a stream, or one still being measured) draws the
     * same bars flat, so the bar keeps its height and its times keep their
     * place; nothing jumps when the shape arrives.
     *
     * Same control as `ScrubBar`: a live value while dragging, one commit on
     * release, the same keys and the A-B loop marks. Hovering shows the time
     * under the pointer and previews the span a click would jump over.
     *
     * The height comes from the bar's scale; bars get thinner and closer as it
     * shrinks.
     *
     * `accent` (adaptive colour): the played part takes `--adaptive`, read on
     * each frame like the theme's colours, so its crossfade on a song change
     * shows here too. The playhead stays the foreground.
     */
    interface Props {
        /** What the control reports and draws while dragging, seconds. */
        value: number;
        max: number;
        /** The player's position, seconds; the playhead glides from its ticks. */
        position: number;
        playing: boolean;
        height: number;
        /** Peaks, 0–255; `null` when the track has no shape. */
        peaks: Uint8Array | null;
        onScrub: (value: number) => void;
        onCommit: (value: number) => void;
        disabled?: boolean;
        valueText?: string;
        format: (secs: number) => string;
        /** An A-B loop to mark out, in seconds. */
        loop?: [number, number] | null;
        /** A half-built loop: A is marked, B is not. */
        loopPending?: number | null;
        accent?: boolean;
    }

    let {
        value,
        max,
        position,
        playing,
        height,
        peaks,
        onScrub,
        onCommit,
        disabled = false,
        valueText,
        format,
        loop = null,
        loopPending = null,
        accent = false,
    }: Props = $props();

    /** Below this the bars are drawn thinner, so the shape stays readable instead of a solid block. */
    const THIN = 24;
    const step = $derived(height < THIN ? 2 : 3);
    const bar = $derived(height < THIN ? 1 : 2);
    /** The longest the playhead may glide past the last tick, s. */
    const GLIDE = 1;

    let canvas = $state<HTMLCanvasElement | null>(null);
    let box = $state<HTMLDivElement | null>(null);
    let hoverX = $state<number | null>(null);
    let dragging = $state(false);
    let width = $state(0);

    const hoverSecs = $derived(hoverX === null || width === 0 ? null : (hoverX / width) * max);

    const loopFrom = $derived(loop && max > 0 ? (loop[0] / max) * 100 : null);
    const loopTo = $derived(loop && max > 0 ? (loop[1] / max) * 100 : null);
    const loopMark = $derived(
        loopPending !== null && max > 0 ? (loopPending / max) * 100 : null,
    );

    /** The peaks resampled to the columns that fit, 0..1; rebuilt only when either changes. */
    let columns = new Float32Array(0);
    let columnsFor: Uint8Array | null = null;

    /** True when the columns were rebuilt. */
    function resample(count: number): boolean {
        if (columns.length === count && columnsFor === peaks) return false;
        columns = new Float32Array(count);
        columnsFor = peaks;
        if (!peaks?.length) return true;
        for (let i = 0; i < count; i++) {
            const from = Math.floor((i * peaks.length) / count);
            const to = Math.max(from + 1, Math.floor(((i + 1) * peaks.length) / count));
            let peak = 0;
            for (let p = from; p < to; p++) peak = Math.max(peak, peaks[p]);
            columns[i] = peak / 255;
        }
        return true;
    }

    // Where the last tick put the playhead, and when it arrived.
    let anchorSecs = -1;
    let anchorAt = 0;
    /** What the last frame drew; a paused, untouched bar is not redrawn. */
    let drawn = "";

    onFrame((now) => {
        if (!canvas) return;
        const fit = fitCanvas(canvas);
        if (!fit) return;
        const { ctx, width: w, height: h } = fit;
        width = w;

        const css = getComputedStyle(canvas);
        const fg = css.getPropertyValue("--foreground").trim() || "white";
        const muted = css.getPropertyValue("--muted-foreground").trim() || "gray";
        const played = (accent && css.getPropertyValue("--adaptive").trim()) || fg;

        const count = Math.max(1, Math.floor(w / step));
        const reshaped = resample(count);

        // The player ticks a few times a second; between ticks the playhead
        // glides on the clock. With reduced motion it steps with the ticks.
        if (position !== anchorSecs) {
            anchorSecs = position;
            anchorAt = now;
        }
        const glide = playing && !reducedMotion.current ? Math.min((now - anchorAt) / 1000, GLIDE) : 0;
        const secs = dragging ? value : Math.min(position + glide, max);
        const playX = disabled ? 0 : (secs / Math.max(max, 1)) * w;
        const base = Math.round(h * 0.66);

        const frame = `${w}x${h}:${playX.toFixed(1)}:${hoverX}:${disabled}:${fg}:${muted}:${played}:${columns.length}`;
        if (frame === drawn && !reshaped) return;
        drawn = frame;
        ctx.clearRect(0, 0, w, h);

        for (let i = 0; i < count; i++) {
            const x = i * step;
            const p = columns[i];
            const up = Math.max(1, p * (base - 1));
            const down = Math.max(1, p * (h - base - 1));
            const isPlayed = x + bar <= playX;
            let color = isPlayed ? played : muted;
            let alpha = isPlayed ? 1 : 0.4;
            if (hoverX !== null && !disabled) {
                // The span the click would jump over: ahead brightens the muted part, behind fades the played part.
                const inPreview = hoverX > playX ? x > playX && x < hoverX : x >= hoverX && x < playX;
                if (inPreview) {
                    color = hoverX > playX ? muted : played;
                    alpha = hoverX > playX ? 0.85 : 0.5;
                }
            }
            ctx.fillStyle = color;
            ctx.globalAlpha = alpha;
            ctx.fillRect(x, base - up, bar, up);
            ctx.globalAlpha = alpha * 0.42;
            ctx.fillRect(x, base + 1, bar, down);
        }

        if (!disabled) {
            ctx.globalAlpha = 1;
            ctx.fillStyle = fg;
            ctx.fillRect(Math.round(playX) - 1, 0, 2, h);
            if (hoverX !== null) {
                ctx.globalAlpha = 0.55;
                ctx.fillRect(Math.round(hoverX), 0, 1, h);
            }
        }
        ctx.globalAlpha = 1;
    });

    function secsAt(clientX: number): number {
        if (!box) return 0;
        const rect = box.getBoundingClientRect();
        if (rect.width === 0) return 0;
        return Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1) * max;
    }

    function down(event: PointerEvent) {
        if (disabled) return;
        box?.setPointerCapture(event.pointerId);
        dragging = true;
        onScrub(secsAt(event.clientX));
        event.preventDefault();
    }

    function move(event: PointerEvent) {
        if (!box || disabled) return;
        const rect = box.getBoundingClientRect();
        hoverX = Math.min(Math.max(event.clientX - rect.left, 0), rect.width);
        if (dragging) onScrub(secsAt(event.clientX));
    }

    function up(event: PointerEvent) {
        if (!dragging) return;
        box?.releasePointerCapture(event.pointerId);
        dragging = false;
        onCommit(secsAt(event.clientX));
    }

    function key(event: KeyboardEvent) {
        if (disabled) return;
        const jump = event.shiftKey ? 15 : 5;
        let next: number | null = null;
        if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = value - jump;
        else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = value + jump;
        else if (event.key === "PageDown") next = value - 30;
        else if (event.key === "PageUp") next = value + 30;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = max;
        if (next === null) return;
        event.preventDefault();
        const clamped = Math.min(Math.max(next, 0), max);
        onScrub(clamped);
        onCommit(clamped);
    }
</script>

<div
    bind:this={box}
    role="slider"
    tabindex={disabled ? -1 : 0}
    aria-label="Seek"
    aria-valuemin={0}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={valueText}
    aria-disabled={disabled}
    class="relative min-w-0 flex-1 touch-none rounded-sm focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none {disabled
        ? 'cursor-default opacity-50'
        : 'cursor-pointer'}"
    style:height="{height}px"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onpointerleave={() => {
        if (!dragging) hoverX = null;
    }}
    onkeydown={key}
>
    <canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>

    {#if loopFrom !== null && loopTo !== null}
        <div
            class="bg-primary/15 border-primary/70 pointer-events-none absolute inset-y-0 border-x"
            style:left="{loopFrom}%"
            style:width="{Math.max(loopTo - loopFrom, 0.4)}%"
        ></div>
    {:else if loopMark !== null}
        <div
            class="bg-primary pointer-events-none absolute inset-y-0 w-[2px]"
            style:left="{loopMark}%"
        ></div>
    {/if}

    <!-- Above the bar, over the view. -->
    {#if hoverX !== null && hoverSecs !== null && !disabled}
        <div
            class="bg-popover/95 border-border pointer-events-none absolute bottom-full z-20 mb-2 -translate-x-1/2 rounded-md border px-2 py-1 font-mono text-xs whitespace-nowrap tabular-nums shadow-lg"
            style:left="clamp(1.5rem, {hoverX}px, calc(100% - 1.5rem))"
        >
            {format(hoverSecs)}
        </div>
    {/if}
</div>
