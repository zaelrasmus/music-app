<script lang="ts" module>
	import { getContext, setContext } from "svelte";

	/**
	 * What the page's head tells its frame (S42a): the toolbar is stuck
	 * (docked in the bar, pinned under it, or folded up to it), whether that
	 * is docked in the bar, and whether its pinned band wears the Toolbar
	 * tone (S43a). The frame shows the gutter's cap and band from it.
	 */
	export type FrameState = { stuck: boolean; docked: boolean; toned: boolean };

	const FRAME = Symbol("page-frame");

	/** The enclosing frame's state, for the head (none outside a frame). */
	export function pageFrame(): FrameState | undefined {
		return getContext<FrameState | undefined>(FRAME);
	}
</script>

<script lang="ts">
	import type { Snippet } from "svelte";
	import { CORNER_RADIUS, pageLook, TOOLBAR_PADDING } from "./library.svelte";

	/**
	 * A page's frame, shared by the library and the playlist page (S35): the
	 * root that carries the toolbar's look, and the list's scroller. Moved
	 * here from `LibraryView` (S29-S34) unchanged, so both pages set the same
	 * properties from the same switches (`pageLook`) and scroll the same way.
	 *
	 * The look (S33, S34b) is custom properties on the root, read by the
	 * head's controls, the pills (a 36px pill wherever else they are used)
	 * and the page's own buttons in the same shape (`.page-button`: Clear
	 * filters, Add songs): `--lib-control` (height), `--lib-radius`, `--lib-pad` (Play,
	 * Shuffle, Clear filters), `--lib-pad-start` and `--lib-pad-end` (the
	 * pills, the field's icon); the Style switch sets `.filled` on the root
	 * and with it `--lib-border`, `--lib-fill` and its hover and open steps,
	 * `--lib-primary` and `--lib-primary-fg` (Play, the theme's primary in
	 * both styles, L53). Filled mixes the theme's foreground into its
	 * background rather than naming colours, so the light theme gets the
	 * same steps the other way round. The root keeps the `library` class
	 * every page's parts style against (`.library.filled`).
	 *
	 * The head goes above the scroller (`head`: Fold, Fixed) or inside it
	 * with the rows (the page renders it in `children`: Scroll, docking). The
	 * scroller has no side padding of its own (the rows' wrapper has), so the
	 * pinned toolbar spans its full width. `pin` is the pinned block's
	 * height: as the scroller's `scroll-padding-top` it keeps jumps and
	 * keyboard focus clear of it. The scroller keeps its scrollbar's gutter
	 * while the list is too short to scroll (a filter with few matches), or
	 * the pinned toolbar would widen by it and its right group slide over
	 * (L38). `aside` sits beside the scroller in a wrapper that does not
	 * scroll (the library's letter rail), `--rail-top` from `railTop`.
	 *
	 * Title bar (S41f, `reach` > 0): every page reaches up under the title
	 * bar by its height, whatever the Title bar and Toolbar on scroll
	 * settings, as a raised right panel does: the column starts at the
	 * window top, between the sidebar and the panel or the window buttons.
	 * With the head inside the scroller (Scroll, docking) the scroller
	 * starts there too, and its scrollbar's track starts under the bar. The
	 * root carries `stuck` while the head reports its toolbar stuck
	 * (`pageFrame()`, S42a): the bar's backdrop (the head's `bar-shade`)
	 * fades in on it with Dynamic. The scroller cannot paint in its
	 * scrollbar's gutter, so the backdrop goes on there as a cap of the same
	 * look (`gutter-cap`), or the bar's hairline would stop 10px short of the
	 * column's edge. Over a backdrop, once the band has docked, the cap goes:
	 * the page draws the band's own continuation there (the playlist's
	 * `page-gutter`, behind the scroller), and the cap would paint the plain
	 * bar over it (L86). The bar's backdrop and its cap are the window's
	 * plain surface, and so is the band docked in the bar (S43a).
	 *
	 * The Toolbar tone (S42b, S43a, `--toolbar-tone`): the foreground at the
	 * tone's share, laid over the surface of the toolbar's band only while it
	 * is pinned Under the bar (`toned`). The scroller cannot paint the band in
	 * its gutter either, so the same layer goes on there (`gutter-band`, from
	 * the bar's foot down the pinned block, `pin`), or the band would end 10px
	 * short in a plain strip; translucent, it leaves the scrollbar's thumb
	 * visible under it, and over the same surface it composites to the
	 * band's exact colour.
	 *
	 * Backdrop (S36, the playlist page's, `backdrop`): a layer behind the
	 * whole column, the head, the scroller and its scrollbar's gutter,
	 * reaching up under the title bar with the frame when docking, never over
	 * the sidebar or the right panel (they are not in the frame). The root
	 * becomes its stacking context (`isolation`), so the layer sits under
	 * everything the page draws without a z-index on any of it. It stays put
	 * while the rows scroll over it, unless `backdropScrolls`: then a scroll
	 * timeline on the scroller moves it up a pixel per pixel scrolled, on the
	 * compositor, as if it were in the list (a scroll handler would trail the
	 * wheel by a frame). Without a backdrop none of this is set, so the
	 * library lays out and paints as before.
	 */
	interface Props {
		/** How far the page reaches up under the title bar, px: the bar's height (0: no bar). */
		reach?: number;
		/** The pinned block's height, px (scroll padding). */
		pin?: number;
		/** Where the aside starts, px. */
		railTop?: number;
		scroller?: HTMLElement | null;
		onscroll?: () => void;
		/** Above the scroller (Fold, Fixed). */
		head?: Snippet;
		/** The scroller's contents. */
		children: Snippet;
		/** Beside the scroller (the letter rail). */
		aside?: Snippet;
		/** Behind the whole column (the playlist's backdrop). */
		backdrop?: Snippet;
		/** The backdrop moves up with the list's scroll instead of staying put. */
		backdropScrolls?: boolean;
	}

	let {
		reach = 0,
		pin = 0,
		railTop = 8,
		scroller = $bindable(null),
		onscroll,
		head,
		children,
		aside,
		backdrop,
		backdropScrolls = false,
	}: Props = $props();

	/** The column reaches under the bar; with no head above it, the scroller does too. */
	const reaching = $derived(reach > 0);
	const scrollerReaches = $derived(reaching && !head);
	/** Set by the head: Dynamic shows the bar's backdrop only while the toolbar is stuck. */
	const frame = $state<FrameState>({ stuck: false, docked: false, toned: false });
	setContext(FRAME, frame);
	/** The gutter's cap goes with the bar's backdrop, but not over a backdrop page's docked band. */
	const capShown = $derived((pageLook.barPresence === "always" || frame.stuck) && !(backdrop && frame.docked));
	/** Under the bar, Scroll: the pinned band's tone beside it, while the band wears it. */
	const bandShown = $derived(frame.toned && pin > reach);

	const padding = $derived(TOOLBAR_PADDING[pageLook.toolbarSize]);
</script>

<div
	class="library flex h-full min-h-0 flex-col"
	class:filled={pageLook.toolbarStyle === "filled"}
	class:stuck={frame.stuck}
	style:--lib-control="{pageLook.toolbarSize}px"
	style:--lib-radius="{CORNER_RADIUS[pageLook.corners]}px"
	style:--lib-pad="{padding.pad}px"
	style:--lib-pad-start="{padding.start}px"
	style:--lib-pad-end="{padding.end}px"
	style:--toolbar-tone="color-mix(in srgb, var(--foreground) {pageLook.barTone}%, transparent)"
	style:margin-top={reaching ? `${-reach}px` : undefined}
	style:height={reaching ? `calc(100% + ${reach}px)` : undefined}
	style:position={backdrop ? "relative" : undefined}
	style:isolation={backdrop ? "isolate" : undefined}
	style:timeline-scope={backdrop && backdropScrolls ? "--page-scroll" : undefined}
>
	{#if backdrop}
		<div class="backdrop" class:scrolls={backdropScrolls} aria-hidden="true">
			{@render backdrop()}
		</div>
	{/if}

	{#if head}
		<!-- Above the list: the head's container query makes it a stacking context,
		     and the rows (`relative isolate`) come later, so without this they
		     paint over the head's popovers. -->
		<header class="shrink-0" style="position: relative; z-index: 2">
			{@render head()}
		</header>
	{/if}

	<div class="relative min-h-0 flex-1" style:--rail-top="{railTop}px">
		<div
			bind:this={scroller}
			class="scroller h-full overflow-y-auto"
			class:reaching={scrollerReaches}
			style:scroll-padding-top="{pin}px"
			style:--reach="{reach}px"
			style:scroll-timeline={backdrop && backdropScrolls ? "--page-scroll block" : undefined}
			{onscroll}
		>
			{@render children()}
		</div>

		{#if scrollerReaches}
			<div
				class="gutter-cap"
				class:shown={capShown}
				style:height="{reach}px"
				aria-hidden="true"
			></div>
			<div
				class="gutter-band"
				class:shown={bandShown}
				style:top="{reach}px"
				style:height="{Math.max(0, pin - reach)}px"
				aria-hidden="true"
			></div>
		{/if}

		{@render aside?.()}
	</div>
</div>

<style>
	/* Outline (T36's look): a hairline border, the accent under the pointer and while open. */
	.library {
		--lib-border: var(--border);
		--lib-fill: transparent;
		--lib-fill-hover: var(--accent);
		--lib-fill-open: var(--accent);
		--lib-primary: var(--primary);
		--lib-primary-fg: var(--primary-foreground);
	}

	/*
	 * Filled (S34b, the user's reference): no border (kept transparent, so
	 * both styles measure the same), the foreground at 8% under every
	 * control, a step more on hover and another while pressed or open.
	 */
	.library.filled {
		--lib-border: transparent;
		--lib-fill: color-mix(in oklch, var(--foreground) 8%, transparent);
		--lib-fill-hover: color-mix(in oklch, var(--foreground) 12%, transparent);
		--lib-fill-open: color-mix(in oklch, var(--foreground) 16%, transparent);
	}

	/* A page's own button in the toolbar's size, corners and look (S33, S34b), as Shuffle: Clear filters, Add songs. */
	.library :global(.page-button) {
		height: var(--lib-control);
		border: 1px solid var(--lib-border);
		border-radius: var(--lib-radius);
		background: var(--lib-fill);
		padding-inline: var(--lib-pad);
	}

	.library :global(.page-button:hover) {
		background: var(--lib-fill-hover);
	}

	.library :global(.page-button:active) {
		background: var(--lib-fill-open);
	}

	/* Under everything in the root's stack; never a target. */
	.backdrop {
		position: absolute;
		inset: 0;
		z-index: -1;
		overflow: hidden;
		pointer-events: none;
	}

	/*
	 * Moves with the list: scroll offsets 0 to 2000px map to 0 to -2000px (it is gone long before that), held past the end.
	 * A `page-gutter` layer (the band's continuation under the scrollbar's gutter, which the scroller cannot paint) is placed by the page.
	 */
	.backdrop.scrolls > :global(:not(.page-gutter)) {
		animation: page-scroll-shift linear both;
		animation-timeline: --page-scroll;
		animation-range: 0px 2000px;
	}

	@keyframes page-scroll-shift {
		to {
			translate: 0 -2000px;
		}
	}

	/* Held while nothing overflows: the toolbar's width never depends on the list's length. */
	.scroller {
		scrollbar-gutter: stable;
	}

	/* The app's scrollbar (`layout.css`): a floating thumb, no track. */
	.scroller::-webkit-scrollbar {
		width: 10px;
	}

	.scroller::-webkit-scrollbar-track {
		background: transparent;
	}

	/* Reaching: the thumb never runs up into the title bar. */
	.scroller.reaching::-webkit-scrollbar-track {
		margin-top: var(--reach);
	}

	/* The bar's backdrop over the scrollbar's gutter, shown as the head's `bar-shade` is (S41b). */
	.gutter-cap {
		position: absolute;
		top: 0;
		right: 0;
		z-index: 3;
		width: 10px;
		background: var(--window-surface, var(--background));
		box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--border) 60%, transparent);
		opacity: 0;
		pointer-events: none;
		transition: opacity 150ms var(--ease-standard);
	}

	.gutter-cap.shown {
		opacity: 1;
		pointer-events: auto;
	}

	/* The pinned band's Toolbar tone over the scrollbar's gutter, shown as the band takes it (S43a); never a target (the thumb is under it). */
	.gutter-band {
		position: absolute;
		right: 0;
		z-index: 3;
		width: 10px;
		background: var(--toolbar-tone);
		opacity: 0;
		pointer-events: none;
		transition: opacity 150ms var(--ease-standard);
	}

	.gutter-band.shown {
		opacity: 1;
	}

	.scroller::-webkit-scrollbar-thumb {
		background-color: color-mix(in oklch, var(--foreground) 18%, transparent);
		border-radius: 999px;
		border: 3px solid transparent;
		background-clip: content-box;
	}

	.scroller::-webkit-scrollbar-thumb:hover {
		background-color: color-mix(in oklch, var(--foreground) 32%, transparent);
	}
</style>
