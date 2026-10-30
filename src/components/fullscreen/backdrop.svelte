<script lang="ts">
    import { fade } from "svelte/transition";
    import { DURATION, reducedMotion } from "$lib/fullscreen/motion.svelte";
    import type { Palette } from "$lib/fullscreen/palette";

    /**
     * The opaque backdrop: a near-black base tinted with the cover's hue, then
     * the cover art itself -- enlarged, heavily blurred and darkened, under a
     * scrim so light text keeps AA over any cover -- then a vignette and a
     * faint grain. A track change crossfades from the old art to the new.
     *
     * With no art (or art that fails to load) the generated look takes its
     * place: two large soft blobs in `deep` and `deep2` that drift slowly,
     * crossfading to the new palette on a track change. Reduced motion: no
     * drift. Nothing here reacts to the music: the visualizer is the only
     * thing that moves with it.
     *
     * The art is shown without `crossOrigin`, so it shows whatever its host
     * allows; reading its colours is `readArtworkPalette`'s job.
     */
    interface Props {
        palette: Palette;
        seed: string;
        /** The cover's URL (stored artwork, then the provider's thumbnail), if any. */
        art: string | null;
    }

    let { palette, seed, art }: Props = $props();

    /** The last URL that failed to load: its track gets the generated look. */
    let failed = $state<string | null>(null);
    const generated = $derived(art === null || failed === art);

    // Inline fractal noise; tiled, so it costs one small texture.
    const grain =
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3CfeColorMatrix values='0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0.55 0'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E\")";
</script>

<div class="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden="true">
    <div class="absolute inset-0" style:background-color="oklch(0.12 0.022 {palette.hue})"></div>

    <!-- One layer per URL, so the old art fades out while the new one fades in once it has loaded. -->
    {#each art ? [art] : [] as url (url)}
        <img
            src={url}
            alt=""
            decoding="async"
            draggable="false"
            class="art"
            onload={(event) => ((event.currentTarget as HTMLImageElement).style.opacity = "1")}
            onerror={() => (failed = url)}
            out:fade={{ duration: DURATION.slow * 3 }}
        />
    {/each}
    <div
        class="absolute inset-0 bg-black/45 transition-opacity duration-[960ms] ease-(--fs-ease)"
        class:opacity-0={generated}
    ></div>

    {#key seed}
        <div
            class="absolute inset-0 transition-opacity duration-[960ms] ease-(--fs-ease)"
            class:opacity-0={!generated}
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
    /*
     * Enlarged past the window so the blur's soft edges fall outside it, and
     * darkened before the scrim. Static once loaded, so the blur is drawn once.
     */
    .art {
        position: absolute;
        inset: -12%;
        width: 124%;
        height: 124%;
        max-width: none;
        object-fit: cover;
        /* Shown once loaded (set on `load`), so a slow cover fades in instead of popping. */
        opacity: 0;
        filter: blur(72px) saturate(1.3) brightness(0.5);
        transition: opacity 960ms var(--fs-ease);
    }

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
