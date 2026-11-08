<script lang="ts">
    import type { CoverTones } from "./cover-tones.svelte";

    /**
     * What sits behind the playlist's page (refresh S36a, S37), ported from
     * the lab's `PlaylistBackdrop`: the cover's colour or the cover itself,
     * blurred, sized to the page's column (the frame's backdrop layer), with
     * a shade on top that sets how bright it reads where. The page decides
     * how far it reaches (`mask`, Fade into list); this draws the picture.
     *
     * - Colour (Spotify): the cover's dominant colour, lightness capped, from
     *   the top, easing toward the window's surface down the header and past.
     * - Blurred cover (the user's references): the pre-blurred cover scaled
     *   to cover the column, darkened by the shade.
     * - Tint (S35f, kept by S37a): a faint wash of the blurred cover over the
     *   surface, gone by the header's bottom whatever the fade; no shade.
     *
     * The shade is the window's surface, translucent. Blurred, it follows
     * reference 1's profile (S36b, L61): behind the header the cover's
     * `head` alpha, a little lighter under the title bar (above `TEXT_TOP`);
     * from where the band starts at rest (`rows.band`) easing over
     * `BAND_DIP` px to the cover's `shade`, deepened by `ROWS_KEEP`, which
     * holds on down behind the rows: dimmer than the header but plainly
     * there. The header's text is kept readable by its own scrim
     * (`playlist-title.svelte`), not by darkening the picture. Colour: only a
     * little shade, deepening toward the header's bottom (`headEnd`).
     */
    interface Props {
        tones: CoverTones;
        kind: "colour" | "blur" | "tint";
        /** Where the header's toolbar ends at rest, px from the column's top. */
        headEnd: number;
        /** A mask image ending the backdrop (the fade); none: the whole column. */
        mask?: string | null;
        /** Blurred: where the band starts and the rows start at rest, px from the column's top. */
        rows?: { band: number; top: number } | null;
    }

    let { tones, kind, headEnd, mask = null, rows = null }: Props = $props();

    /** Tint: the cover's picture over the surface at the top of the header, 0-1. */
    const TINT = 0.22;
    /** Where the header's text can start: under the tall title bar, px. */
    const TEXT_TOP = 56;
    /** How much lighter the strip under the title bar is than the rest of the header. */
    const TOP_LIGHTER = 0.15;
    /** How far into the band its dip reaches the rows' level, px. */
    const BAND_DIP = 14;
    /** How much of the picture's light over the surface the rows keep against the cover's `shade`. */
    const ROWS_KEEP = 0.8;
    const shadeRows = $derived(1 - (1 - tones.shade) * ROWS_KEEP);
    const shadeHead = $derived(rows ? tones.head : shadeRows);
    const shadeTop = $derived(rows ? Math.max(0, tones.head - TOP_LIGHTER) : shadeRows);
    const bandAt = $derived(rows ? rows.band : 0);
    const rowsAt = $derived(rows ? rows.top : 0);
</script>

<div
    class="backdrop {kind}"
    class:rows={!!rows}
    style:--head-end="{headEnd}px"
    style:--text-top="{TEXT_TOP}px"
    style:--shade-top="{Math.round(shadeTop * 100)}%"
    style:--shade-head="{Math.round(shadeHead * 100)}%"
    style:--shade-rows="{Math.round(shadeRows * 100)}%"
    style:--band-top="{bandAt}px"
    style:--band-dip="{Math.min(bandAt + BAND_DIP, rowsAt)}px"
    style:--tone={tones.colour}
    style:mask-image={mask}
    style:-webkit-mask-image={mask}
>
    {#if kind === "blur"}
        <div class="layer" style:background={tones.blur}></div>
    {:else if kind === "tint"}
        <div class="layer surface"></div>
        <div class="layer wash" style:background={tones.blur} style:--tint={TINT}></div>
    {:else}
        <div class="layer colour-layer"></div>
    {/if}
    {#if kind !== "tint"}
        <div class="layer shade"></div>
    {/if}
</div>

<style>
    .backdrop {
        position: absolute;
        inset: 0;
    }

    .layer {
        position: absolute;
        inset: 0;
    }

    .surface {
        background: var(--background);
    }

    /* Tint: the cover's colours, faint, fading out down the header; gone by its bottom. */
    .wash {
        opacity: var(--tint);
        mask-image: linear-gradient(to bottom, #000 0, rgb(0 0 0 / 0.55) calc(var(--head-end) * 0.5), transparent var(--head-end));
        -webkit-mask-image: linear-gradient(to bottom, #000 0, rgb(0 0 0 / 0.55) calc(var(--head-end) * 0.5), transparent var(--head-end));
    }

    /* The colour at the top, easing toward the surface by the header's bottom and on down. */
    .colour-layer {
        background: linear-gradient(
            180deg,
            var(--tone) 0,
            color-mix(in srgb, var(--tone) 72%, var(--background)) var(--head-end),
            color-mix(in srgb, var(--tone) 45%, var(--background)) 100%
        );
    }

    /* No profile: the rows' shade all the way. */
    .blur .shade {
        background: color-mix(in srgb, var(--background) var(--shade-rows), transparent);
    }

    /* Reference 1's profile (S36b): lighter under the title bar, the header's level down to the band, the rows' from just inside it. */
    .blur.rows .shade {
        background: linear-gradient(
            180deg,
            color-mix(in srgb, var(--background) var(--shade-top), transparent) 0,
            color-mix(in srgb, var(--background) var(--shade-head), transparent) var(--text-top),
            color-mix(in srgb, var(--background) var(--shade-head), transparent) var(--band-top),
            color-mix(in srgb, var(--background) var(--shade-rows), transparent) var(--band-dip),
            color-mix(in srgb, var(--background) var(--shade-rows), transparent) 100%
        );
    }

    .colour .shade {
        background: linear-gradient(
            180deg,
            transparent 0,
            color-mix(in srgb, var(--background) 12%, transparent) calc(var(--head-end) * 0.5),
            color-mix(in srgb, var(--background) 24%, transparent) var(--head-end),
            color-mix(in srgb, var(--background) 30%, transparent) 100%
        );
    }
</style>
