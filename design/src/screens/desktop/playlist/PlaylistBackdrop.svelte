<script lang="ts">
	import type { CoverTones } from "./covers.svelte";

	/**
	 * What sits behind the playlist's header (S36a): the cover's colour or the
	 * cover itself, blurred, sized to the page's column (the frame's backdrop
	 * layer, `PageFrame`), with a shade on top that sets how bright it reads
	 * where. The page decides where it lives and how far it reaches
	 * (`mask`, the Fade into list setting); this draws the picture.
	 *
	 * - Colour (Spotify): the cover's dominant colour, lightness capped
	 *   (`coverTones`), from the top, easing toward the window's surface down
	 *   the header and past it.
	 * - Blurred cover (the user's references): the pre-blurred cover scaled to
	 *   cover the column (a ~80px blur at ~720px), saturation lifted in the
	 *   blur, then darkened by the shade.
	 * - Tint (T38's "Header tint: Cover", restored by S37a): a faint wash of
	 *   the cover's colours behind the header only, on the window's surface,
	 *   gone by the header's bottom (`headEnd`) whatever the Fade setting.
	 *   T38's code was not kept (the folder was never committed), so this is
	 *   rebuilt from its description (S35f): the cover's picture (the blurred
	 *   one, `tones.blur`; the gradient itself under Covers: Gradient) at
	 *   `TINT` opacity over the surface, fading out down the header. No shade:
	 *   that faint, white text keeps its contrast without one.
	 *
	 * The shade is the window's surface, translucent; mixing with the surface
	 * rather than black keeps it the theme's own dark. Blurred, it follows
	 * reference 1's profile down the column (S36b, L61), fixed to the column
	 * in Behind list (the picture stays put and the rows scroll over it) and
	 * riding with the header in Header and Partway:
	 * - behind the header, the cover's `head` alpha (`coverTones`: the
	 *   picture's brightest brought to a bright grey), a little lighter under
	 *   the title bar (above `TEXT_TOP`), so the header is plainly the
	 *   brightest part of the page. The header's text is kept readable by its
	 *   own scrim (`PlaylistHeader`), not by darkening the picture;
	 * - from where the band starts at rest (`rows.band`) to where the rows
	 *   start (`rows.top`), easing to the cover's `shade` (its brightest at
	 *   the grey under which the rows' muted text holds 4.5:1), which holds
	 *   on down: the picture recovers behind the rows, dimmer than the
	 *   header but plainly there. The step is hidden under the band at rest,
	 *   and done `BAND_DIP` px into it, so the toolbar's own text sits on
	 *   the rows' level (a Partway label over the header's level failed
	 *   4.5:1, T39);
	 * - behind the rows, the cover's `shade` deepened by `ROWS_KEEP`, so the
	 *   rows read plainly dimmer than the header even where the header's
	 *   scrim covers most of it (a long description, T39);
	 * - in Behind list the picture stays put but the profile rides up with
	 *   the header (`lift`) until the band docks: the header's bright level
	 *   leaves with the header, so rows scrolled up under the band never sit
	 *   on it (they did, at ~3:1, T39). Docked, the band holds the dip and
	 *   the rows' level starts at its bottom.
	 * The dark dip between the two is the band itself (`PlaylistView`), which
	 * travels with the toolbar and docks with it. (A veil riding with the
	 * rows slid up under the docked band and left it black, L60.)
	 * Colour: its lightness is capped already, so only a little shade,
	 * deepening toward the header's bottom (`headEnd`). Checked by measuring
	 * the text over every generated cover, the bright one included (S36c,
	 * T39).
	 *
	 * `flat`: the rows' shade all the way up (no profile). The band's copy
	 * (`PlaylistView`, S37c) is not flat: it is this layer as the column's top
	 * looks in Whole list docked (`rows` with `lift`), under a translucent
	 * dark layer of the band's own.
	 *
	 * Every kind paints an opaque layer (the picture, the colour, or the
	 * surface under the tint), so the band's copy hides whatever passes
	 * under it.
	 */
	interface Props {
		tones: CoverTones;
		kind: "colour" | "blur" | "tint";
		/** Where the header's toolbar ends at rest, px from the column's top. */
		headEnd: number;
		/** A mask image ending the backdrop (Header, Partway); none: the whole column. */
		mask?: string | null;
		/** The layer's height (default: its container's). */
		height?: string;
		/** The shade at its text value from the top (the band's copy). */
		flat?: boolean;
		/** Blurred: where the band starts and the rows start at rest, px from the column's top. */
		rows?: { band: number; top: number } | null;
		/** Blurred, Behind list: how far the profile has ridden up with the header, px (0 at rest). */
		lift?: number;
	}

	let { tones, kind, headEnd, mask = null, height = "100%", flat = false, rows = null, lift = 0 }: Props = $props();

	/** Tint: the cover's picture over the surface at the top of the header, 0-1. */
	const TINT = 0.22;
	/** Where the header's text can start: under the tall title bar, px. */
	const TEXT_TOP = 56;
	/** How much lighter the strip under the title bar is than the rest of the header. */
	const TOP_LIGHTER = 0.15;
	/** How far into the band its dip reaches the rows' level, px. */
	const BAND_DIP = 14;
	/** How much of the picture's light over the surface the rows keep against the cover's `shade` (its grey 80 brought to ~66). */
	const ROWS_KEEP = 0.8;
	const shadeRows = $derived(1 - (1 - tones.shade) * ROWS_KEEP);
	const shadeHead = $derived(flat || !rows ? shadeRows : tones.head);
	const shadeTop = $derived(flat || !rows ? shadeRows : Math.max(0, tones.head - TOP_LIGHTER));
	const bandAt = $derived(rows ? rows.band - lift : 0);
	const rowsAt = $derived(rows ? rows.top - lift : 0);
</script>

<div
	class="backdrop {kind}"
	class:rows={!!rows}
	style:height
	style:--head-end="{headEnd}px"
	style:--text-top="{TEXT_TOP - lift}px"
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
		top: 0;
		right: 0;
		left: 0;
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

	/* No profile (the band's flat copy): the rows' shade all the way. */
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
