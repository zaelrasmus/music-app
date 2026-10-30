<script lang="ts">
    import { fade } from "svelte/transition";
    import { DURATION, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import type { Palette } from "$lib/fullscreen/palette";

    /**
     * The opaque backdrop: a near-black base tinted with the cover's hue, two
     * large soft blobs in `deep` and `deep2` that drift slowly, a vignette and
     * a faint grain. It does not react to the music: the visualizer is the
     * only thing that moves with it. A track change crossfades to the new
     * palette. Reduced motion: no drift.
     */
    let { palette, seed }: { palette: Palette; seed: string } = $props();

    // Inline fractal noise; tiled, so it costs one small texture.
    const grain =
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3CfeColorMatrix values='0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0.55 0'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E\")";
</script>

<div class="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden="true">
    <div class="absolute inset-0" style:background-color="oklch(0.12 0.022 {palette.hue})"></div>
    {#key seed}
        <div
            class="absolute inset-0"
            in:fade={{ duration: DURATION.slow * 3 }}
            out:fade={{ duration: DURATION.slow * 3 }}
        >
            <div class="blob blob-a" class:still={reducedMotion.current} style:--c={palette.deep}></div>
            <div class="blob blob-b" class:still={reducedMotion.current} style:--c={palette.deep2}></div>
            <!-- A small, brighter core inside the first blob, so the tint reads as the cover's colour. -->
            <div
                class="blob blob-core"
                class:still={reducedMotion.current}
                style:--c={palette.vividAlpha(0.17)}
            ></div>
        </div>
    {/key}
    <div class="vignette absolute inset-0"></div>
    <div class="absolute inset-0 opacity-[0.07] mix-blend-overlay" style:background-image={grain}></div>
</div>

<style>
    /* Radial gradients that fade to transparent are soft on their own: no element blur. */
    .blob {
        position: absolute;
        border-radius: 9999px;
        background: radial-gradient(closest-side, var(--c), transparent);
    }

    .blob-a {
        width: 95cqmax;
        height: 95cqmax;
        left: -30cqmax;
        top: -38cqmax;
        animation: drift-a 46s ease-in-out infinite alternate;
    }

    .blob-b {
        width: 90cqmax;
        height: 90cqmax;
        right: -32cqmax;
        bottom: -40cqmax;
        animation: drift-b 58s ease-in-out infinite alternate;
    }

    .blob-core {
        width: 46cqmax;
        height: 46cqmax;
        left: 2cqmax;
        top: 4cqmax;
        animation: drift-b 40s ease-in-out infinite alternate-reverse;
    }

    .still {
        animation: none;
    }

    @keyframes drift-a {
        from {
            transform: translate(0, 0) scale(1);
        }
        to {
            transform: translate(16cqw, 12cqh) scale(1.08);
        }
    }

    @keyframes drift-b {
        from {
            transform: translate(0, 0) scale(1.05);
        }
        to {
            transform: translate(-14cqw, -10cqh) scale(0.95);
        }
    }

    .vignette {
        background:
            radial-gradient(ellipse 120% 95% at 50% 45%, transparent 45%, oklch(0 0 0 / 0.55) 100%),
            linear-gradient(to bottom, oklch(0 0 0 / 0.18), transparent 22%, transparent 70%, oklch(0 0 0 / 0.32));
    }
</style>
