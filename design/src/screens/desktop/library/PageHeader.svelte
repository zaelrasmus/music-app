<script lang="ts" module>
	import { CARD_GAP, CARD_HEADER } from "../panel/right-panel.svelte";
	import type { ToolbarOnScroll } from "./library.svelte";

	/**
	 * The title bar the page reaches up under (S41), set whenever the window
	 * has one: its height, what a toolbar docked in it keeps clear at its
	 * right end, and where the pinned toolbar goes on scroll.
	 */
	export type Dock = { bar: number; end: number; toolbar: ToolbarOnScroll };

	/**
	 * The Hint glow behind the docked name (S43c, S44): the playlist's colour,
	 * its share at the centre, %, how far sideways it fades to nothing, px,
	 * what it is centred on (`source`), and a second, smaller spot (`spot`).
	 */
	export type BandGlow = {
		colour: string;
		strength: number;
		reach: number;
		source: GlowSource;
		spot?: GlowSpot | null;
	};

	/** Cover: centred on the docked cover, `reach` to either side (S43c). Name: spanning the docked cover, name and meta, then `reach` past each end (S44a). */
	export type GlowSource = "cover" | "name";

	/** The second spot (S44b): behind Play or the right-hand group, its own colour and strength, half the reach. */
	export type GlowSpot = { at: "play" | "tools"; colour: string; strength: number };

	/** The glow's height over its row: the oval's vertical radius per px of the bar, so it is all but gone by the band's edges. */
	const GLOW_RISE = 0.625;

	/**
	 * Docking (S32, S41c): the docked band's row is the title bar's row with
	 * the controls centred, so (bar - size) / 2 over and under them; the
	 * layout grows the bar to the size plus 10px over and under while a page
	 * docks (S41a), so 28px controls fill a 48px bar (the raised panel's
	 * 28px tabs share their edges).
	 * The toolbar's row at rest is T33's 36px whatever the size: smaller
	 * controls sit centred in it, (36 - size) / 2 over and under, so the
	 * title, the toolbar's centre line and the first row never move with the
	 * size. The head keeps 16px plus that slack over the list; in the band
	 * that is its padding and the gap after it (`dockGap`), which scrolls
	 * away with the rows: 10px in a 48px bar, none past a 68px one (the
	 * band's own padding is more than the slack there).
	 */
	const ROW = 36;
	/** Title bar Always: the title's top, px under the bar, on every page (S42c). */
	const ALWAYS_TOP = 24;
	/**
	 * Under the bar: the air over a pinned or folded toolbar's 36px row, px
	 * (S42b), from the settings alone: the row centred on a card's tab row
	 * (S42d: the card's gap and half its header, less half the row), 16px over
	 * 28px controls. With the panel in the bar it keeps the same air: its
	 * first row (Queue's Up next / Recently played) centres ~15px under the
	 * bar, too close to the bar's line for a toolbar to centre on it.
	 */
	const UNDER_AIR = CARD_GAP + CARD_HEADER / 2 - ROW / 2;
	export function dockGap(bar: number): number {
		return Math.max(0, 16 + (ROW - bar) / 2);
	}
	/** The filter field's width when the search button opens it (S34d), px: the field's own basis, 15rem. */
	const SEARCH_WIDTH = 240;
	/** The toolbar's gap, px (`gap-2`). */
	const GAP = 8;
	/** The least free space the docked name shows in, px: "Library" and an ellipsis. */
	const NAME_ROOM = 72;

	/** The nearest ancestor that scrolls: the list's scroller, the docked name's observer root. */
	function scrollParent(node: HTMLElement): HTMLElement | null {
		for (let at = node.parentElement; at; at = at.parentElement) {
			if (/auto|scroll/.test(getComputedStyle(at).overflowY)) return at;
		}
		return null;
	}
</script>

<script lang="ts">
	import ListFilter from "@lucide/svelte/icons/list-filter";
	import Play from "@lucide/svelte/icons/play";
	import Search from "@lucide/svelte/icons/search";
	import Shuffle from "@lucide/svelte/icons/shuffle";
	import X from "@lucide/svelte/icons/x";
	import { tick, type Snippet } from "svelte";
	import { rightPanel } from "../panel/right-panel.svelte";
	import DockedName from "./DockedName.svelte";
	import { pageLook, type TitleMode } from "./library.svelte";
	import { pageFrame } from "./PageFrame.svelte";

	/**
	 * A page's head, shared by the library and the playlist page (S35): the
	 * page's title block over one toolbar row, the frame that scrolls,
	 * pins, folds or docks them, and the controls every page's toolbar has.
	 * The page brings its title block (`title`), what follows the filter on
	 * the right (`tools`: the library's Tags, Sort and View; the playlist's
	 * Tags, Sort and ⋯), the strip under the row (`strip`: active filters)
	 * and the words for its docked name. Moved here from `LibraryHeader`
	 * (S29-S34) unchanged, so the library lays out pixel for pixel as before
	 * and the playlist page gets the same look switches (`pageLook`).
	 *
	 * The row: Play and Shuffle on the left (the things you came for), then
	 * on the right what narrows and arranges the list: the filter, then the
	 * page's tools. Nothing is disabled by another control.
	 *
	 * What the title does as the list scrolls (lab switch, S30a):
	 * - Scroll (default): the view renders this head inside the list's
	 *   scroller and passes the rows as `children`. The title block scrolls
	 *   away with them; the toolbar (and the strip) is sticky at the top,
	 *   opaque, above the rows. Nothing changes size, so the rows only ever
	 *   move with the wheel. The pinned toolbar carries no compact title
	 *   (L38): making room for one squeezed the filter field and slid Play and
	 *   Shuffle, a sideways layout shift that came back each time a short
	 *   filtered list brought the title into view. Nothing in it changes size
	 *   or place on scroll or while typing. `pinHeight` reports the pinned
	 *   block, so headings stick under it and jumps land under it.
	 * - Fold (T31's): the head sits above the scroller and the title block
	 *   folds away once the list scrolls, the label (`label`) growing into
	 *   the toolbar. The head shrinks while the list scrolls, so the rows
	 *   move twice.
	 * - Fixed: the head sits above the scroller and never changes.
	 * No line between the head and the list (house rule): the opaque toolbar
	 * alone sets it apart.
	 *
	 * Top spacing (S30b, S42), from the settings alone, never from whether
	 * the panel is open or floating, so opening or closing it never moves
	 * the page. The title (`--head-top`, under the bar):
	 * - Title bar Always: 24px on every page (S42c).
	 * - Dynamic, Right panel Card below: 12px, the title's cap line on the
	 *   card's tab row.
	 * - Dynamic, Right panel In the bar: its tabs sit in the bar and its
	 *   first row under it is Queue's Up next / Recently played, a 13px line
	 *   whose centre is ~15px below the bar. The title's cap centre sits
	 *   17.6px below its line box's top, so the heading alone is pulled up
	 *   3px (its ink still starts under the bar). The page's title block
	 *   reads `--head-top` for that pull (`min(var(--head-top), 0px)` on its
	 *   heading).
	 * A toolbar pinned under the bar or folded up to it (`--pin-top`, S42b,
	 * d) keeps `UNDER_AIR` over its 36px row whatever the panel: its centre
	 * on a card's tab row, 16px of air over 28px controls. At rest the gap
	 * between the title and the toolbar stays 16px (the title block's
	 * bottom padding gives up what the toolbar's air takes).
	 *
	 * Narrow (the head's own width, a container query): Shuffle and the
	 * tools drop their words (`.label`) before anything wraps; the filter
	 * keeps 10rem.
	 *
	 * The title bar (S41, `dock`, set whenever the window has the bar): the
	 * view reaches up under the bar in every setting, and the head pads its
	 * title (Scroll) or itself (Fold, Fixed) down by the bar's height, so at
	 * rest everything sits under the bar. The bar's backdrop (`bar-shade`:
	 * the window's surface, the bar's height, a hairline at its foot) lies
	 * over the rows and under the pinned toolbar: always (Title bar: Always)
	 * or only while the toolbar is stuck, fading in over 150ms (Dynamic,
	 * S42a: docked in the bar, pinned under it, or folded up to it; never in
	 * Fixed, whose toolbar never moves). The head tells the frame (`stuck`
	 * on `pageFrame()`), which shows the gutter's cap from it. Its surface
	 * is the window's plain one (S43a). In Scroll and docking it is
	 * sticky in the scroller; in Fold and Fixed (the head above the
	 * scroller) it covers the head's top. Shown, it takes the pointer, so
	 * the bar drags the window over the rows as well.
	 *
	 * Toolbar on scroll, Under the bar (`dock.toolbar` "below"): the Title
	 * switch applies; Scroll's pinned toolbar sticks at the bar's foot, not
	 * at the scroller's top. While it is stuck there its band wears the
	 * Toolbar tone (S43a, `toned`: the frame's `--toolbar-tone` laid over
	 * its surface, fading in over 150ms, continued over the scrollbar's
	 * gutter by the frame); at rest, docked in the bar, and in Fold and
	 * Fixed it keeps the plain surface.
	 *
	 * Toolbar on scroll, In the bar (S32, `dock.toolbar` "bar"): laid out as
	 * Scroll. The pinned block is the docked band: the toolbar in a row the
	 * bar's height (the controls centred in it) and the strip, opaque on the
	 * window's surface, no line. Scrolling carries it up until it docks at
	 * the window top, where its row is the bar's row (the layout grew the bar
	 * to fit it, S41a), over the bar's backdrop. It is the same element all
	 * along (no copy), so the filter keeps focus and a menu stays open
	 * through the handoff, and nothing in it changes size or x: its right end
	 * keeps `dock.end` clear (the panel button and the window buttons, or a
	 * panel in the bar) at rest too. The title and the empty top are plain
	 * text and space, so the bar over them still drags the window; they also
	 * never select on a drag.
	 *
	 * Size and corners (S33, lab switches): the controls are 36, 32 or 28px
	 * tall (`--lib-control`, the same at rest and docked, so nothing shifts),
	 * text 13px and icons 16px at every size, the side padding scaled
	 * (`TOOLBAR_PADDING`); corners a pill, 10px or 8px (`--lib-radius`).
	 * `PageFrame` sets both on the page's root.
	 *
	 * Style (S34b): Outline (a white Play, hairline borders) or Filled (no
	 * borders, the rest a faint fill). Play stays the app's white control
	 * with its solid icon in both: the user's reference was for the corners
	 * only (L53). The colours are the root's `--lib-*` properties; here Play
	 * reads `--lib-primary`, Shuffle and the field `--lib-fill`.
	 *
	 * Filter (S34d): the field, or a search button at the right group's left
	 * end. The button opens the same field (same input, shortcuts and Escape)
	 * leftwards over the free space between Shuffle and the right group: the
	 * field is laid over the button, anchored at its right edge, and only its
	 * width changes, so nothing in the row moves (Play, Shuffle and the right
	 * group keep their x and width). It opens to the field's 15rem, or to the
	 * whole free space when that is narrower: it covers the docked name, it
	 * never pushes. It stays open while it holds focus or text; leaving it
	 * empty closes it; Escape clears it, closes it and puts focus back on the
	 * button. Its width eases over 200ms (at once with reduced motion).
	 * `Ctrl+F` anywhere and `/` outside a field open it.
	 *
	 * Docked name (S34e, docking only, `docked`): once the page's title has
	 * scrolled out (`watch`, its last line), its name and meta fade into the
	 * free space after Shuffle, an ellipsis before the right group, gone
	 * while the opened filter covers it. The free space is a flex-1 box that
	 * is there in every mode, so the name takes no room and moves nothing;
	 * at rest it is not drawn (`DockedName`).
	 *
	 * Band over a backdrop (S36d, the playlist's, Scroll and docking only):
	 * the pinned block is opaque on the window's surface by default, which
	 * over a page backdrop reads as a black slab. `bandFill` replaces that
	 * surface (transparent, or a translucent veil), `bandFrost` blurs what
	 * passes under it (rows under a translucent band must stay unreadable),
	 * and `bandLayer` is drawn behind the controls, clipped to the band (the
	 * backdrop's colour at the band's height once it is stuck). None of them
	 * set: the band is exactly the library's. A page that keeps its band as
	 * the backdrop draws it (`toned` false) leaves the Toolbar tone off it.
	 *
	 * Glow (S43c, the playlist's Toolbar backdrop Hint, docking only): light
	 * from the docked cover, a soft oval of the playlist's colour centred on
	 * the cover (measured, `data-docked-cover`), `glow.strength` % of the
	 * colour there easing to nothing `glow.reach` px to either side and by
	 * the band's top and bottom (`GLOW_RISE`); the rest of the band stays
	 * neutral. Source Name (S44a): the oval is centred on the docked name's
	 * whole line (cover, name, meta, `data-docked-name`) and is half its
	 * width plus `glow.reach` wide each way, so it spans the line and fades
	 * out `glow.reach` past its ends; the line is watched, so the oval
	 * follows a rename or a narrower box. A second spot (S44b, `glow.spot`):
	 * the same oval at half the reach, centred on Play or on the right-hand
	 * group, in its own colour and strength, in the same layer (so it fades
	 * with the main one). A background on a layer over the band's layer and
	 * under its controls, so it takes no room. It shows exactly when the docked cover
	 * does (`nameShown`: never before the name and cover, nor while the
	 * opened filter or a lack of room hides them), fading in over 150ms that
	 * end with the name's 200ms (a 50ms delay, so it never runs ahead of the
	 * cover) and out over 150ms (so it is gone first).
	 */
	interface Props {
		mode: TitleMode;
		/** Fold: the list has scrolled, fold the title away. */
		collapsed?: boolean;
		empty: boolean;
		onPlay: () => void;
		onShuffle: () => void;
		/** Fold: the small title that grows into the toolbar. */
		label: string;
		/** The filter's name, its placeholder and tooltip ("Filter library"). */
		filterLabel: string;
		/** The filter's text. */
		query: string;
		/** The page's title block (heading, meta, whatever else it shows over the toolbar). */
		title: Snippet;
		/** The title block's last line: the docked name waits until it has scrolled out. */
		watch?: HTMLElement | null;
		/** Docking: the name and meta the band shows once the title is out (null: none). */
		docked?: { name: string; meta: string; cover?: string | null } | null;
		/** The right group after the filter. */
		tools: Snippet;
		/** Under the toolbar row, pinned with it (active filters). */
		strip?: Snippet;
		/** Scroll, docking: the pinned block's background instead of the window's surface. */
		bandFill?: string | null;
		/** Scroll, docking: blur what scrolls under the pinned block. */
		bandFrost?: boolean;
		/** Scroll, docking: drawn behind the pinned block's controls, clipped to it. */
		bandLayer?: Snippet;
		/** Scroll, Under the bar: the stuck band wears the Toolbar tone (default true). */
		toned?: boolean;
		/** Docking: the glow behind the docked cover (null: none). */
		glow?: BandGlow | null;
		/** Scroll: the list, after the pinned toolbar (a sticky toolbar needs the rows as siblings). */
		children?: Snippet;
		/** Scroll: the pinned block's height, px. */
		pinHeight?: number;
		/** Scroll: the title block's height, px. */
		titleHeight?: number;
		/** The title bar the page reaches under (S41): its height, the docked toolbar's right end, where the toolbar goes; "bar" implies Scroll. */
		dock?: Dock | null;
	}

	let {
		mode,
		collapsed = false,
		empty,
		onPlay,
		onShuffle,
		label,
		filterLabel,
		query = $bindable(),
		title,
		watch = null,
		docked = null,
		tools,
		strip,
		bandFill = null,
		bandFrost = false,
		bandLayer,
		toned = true,
		glow = null,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
	}: Props = $props();

	let field = $state<HTMLInputElement | null>(null);
	let searchButton = $state<HTMLButtonElement | null>(null);
	/** The free space between Shuffle and the right group, px. */
	let freeWidth = $state(0);
	/** Button: the field holds focus, or is being opened. */
	let searching = $state(false);
	/** Docking: the page's title has scrolled under the band. */
	let titleOut = $state(false);
	/** Docking: the band, the free space holding the docked name, and the docked cover's centre in the band, px. */
	let band = $state<HTMLElement | null>(null);
	let freeBox = $state<HTMLElement | null>(null);
	let coverAt = $state<{ x: number; y: number; half: number } | null>(null);
	let spotAt = $state<{ x: number; y: number } | null>(null);
	/** Docking: what the second spot is centred on. */
	let playButton = $state<HTMLButtonElement | null>(null);
	let toolsGroup = $state<HTMLElement | null>(null);

	const expandable = $derived(pageLook.filter === "button");
	const expanded = $derived(expandable && (searching || query !== ""));
	/** Up to the field's width, never past the free space (the button's own square and the gap before it count). */
	const openWidth = $derived(Math.min(SEARCH_WIDTH, freeWidth + GAP + pageLook.toolbarSize));
	/** Not as a bare ellipsis: the free space must hold the name at least (a field filter leaves ~25px at 1440). */
	const nameShown = $derived(titleOut && !expanded && freeWidth >= NAME_ROOM);

	/** The right panel's region reaches the window top (see Top spacing above): a setting, open or not. */
	const panelRaised = $derived(rightPanel.place === "bar");
	/** Dynamic shows the bar's backdrop only while the toolbar is stuck (S42a). */
	const shadeAlways = $derived(pageLook.barPresence === "always");

	/** The controls' height, the air over and under them in the 36px row at rest, and in the docked band, px. */
	const size = $derived(pageLook.toolbarSize);
	const slack = $derived((ROW - size) / 2);
	/** The bar the page reaches under, px (0: none); the toolbar docks in it ("bar") or sticks under it. */
	const bar = $derived(dock?.bar ?? 0);
	const docking = $derived(dock?.toolbar === "bar");
	const dockPad = $derived((bar - size) / 2);
	/** The title's top spacing under the bar, px (see Top spacing above); below 0 only the heading moves up. */
	const headTop = $derived(bar > 0 && shadeAlways ? ALWAYS_TOP : panelRaised ? -3 : 12);
	/** Pinned under the bar or folded up to it: the air over the toolbar's 36px row, px (S42b, d). */
	const pinTop = $derived(bar > 0 ? UNDER_AIR : Math.max(headTop, 0));

	/**
	 * The toolbar is stuck (S42a): Scroll and docking, its band has reached
	 * its sticky top (the bar's foot, or the window top when it docks); Fold,
	 * the title has folded it up to the bar; Fixed, never (it never moves).
	 * Scroll and docking watch a 1px probe at the band's place in the flow
	 * against the scroller shrunk by that top: the band sticks exactly when
	 * the probe passes above that line, so the bar's backdrop shows with the
	 * band, never as soon as the list leaves the top.
	 */
	let probe = $state<HTMLElement | null>(null);
	let pinned = $state(false);
	const stuck = $derived(mode === "fold" ? collapsed : mode === "fixed" ? false : pinned);
	const shadeShown = $derived(shadeAlways || stuck);
	/** Scroll, Under the bar, stuck: the band wears the Toolbar tone (S43a). */
	const tonedNow = $derived(toned && stuck && mode === "scroll" && !docking && bar > 0);
	const frame = pageFrame();

	$effect(() => {
		const node = probe;
		if (!node) {
			pinned = false;
			return;
		}
		const top = docking ? 0 : bar;
		const observer = new IntersectionObserver(
			([entry]) => {
				const line = entry.rootBounds?.top ?? -Infinity;
				pinned = !entry.isIntersecting && entry.boundingClientRect.top < line;
			},
			{ root: scrollParent(node), rootMargin: `${-top}px 0px 0px 0px` },
		);
		observer.observe(node);
		return () => observer.disconnect();
	});

	$effect(() => {
		if (!frame) return;
		frame.stuck = stuck;
		frame.docked = stuck && docking;
		frame.toned = tonedNow;
		return () => {
			frame.stuck = false;
			frame.docked = false;
			frame.toned = false;
		};
	});

	/**
	 * Watch the title's last line against the scroller: out once no pixel of
	 * it shows (a short list that cannot dock fully leaves the meta peeking,
	 * and the name would repeat it). The scroller reaches the window top, and
	 * the band only docks after the title has passed it (the title sits above
	 * the band in the flow), so the scroller's own edge is the line, not the
	 * band's.
	 */
	$effect(() => {
		if (!docking || !docked || !watch) {
			titleOut = false;
			return;
		}
		const observer = new IntersectionObserver(([entry]) => (titleOut = !entry.isIntersecting), {
			root: scrollParent(watch),
		});
		observer.observe(watch);
		return () => observer.disconnect();
	});

	/** The glow is drawn: docking, with a cover to come from. */
	const glowing = $derived(!!glow && docking && !!docked?.cover);

	/** The glow's source and the second spot's place: what the measuring below depends on. */
	const glowSource = $derived(glow?.source ?? "cover");
	const spotPlace = $derived(glow?.spot?.at ?? null);

	/**
	 * Where the glow's source sits in the band (its centre, and half its width
	 * for Name), and the second spot's centre: they move only with the band's,
	 * the free space's, the name line's or the right-hand group's size.
	 */
	$effect(() => {
		const outer = band;
		const inner = freeBox;
		const source = glowSource;
		const spotOn = spotPlace === "play" ? playButton : spotPlace === "tools" ? toolsGroup : null;
		if (!glowing || !outer || !inner) {
			coverAt = null;
			spotAt = null;
			return;
		}
		const line = inner.querySelector("[data-docked-name]");
		const measure = () => {
			const b = outer.getBoundingClientRect();
			const from = source === "name" ? line : inner.querySelector("[data-docked-cover]");
			if (from) {
				const c = from.getBoundingClientRect();
				coverAt = {
					x: c.left + c.width / 2 - b.left,
					y: c.top + c.height / 2 - b.top,
					half: source === "name" ? c.width / 2 : 0,
				};
			}
			if (spotOn) {
				const s = spotOn.getBoundingClientRect();
				spotAt = { x: s.left + s.width / 2 - b.left, y: s.top + s.height / 2 - b.top };
			} else {
				spotAt = null;
			}
		};
		const observer = new ResizeObserver(measure);
		observer.observe(outer);
		observer.observe(inner);
		if (source === "name" && line) observer.observe(line);
		if (spotOn) observer.observe(spotOn);
		return () => observer.disconnect();
	});

	/** One oval: the colour's share at its centre, easing to nothing at its edge. */
	function oval(colour: string, strength: number, width: number, x: number, y: number): string {
		const at = (k: number) => `color-mix(in srgb, ${colour} ${+(strength * k).toFixed(2)}%, transparent)`;
		return `radial-gradient(${+width.toFixed(2)}px ${bar * GLOW_RISE}px at ${x}px ${y}px, ${at(1)} 0%, ${at(0.55)} 35%, ${at(0.2)} 70%, transparent 100%)`;
	}

	/** The main oval (spanning the name line for Name), then the second spot at half the reach. */
	const glowImage = $derived.by(() => {
		if (!glow || !coverAt) return null;
		const main = oval(glow.colour, glow.strength, coverAt.half + glow.reach, coverAt.x, coverAt.y);
		if (!glow.spot || !spotAt) return main;
		return `${main}, ${oval(glow.spot.colour, glow.spot.strength, glow.reach / 2, spotAt.x, spotAt.y)}`;
	});

	async function focusField() {
		if (expandable && !expanded) {
			searching = true;
			await tick();
		}
		// The field rides in the sticky band: a plain focus() would scroll the list to its place in the flow.
		field?.focus({ preventScroll: true });
		field?.select();
	}

	/** Button: Escape clears the field, closes it and returns to the button. */
	function collapse() {
		query = "";
		searching = false;
		searchButton?.focus({ preventScroll: true });
	}

	/** `Ctrl+F` anywhere, `/` when not already typing: the filter, text selected. */
	function onkeydown(event: KeyboardEvent) {
		if (event.defaultPrevented) return;
		const ctrlF = (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "f";
		const slash = event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey;
		if (!ctrlF && !slash) return;
		if (slash) {
			const target = event.target as HTMLElement | null;
			if (target?.closest("input, textarea, select, [contenteditable]")) return;
		}
		event.preventDefault();
		focusField();
	}

	/** The bright control. One per screen, on the action everyone came for. Height, corners, padding, colours: `.control`, `.primary`. */
	const solid =
		"control primary inline-flex shrink-0 items-center gap-2 text-[13px] font-medium transition-opacity duration-quick ease-standard hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
	/** The others: a border (Outline) or a faint fill (Filled), `.quiet`. */
	const quiet =
		"control quiet inline-flex shrink-0 items-center gap-2 text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
</script>

<svelte:window {onkeydown} />

{#snippet actions()}
	<div class="flex shrink-0 items-center gap-2">
		<button type="button" class={solid} disabled={empty} onclick={onPlay} bind:this={playButton}>
			<Play class="size-4 fill-current" />
			Play
		</button>
		<button type="button" class="{quiet} shuffle" disabled={empty} aria-label="Shuffle" onclick={onShuffle}>
			<Shuffle class="size-4" />
			<span class="label">Shuffle</span>
		</button>
	</div>
{/snippet}

{#snippet filterField()}
	<div class="field relative">
		{#if expandable}
			<Search class="field-icon pointer-events-none absolute top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
		{:else}
			<ListFilter class="field-icon pointer-events-none absolute top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
		{/if}
		<input
			bind:this={field}
			bind:value={query}
			placeholder={filterLabel}
			aria-label={filterLabel}
			aria-keyshortcuts="Control+F /"
			title="{filterLabel} (Ctrl+F or /)"
			class="input w-full min-w-0 border border-input bg-transparent text-sm shadow-xs transition-[color,box-shadow] duration-quick ease-standard outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
			onfocus={() => {
				if (expandable) searching = true;
			}}
			onblur={() => (searching = false)}
			onkeydown={(e) => {
				if (e.key !== "Escape") return;
				if (expandable) {
					e.preventDefault();
					collapse();
				} else if (query !== "") {
					e.preventDefault();
					query = "";
				}
			}}
		/>
		{#if query !== ""}
			<button
				type="button"
				class="clear absolute top-1/2 grid size-6 -translate-y-1/2 place-items-center rounded-full text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground"
				aria-label="Clear filter"
				onclick={() => {
					query = "";
					field?.focus();
				}}
			>
				<X class="size-3.5" />
			</button>
		{/if}
	</div>
{/snippet}

{#snippet filter()}
	{#if expandable}
		<!-- The button keeps its square in the row; the field opens over it, leftwards. -->
		<div class="search" class:expanded style:--open-width="{openWidth}px">
			<button
				bind:this={searchButton}
				type="button"
				class="{quiet} search-button"
				aria-label={filterLabel}
				aria-keyshortcuts="Control+F /"
				aria-expanded={expanded}
				title="{filterLabel} (Ctrl+F or /)"
				tabindex={expanded ? -1 : 0}
				onclick={focusField}
			>
				<Search class="size-4" />
			</button>
			<div class="search-field">
				{@render filterField()}
			</div>
		</div>
	{:else}
		{@render filterField()}
	{/if}
{/snippet}

{#snippet bandBehind()}
	{#if bandLayer}
		<div class="band-layer" aria-hidden="true">
			{@render bandLayer()}
		</div>
	{/if}
{/snippet}

{#snippet toolbar()}
	<div class="toolbar flex items-center gap-2" style:--slack="{docking ? 0 : slack}px">
		{#if mode === "fold"}
			<span class="compact" aria-hidden="true"><span>{label}</span></span>
		{/if}

		{@render actions()}

		<!-- The free space: the opened filter's room, and the docked name's. -->
		<div class="free" bind:this={freeBox} bind:clientWidth={freeWidth}>
			{#if docking && docked}
				<DockedName name={docked.name} meta={docked.meta} cover={docked.cover} shown={nameShown} />
			{/if}
		</div>

		<div class="flex min-w-0 items-center gap-2" bind:this={toolsGroup}>
			{@render filter()}
			{@render tools()}
		</div>
	</div>

	{#if strip}
		<div class="mt-3">
			{@render strip()}
		</div>
	{/if}
{/snippet}

<!-- The bar's backdrop (S41b): sticky in the scroller (Scroll, docking) or over the head's top (Fold, Fixed). -->
<!-- Scroll, docking: at the band's place in the flow, 1px; it passes the band's sticky top as the band sticks (S42a). -->
{#snippet stuckProbe()}
	<div class="stuck-probe" bind:this={probe} aria-hidden="true"></div>
{/snippet}

{#snippet barShade()}
	{#if bar > 0}
		<div class="bar-shade" class:shown={shadeShown} style:--shade-height="{bar}px" aria-hidden="true"></div>
	{/if}
{/snippet}

{#if dock && docking}
	{@render barShade()}
	<div
		class="title-block docking"
		style:--head-top="{headTop}px"
		style:--bar="{dock.bar}px"
		style:--dock-pad="{dockPad}px"
		style:--slack="{slack}px"
		style:--pin-top="{pinTop}px"
		bind:clientHeight={titleHeight}
	>
		{@render title()}
	</div>
	{@render stuckProbe()}
	<div
		class="head pinned docked"
		class:stuck
		class:frost={bandFrost}
		style:--dock-pad="{dockPad}px"
		style:--dock-end="{dock.end}px"
		style:background={bandFill}
		bind:this={band}
		bind:clientHeight={pinHeight}
	>
		{@render bandBehind()}
		{#if glowing}
			<div class="band-glow" class:shown={nameShown && !!glowImage} style:background={glowImage} aria-hidden="true"></div>
		{/if}
		{@render toolbar()}
	</div>
	<div style:height="{dockGap(dock.bar)}px" aria-hidden="true"></div>
	{@render children?.()}
{:else if mode === "scroll"}
	{@render barShade()}
	<div
		class="title-block"
		style:--head-top="{headTop}px"
		style:--bar="{bar}px"
		style:--pin-top="{pinTop}px"
		bind:clientHeight={titleHeight}
	>
		{@render title()}
	</div>
	{@render stuckProbe()}
	<div
		class="head pinned"
		class:frost={bandFrost}
		style:--head-top="{headTop}px"
		style:--pin-top="{pinTop}px"
		style:top="{bar}px"
		style:background={bandFill}
		bind:clientHeight={pinHeight}
	>
		{@render bandBehind()}
		{#if bar > 0}
			<div class="band-tone" class:shown={tonedNow} aria-hidden="true"></div>
		{/if}
		{@render toolbar()}
	</div>
	{@render children?.()}
{:else}
	<div
		class="head"
		class:collapsed={mode === "fold" && collapsed}
		style:--head-top="{headTop}px"
		style:--bar="{bar}px"
		style:--pin-top="{pinTop}px"
	>
		{@render barShade()}
		<div class="title">
			<div class="title-inner">
				{@render title()}
			</div>
		</div>
		{@render toolbar()}
	</div>
{/if}

<style>
	.head {
		container: library-head / inline-size;
		display: flex;
		flex-direction: column;
		/*
		 * Fold, Fixed: the folded toolbar's air under the bar (S42b, d); the
		 * title moves itself to its own top spacing (`.title`). Scroll: the
		 * pinned toolbar's air (`.pinned`). A page whose row is taller than
		 * the controls' 36px (Search's field) lifts it by half the difference
		 * (`--pin-lift`), so its centre stays on the same line.
		 */
		padding: calc(var(--bar, 0px) + var(--pin-top) - var(--pin-lift, 0px)) 32px 16px;
	}

	/* Fold, Fixed: the bar's backdrop lies over the head's top. */
	.head:not(.pinned) {
		position: relative;
	}

	/* Scroll: the title block, the list's first content, under the bar (S41). With the pinned toolbar's own top padding it makes a 16px gap, as in the other modes. */
	.title-block {
		padding: calc(var(--bar, 0px) + max(var(--head-top), 0px)) 32px calc(16px - var(--pin-top) + var(--pin-lift, 0px));
	}

	/* Takes no room: the band that follows starts where it does. */
	.stuck-probe {
		height: 1px;
		margin-bottom: -1px;
		pointer-events: none;
	}

	/*
	 * The bar's backdrop (S41b): the window's surface and the hairline the
	 * player bar has, the bar's height. Scroll and docking: sticky at the
	 * scroller's top, over the rows and their sticky headings, under the
	 * pinned toolbar (3); it takes no room (the negative margin). Fold,
	 * Fixed: over the head's top padding. Dynamic: hidden until the toolbar
	 * sticks, then it fades in (S42a). The plain surface, never the Toolbar
	 * tone (S43a).
	 */
	.bar-shade {
		position: sticky;
		top: 0;
		z-index: 2;
		height: var(--shade-height);
		margin-bottom: calc(-1 * var(--shade-height));
		background: var(--window-surface, var(--background));
		box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--border) 60%, transparent);
		opacity: 0;
		pointer-events: none;
		transition: opacity 150ms var(--ease-standard);
	}

	.head > .bar-shade {
		position: absolute;
		inset: 0 0 auto;
		margin: 0;
	}

	.bar-shade.shown {
		opacity: 1;
		pointer-events: auto;
	}

	/*
	 * Docking: the bar's height over the title, so at rest it sits where it
	 * does under the bar; the band's top padding comes out of the gap under
	 * it (16px and the row's slack), so the toolbar does too (past a 68px
	 * bar the padding is more than the gap, and the gap stays 0). Not text to
	 * select: a drag on it while it passes under the bar moves the window.
	 */
	.title-block.docking {
		padding-bottom: max(0px, calc(16px + var(--slack) - var(--dock-pad)));
		cursor: default;
		user-select: none;
	}

	/*
	 * Scroll: pinned at the top of the scroller (under the bar: at its foot),
	 * full width so no row shows at its sides, opaque and above the rows
	 * (their `isolate` and the group headings' z-index stay under it; its
	 * popovers ride in its own stack). Its top padding is the air under the
	 * bar (S42b), which centres the toolbar on a card's tab row (S42d).
	 */
	.pinned {
		position: sticky;
		top: 0;
		z-index: 3;
		padding-top: calc(var(--pin-top) - var(--pin-lift, 0px));
		background: var(--background);
	}

	/*
	 * Docking: the band. Its row is the bar's height (the controls centred),
	 * the strip under it; at the window top it is the title bar row, on the
	 * window's own plain surface, as the bar's (S43a), so it reads as the bar
	 * and the bar keeps its colour. Its right end keeps the title bar's
	 * buttons (or a raised panel's place) clear.
	 */
	.pinned.docked {
		padding: var(--dock-pad) var(--dock-end) var(--dock-pad) 32px;
		background: var(--window-surface, var(--background));
	}

	/* Under the bar, stuck: the Toolbar tone over the band's surface and over any layer the page draws in it (S43a). */
	.band-tone {
		position: absolute;
		inset: 0;
		z-index: -1;
		background: var(--toolbar-tone);
		opacity: 0;
		pointer-events: none;
		transition: opacity 150ms var(--ease-standard);
	}

	.band-tone.shown {
		opacity: 1;
	}

	/* Docking, Hint: the cover's light over the band's layer, under its controls (S43c); out at once with the name, in only behind it. */
	.band-glow {
		position: absolute;
		inset: 0;
		z-index: -1;
		opacity: 0;
		pointer-events: none;
		transition: opacity 150ms var(--ease-standard);
	}

	.band-glow.shown {
		opacity: 1;
		transition-delay: 50ms;
	}

	/* Over a backdrop: what passes under a translucent band blurs past reading. */
	.pinned.frost {
		-webkit-backdrop-filter: blur(24px);
		backdrop-filter: blur(24px);
	}

	/* Behind the controls (the band is their stacking context), clipped to the band, never a target. */
	.band-layer {
		position: absolute;
		inset: 0;
		z-index: -2;
		overflow: hidden;
		pointer-events: none;
	}

	/*
	 * Rows to 0fr: the block folds to nothing without measuring its height.
	 * Its margin moves it from the toolbar's air to its own top spacing (the
	 * heading's pull below 0 is the heading's), and folds with it.
	 */
	.title {
		display: grid;
		grid-template-rows: 1fr;
		margin-top: calc(max(var(--head-top), 0px) - var(--pin-top) + var(--pin-lift, 0px));
		opacity: 1;
		transition:
			grid-template-rows 200ms var(--ease-standard),
			margin-top 200ms var(--ease-standard),
			opacity 160ms var(--ease-standard);
	}

	.title-inner {
		min-height: 0;
		overflow: hidden;
		/* The gap to the toolbar folds with the block. */
		padding-bottom: 16px;
		transition: padding-bottom 200ms var(--ease-standard);
	}

	.collapsed .title {
		grid-template-rows: 0fr;
		margin-top: 0;
		opacity: 0;
	}

	/* The padding would outlive the 0fr row and hold the toolbar 16px low. */
	.collapsed .title-inner {
		padding-bottom: 0;
	}

	/* The small title: columns to 1fr, so the toolbar slides over to make room. */
	.compact {
		display: grid;
		flex-shrink: 0;
		grid-template-columns: 0fr;
		margin-right: -8px;
		opacity: 0;
		font-size: 15px;
		font-weight: 600;
		white-space: nowrap;
		transition:
			grid-template-columns 200ms var(--ease-standard),
			opacity 160ms var(--ease-standard),
			margin-right 200ms var(--ease-standard);
	}

	.compact > span {
		min-width: 0;
		overflow: hidden;
	}

	.collapsed .compact {
		grid-template-columns: 1fr;
		margin-right: 8px;
		opacity: 1;
	}

	/* The 36px row at rest, the controls centred in it; in the band, no slack (its padding centres them). */
	.toolbar {
		padding-block: var(--slack);
	}

	/* Play, Shuffle, the search button: the toolbar's size and corners (S33). */
	.control {
		height: var(--lib-control);
		border-radius: var(--lib-radius);
		padding-inline: var(--lib-pad);
	}

	/* Colours from the root's style (S34b). */
	.primary {
		background: var(--lib-primary);
		color: var(--lib-primary-fg);
	}

	.quiet {
		border: 1px solid var(--lib-border);
		background: var(--lib-fill);
	}

	.quiet:hover {
		background: var(--lib-fill-hover);
	}

	.quiet:active {
		background: var(--lib-fill-open);
	}

	/* Takes what the row leaves (basis 0, so it never pushes the right group); holds the docked name. */
	.free {
		position: relative;
		flex: 1 1 0;
		min-width: 0;
		align-self: stretch;
	}

	.field {
		flex: 0 1 15rem;
		min-width: 10rem;
	}

	/* The icon at the pills' start padding, the text 8px past it; the clear button as far from the end as from the top. */
	.field :global(.field-icon) {
		left: var(--field-icon, var(--lib-pad-start));
	}

	.input {
		height: var(--lib-control);
		border-radius: var(--lib-radius);
		padding-right: var(--lib-control);
		padding-left: calc(var(--field-icon, var(--lib-pad-start)) + 24px);
	}

	/*
	 * Filled (S34b): no border, the faint fill, a step more under the pointer
	 * and another while typing. A text field always matches `:focus-visible`,
	 * so the outline style's 3px ring showed on every open of the search
	 * button and read as a heavy white frame against the fills: here focus is
	 * the deeper fill, the caret and a 1px inset line instead.
	 */
	:global(.library.filled) .input {
		border-color: transparent;
		background: var(--lib-fill);
	}

	:global(.library.filled) .input:hover {
		background: var(--lib-fill-hover);
	}

	:global(.library.filled) .input:focus {
		background: var(--lib-fill-open);
	}

	:global(.library.filled) .input:focus-visible {
		border-color: transparent;
		box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
	}

	/* The search button (S34d): a square in the row, the field's anchor. */
	.search {
		position: relative;
		flex-shrink: 0;
		width: var(--lib-control);
		height: var(--lib-control);
	}

	.search-button {
		width: var(--lib-control);
		justify-content: center;
		padding-inline: 0;
	}

	/*
	 * The field, laid over the button and anchored at its right edge: closed
	 * it is the button's square (hidden, so it takes no focus), open it grows
	 * leftwards. Its icon sits where the button's does, so it slides out of
	 * the button as the field opens. Hidden only once it has closed.
	 */
	.search-field {
		position: absolute;
		top: 0;
		right: 0;
		width: var(--lib-control);
		visibility: hidden;
		--field-icon: calc((var(--lib-control) - 16px) / 2);
		transition:
			width 200ms var(--ease-standard),
			visibility 0s linear 200ms;
	}

	.search-field .field {
		min-width: 0;
	}

	.expanded .search-field {
		width: var(--open-width);
		visibility: visible;
		transition: width 200ms var(--ease-standard);
	}

	.clear {
		right: calc((var(--lib-control) - 24px) / 2);
	}

	@container library-head (max-width: 720px) {
		.toolbar :global(.label) {
			display: none;
		}

		.shuffle {
			padding-inline: var(--lib-pad-end);
		}
	}

	/* Wrapping is the last resort, below what icon-only can hold. */
	@container library-head (max-width: 560px) {
		.toolbar {
			flex-wrap: wrap;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.band-glow,
		.band-glow.shown {
			transition-duration: 1ms;
			transition-delay: 0s;
		}

		.title,
		.title-inner,
		.compact,
		.search-field,
		.expanded .search-field {
			transition-duration: 1ms;
			transition-delay: 0s;
		}
	}
</style>
