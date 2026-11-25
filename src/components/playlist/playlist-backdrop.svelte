<script lang="ts">
    import type { CoverTones } from "./cover-tones.svelte";
    import { SHEET, SHEET_FROST } from "./playlist-look";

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
     * The shade is the window's surface, translucent. Blurred, it is one even
     * shade, the cover's `head` alpha (dark enough for the header's text to
     * keep AA straight on the picture, `cover-tones.svelte.ts`), with no
     * ease below the header: the sheet does that darkening (the hybrid,
     * design/playlist-header/04-hybrid.html, the user's "hybrid between A
     * and B"). The sheet (`sheet`, px from the column's top: the toolbar's
     * top edge at rest) is one surface from there down behind the toolbar
     * and every row: the window's surface at `SHEET` %, frosted by
     * `SHEET_FROST` px, a straight top edge with a 1px hairline. It is in
     * this layer, so it scrolls with the page on the compositor as the
     * picture does, and under the page's mask with it: where the picture has
     * faded out it lies on the plain surface and changes nothing, so it has
     * no second edge. Colour: only a little shade, deepening toward the
     * header's bottom (`headEnd`); no sheet.
     */
    interface Props {
        tones: CoverTones;
        kind: "colour" | "blur" | "tint";
        /** Where the header's toolbar ends at rest, px from the column's top. */
        headEnd: number;
        /** A mask image ending the backdrop (the fade); none: the whole column. */
        mask?: string | null;
        /** Blurred: where the sheet starts (the toolbar's top at rest), px from the column's top; none: no sheet. */
        sheet?: number | null;
    }

    let { tones, kind, headEnd, mask = null, sheet = null }: Props = $props();

    /** Tint: the cover's picture over the surface at the top of the header, 0-1. */
    const TINT = 0.22;
</script>

<!--
  `kind-…`, not the bare kind: a bare "blur" is Tailwind's `blur` utility
  (filter: blur(8px)), which blurred the whole layer, the sheet's straight
  edge included (user: "The top edge where its the toolbar with the boton
  play"). The picture keeps that softness on its own (`.picture`).
-->
<div
    class="backdrop kind-{kind}"
    style:--head-end="{headEnd}px"
    style:--shade-head="{Math.round(tones.head * 100)}%"
    style:--tone={tones.colour}
    style:mask-image={mask}
    style:-webkit-mask-image={mask}
>
    {#if kind === "blur"}
        <div class="layer picture" style:background={tones.blur}></div>
    {:else if kind === "tint"}
        <div class="layer surface"></div>
        <div class="layer wash" style:background={tones.blur} style:--tint={TINT}></div>
    {:else}
        <div class="layer colour-layer"></div>
    {/if}
    {#if kind !== "tint"}
        <div class="layer shade"></div>
    {/if}
    {#if kind === "blur" && sheet !== null}
        <!-- The frost under the sheet, starting two radii below its edge, so nothing blurs the edge itself. -->
        <div
            class="layer frost"
            style:top="{Math.round(sheet) + 2 * SHEET_FROST}px"
            style:--sheet-frost="{SHEET_FROST}px"
        ></div>
        <div class="layer sheet" style:top="{Math.round(sheet)}px" style:--sheet="{SHEET}%"></div>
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

    /* The blurred cover, softened 8px more as it was when the whole layer carried Tailwind's `blur`. */
    .picture {
        filter: blur(8px);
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

    /* One even shade over the whole picture; the sheet darkens below the header. */
    .kind-blur .shade {
        background: color-mix(in srgb, var(--background) var(--shade-head), transparent);
    }

    .kind-colour .shade {
        background: linear-gradient(
            180deg,
            transparent 0,
            color-mix(in srgb, var(--background) 12%, transparent) calc(var(--head-end) * 0.5),
            color-mix(in srgb, var(--background) 24%, transparent) var(--head-end),
            color-mix(in srgb, var(--background) 30%, transparent) 100%
        );
    }

    /*
     * The sheet, from the toolbar's top at rest to the column's foot (the
     * mask ends it): the surface over the picture and a hairline of the
     * foreground at 14% along its straight, whole-pixel top edge. Nothing may
     * filter it: an 8px blur over this whole layer (Tailwind's `blur`, see
     * the class above) once smeared that edge into a soft band and hid the
     * hairline (user: "the frosting i refer in the edge top. The line its
     * blurring").
     */
    .sheet {
        bottom: 0;
        background: color-mix(in srgb, var(--background) var(--sheet), transparent);
        box-shadow: inset 0 1px 0 color-mix(in oklch, var(--foreground) 14%, transparent);
    }

    /*
     * The sheet's frost, on its own transparent layer from two radii under
     * the edge down: it reads only this layer (the mask makes it the
     * backdrop root), never the page. The strip above it is tint without
     * frost, which over an already blurred cover looks the same.
     */
    .frost {
        bottom: 0;
        -webkit-backdrop-filter: blur(var(--sheet-frost));
        backdrop-filter: blur(var(--sheet-frost));
    }
</style>
