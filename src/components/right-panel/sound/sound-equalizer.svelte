<script lang="ts">
    import {
        bandLabel,
        equalizer,
        GAIN_STEP_DB,
        MAX_GAIN_DB,
        PRESETS,
        type Preset,
    } from "$lib/equalizer.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";
    import SoundSpectrum from "$components/right-panel/sound/sound-spectrum.svelte";
    import SoundSwitch from "$components/right-panel/sound/sound-switch.svelte";

    /**
     * The Equalizer section of the Sound stack, ported from the lab's
     * `SoundEqualizer` (refresh S27a, S27d, S28b) on the real store: the
     * core's ten bands, the seven presets, ±12 dB, On/Off and Reset, all of
     * what Settings' Equalizer section did (port S10).
     *
     * One layer, Detailed (port L12, L13: "eq always detailed"): the curve is
     * the control. Each of its ten points sits on a faint vertical fader
     * track (+12 to −12 dB), so they read as ten faders joined by one line.
     * Each point is a slider; dragging is relative (a click alone never
     * changes a band) over its whole column, so the 10px dot need not be hit
     * exactly; double-click puts it back to 0. Keys: Up/Right +0.5 dB,
     * Down/Left −0.5 dB, PageUp/PageDown ±3 dB, Home 0 dB.
     *
     * One graph (refresh S28c): the live spectrum with peak caps
     * (`sound-spectrum`, on the band axis, so a moved band bends the bars
     * right under it) with the curve over it. Left out with reduced motion:
     * a still spectrum says nothing about the music; the curve stays.
     *
     * Preset chips preview before they apply: hover or focus draws the
     * preset as a dashed ghost over the curve; a click applies it.
     *
     * Not here until the core has them (port rule 5, P10): saved custom
     * presets, "Compare" (a bypass) and the headroom note (a pre-gain).
     * Loudness normalisation keeps its own Settings section.
     *
     * Off, the curve and chips go muted but stay editable: shaping a curve
     * before switching it on is normal. Monochrome (Sound colour Mono, a
     * constant, refresh S23a); with adaptive colour's Accents the curve and
     * its points take `--adaptive` while on.
     */

    /** Room above +12 and below −12 for the dots and the readout. */
    const PAD = 10;
    const HEIGHT = 112;

    const uid = $props.id();

    let width = $state(0);
    let height = $state(0);

    /** The preset under the pointer or focus, drawn as a ghost; never applied by itself. */
    let preview = $state<Preset | null>(null);
    /** The band hovered, focused or dragged, for the readout. */
    let hot = $state<number | null>(null);
    let dragging = $state<{ band: number; y: number; gain: number } | null>(null);

    const on = $derived(equalizer.enabled);
    const gains = $derived(equalizer.gains);
    /** The core's band centres; until they arrive (or if they never do) the bands are numbered. */
    const centres = $derived(equalizer.centres.length === gains.length ? equalizer.centres : null);

    function x(i: number): number {
        return ((i + 0.5) / gains.length) * width;
    }

    function y(db: number): number {
        const mid = height / 2;
        return mid - (db / MAX_GAIN_DB) * (mid - PAD);
    }

    /** dB per pixel of vertical drag: the full range over the drawable height. */
    const dbPerPx = $derived(height > 2 * PAD ? (2 * MAX_GAIN_DB) / (height - 2 * PAD) : 0);

    /**
     * A monotone cubic through the points (Fritsch-Carlson), flat out to both
     * edges: smooth like a filter response, but never overshooting a point,
     * so the line never shows a boost no band has.
     */
    function curvePath(values: readonly number[]): string {
        if (width === 0 || height === 0) return "";
        const px = values.map((_, i) => x(i));
        const py = values.map((g) => y(g));
        const n = px.length;
        const slope = px.slice(0, -1).map((_, i) => (py[i + 1] - py[i]) / (px[i + 1] - px[i]));
        const tangent = px.map((_, i) => {
            if (i === 0) return slope[0];
            if (i === n - 1) return slope[n - 2];
            const a = slope[i - 1];
            const b = slope[i];
            return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
        });
        let d = `M0,${py[0]} L${px[0]},${py[0]}`;
        for (let i = 0; i < n - 1; i++) {
            const h = (px[i + 1] - px[i]) / 3;
            d += ` C${px[i] + h},${py[i] + tangent[i] * h} ${px[i + 1] - h},${py[i + 1] - tangent[i + 1] * h} ${px[i + 1]},${py[i + 1]}`;
        }
        return `${d} L${width},${py[n - 1]}`;
    }

    const curve = $derived(curvePath(gains));
    /** The same line closed along the zero line, for a faint fill that shows boost against cut. */
    const area = $derived(curve ? `${curve} L${width},${y(0)} L0,${y(0)} Z` : "");
    const ghost = $derived(
        preview && preview.gains.some((g, i) => g !== gains[i]) ? curvePath(preview.gains) : "",
    );

    /** The exact centre for screen readers and the readout ("31.5 Hz", "1 kHz"); the axis keeps the short labels. */
    function hzText(band: number): string {
        if (!centres) return `Band ${band + 1}`;
        const hz = centres[band];
        return hz >= 1000 ? `${hz / 1000} kHz` : `${hz} Hz`;
    }

    function dbText(db: number): string {
        if (db === 0) return "0 dB";
        return `${db > 0 ? "+" : "−"}${Math.abs(db)} dB`;
    }

    function bandKey(event: KeyboardEvent, band: number) {
        const gain = gains[band];
        const step: Record<string, number> = {
            ArrowUp: GAIN_STEP_DB,
            ArrowRight: GAIN_STEP_DB,
            ArrowDown: -GAIN_STEP_DB,
            ArrowLeft: -GAIN_STEP_DB,
            PageUp: 3,
            PageDown: -3,
        };
        if (event.key === "Home") void equalizer.setBand(band, 0);
        else if (event.key in step) void equalizer.setBand(band, gain + step[event.key]);
        else return;
        event.preventDefault();
    }

    function bandDown(event: PointerEvent, band: number) {
        if (event.button !== 0) return;
        (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
        (event.currentTarget as HTMLElement).focus();
        dragging = { band, y: event.clientY, gain: gains[band] };
        event.preventDefault();
    }

    function bandMove(event: PointerEvent) {
        if (!dragging) return;
        void equalizer.setBand(dragging.band, dragging.gain - (event.clientY - dragging.y) * dbPerPx);
    }

    function bandUp() {
        dragging = null;
    }
</script>

{#snippet chip(preset: Preset)}
    {@const selected = equalizer.activePreset === preset.name}
    <span class="chip" data-selected={selected}>
        <button
            type="button"
            class="chip-main focus-visible:ring-ring focus-visible:ring-2 focus-visible:outline-none"
            aria-pressed={selected}
            onclick={() => equalizer.applyPreset(preset)}
            onpointerenter={() => (preview = preset)}
            onpointerleave={() => (preview = null)}
            onfocus={() => (preview = preset)}
            onblur={() => (preview = null)}
        >
            {preset.name}
        </button>
    </span>
{/snippet}

<section aria-labelledby="{uid}-heading" style:--eq-line={on ? (adaptive.accents ? "var(--adaptive)" : "var(--foreground)") : "var(--muted-foreground)"}>
    <div class="mb-3 flex items-center gap-4">
        <h3
            id="{uid}-heading"
            class="text-muted-foreground flex-1 text-[10px] font-semibold tracking-[0.08em] uppercase"
        >
            Equalizer
        </h3>
        <SoundSwitch checked={on} label="Equalizer on" onchange={(value) => equalizer.setEnabled(value)} />
    </div>

    <!-- Off, the chips and curve recede but keep working: a curve is often shaped before it is switched on. -->
    <div class="flex flex-wrap gap-1.5" role="group" aria-label="Presets" style:opacity={on ? 1 : 0.6}>
        {#each PRESETS as preset (preset.name)}
            {@render chip(preset)}
        {/each}
        {#if equalizer.activePreset === null}
            <!-- Not a button: "Custom" is where you are, not somewhere to go. -->
            <span class="chip chip-static" data-selected="true">Custom</span>
        {/if}
    </div>

    <!-- The graph: the spectrum, the fader tracks, the curve, the points. -->
    <div class="mt-4">
        <div class="relative" style:height="{HEIGHT}px" bind:clientWidth={width} bind:clientHeight={height}>
            {#if !reducedMotion.current}
                <!-- 31.5 Hz is the core's lowest centre (`equalizer.rs`), for the moment before the bands arrive. -->
                <SoundSpectrum lowest={centres?.[0] ?? 31.5} slots={gains.length} />
            {/if}
            <!-- Under the curve, so the line reads as joining ten faders rather than crossing them. -->
            {#each gains as _, band (band)}
                <span
                    class="fader"
                    style:left="{((band + 0.5) / gains.length) * 100}%"
                    style:top="{y(MAX_GAIN_DB)}px"
                    style:height="{Math.max(0, y(-MAX_GAIN_DB) - y(MAX_GAIN_DB))}px"
                    aria-hidden="true"
                ></span>
            {/each}
            <svg class="curve absolute inset-0 size-full" viewBox="0 0 {width || 1} {height || 1}" aria-hidden="true">
                <line x1="0" x2={width} y1={y(0)} y2={y(0)} class="zero" />
                {#if area}<path d={area} class="area" />{/if}
                {#if curve}<path d={curve} class="line" />{/if}
                {#if ghost}<path d={ghost} class="ghost" />{/if}
            </svg>

            {#if hot !== null}
                <!-- Which band, and where it sits: the points carry no figures of their own. -->
                <span class="text-muted-foreground pointer-events-none absolute top-0 right-0 text-[10px] tabular-nums">
                    {hzText(hot)} · {dbText(gains[hot])}
                </span>
            {/if}

            {#each gains as gain, band (band)}
                <div
                    role="slider"
                    tabindex="0"
                    class="band"
                    style:left="{(band / gains.length) * 100}%"
                    style:width="{100 / gains.length}%"
                    style:--dot-y="{y(gain)}px"
                    data-dragging={dragging?.band === band}
                    aria-label="{hzText(band)} band"
                    aria-valuemin={-MAX_GAIN_DB}
                    aria-valuemax={MAX_GAIN_DB}
                    aria-valuenow={gain}
                    aria-valuetext="{hzText(band)}, {dbText(gain)}"
                    aria-orientation="vertical"
                    onkeydown={(event) => bandKey(event, band)}
                    onpointerdown={(event) => bandDown(event, band)}
                    onpointermove={bandMove}
                    onpointerup={bandUp}
                    onpointercancel={bandUp}
                    onpointerenter={() => (hot = band)}
                    onpointerleave={() => {
                        if (dragging?.band !== band) hot = null;
                    }}
                    onfocus={() => (hot = band)}
                    onblur={() => (hot = null)}
                    ondblclick={() => equalizer.setBand(band, 0)}
                >
                    <span class="dot" aria-hidden="true"></span>
                </div>
            {/each}
        </div>
        <div class="mt-1 flex" aria-hidden="true">
            {#each gains as _, band (band)}
                <span class="text-muted-foreground/70 flex-1 text-center text-[10px] tabular-nums">
                    {centres ? bandLabel(centres[band]) : band + 1}
                </span>
            {/each}
        </div>
    </div>

    <!-- Always there, disabled on a flat curve, so the row never comes and goes. -->
    <div class="actions mt-3 flex flex-wrap items-center gap-x-4">
        <button type="button" class="action" disabled={equalizer.isFlat} onclick={() => equalizer.reset()}>
            Reset
        </button>
    </div>
</section>

<!-- Scoped CSS for the chips, points and lines: the panel's selected pill (foreground 10%). -->
<style>
    .chip {
        display: inline-flex;
        align-items: center;
        height: 24px;
        border-radius: 9999px;
        font-size: 12px;
        font-weight: 500;
        color: var(--muted-foreground);
        transition:
            background-color 150ms ease,
            color 150ms ease;
    }
    .chip:hover {
        background: color-mix(in oklab, var(--foreground) 6%, transparent);
        color: var(--foreground);
    }
    .chip[data-selected="true"] {
        background: color-mix(in oklab, var(--foreground) 10%, transparent);
        color: var(--foreground);
    }
    .chip-static {
        padding-inline: 10px;
    }
    .chip-main {
        height: 100%;
        padding-inline: 10px;
        border-radius: 9999px;
        cursor: pointer;
    }

    .curve {
        overflow: visible;
    }
    /* A fader's slot, +12 to −12 dB at the point's x: faint enough to stay behind the spectrum's caps. */
    .fader {
        position: absolute;
        width: 2px;
        border-radius: 9999px;
        background: color-mix(in oklab, var(--foreground) 9%, transparent);
        transform: translateX(-50%);
        pointer-events: none;
    }
    .actions {
        min-height: 28px;
        row-gap: 4px;
    }
    .zero {
        stroke: var(--foreground);
        stroke-opacity: 0.14;
        stroke-width: 1;
        stroke-dasharray: 2 3;
    }
    .area {
        fill: var(--eq-line);
        fill-opacity: 0.06;
    }
    .line {
        fill: none;
        stroke: var(--eq-line);
        stroke-width: 1.75;
        stroke-linejoin: round;
    }
    .ghost {
        fill: none;
        stroke: var(--foreground);
        stroke-opacity: 0.45;
        stroke-width: 1.25;
        stroke-dasharray: 3 3;
    }

    /* A whole column per band: drag anywhere in it, the dot follows. */
    .band {
        position: absolute;
        top: 0;
        bottom: 0;
        cursor: ns-resize;
        touch-action: none;
        outline: none;
    }
    .dot {
        position: absolute;
        left: 50%;
        top: var(--dot-y);
        width: 10px;
        height: 10px;
        border-radius: 9999px;
        background: var(--background);
        border: 1.75px solid var(--eq-line);
        transform: translate(-50%, -50%);
        transition:
            width 120ms ease,
            height 120ms ease;
    }
    .band:hover .dot,
    .band[data-dragging="true"] .dot {
        width: 12px;
        height: 12px;
        background: var(--eq-line);
    }
    .band:focus-visible .dot {
        box-shadow:
            0 0 0 2px var(--background),
            0 0 0 4px var(--ring);
    }

    .action {
        font-size: 12px;
        font-weight: 500;
        color: var(--muted-foreground);
        border-radius: 4px;
        cursor: pointer;
        user-select: none;
        transition: color 150ms ease;
    }
    .action:hover,
    .action:focus-visible {
        color: var(--foreground);
    }
    .action:focus-visible {
        outline: none;
        text-decoration: underline;
        text-underline-offset: 4px;
    }
    .action:disabled {
        opacity: 0.4;
        cursor: default;
    }
    .action:disabled:hover {
        color: var(--muted-foreground);
    }

    @media (prefers-reduced-motion: reduce) {
        .chip,
        .dot,
        .action {
            transition: none;
        }
    }
</style>
