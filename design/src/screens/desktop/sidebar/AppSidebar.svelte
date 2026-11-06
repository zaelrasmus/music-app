<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import ChevronsLeft from "@lucide/svelte/icons/chevrons-left";
	import HardDrive from "@lucide/svelte/icons/hard-drive";
	import History from "@lucide/svelte/icons/history";
	import Library from "@lucide/svelte/icons/library";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Pin from "@lucide/svelte/icons/pin";
	import Search from "@lucide/svelte/icons/search";
	import Settings from "@lucide/svelte/icons/settings";
	import { onMount, untrack, type Component } from "svelte";
	import { player } from "../../../data/player.svelte";
	import { playlists } from "../../../data/playlists";
	import { TRACK_COUNT } from "../../../data/tracks";
	import { fullscreen } from "../../fullscreen/fullscreen.svelte";
	import { reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import { playlistCover } from "../playlist/covers.svelte";
	import PlaylistFlyout from "./PlaylistFlyout.svelte";
	import PlaylistListMenu from "./PlaylistListMenu.svelte";
	import {
		CACHE_LIMIT_GB,
		ICON_WIDTH,
		KIND_LABELS,
		MAX_WIDTH,
		MIN_WIDTH,
		sidebar,
		type PlaylistOrder,
		type PlaylistShow,
		type View,
	} from "./sidebar.svelte";
	import SidebarRow from "./SidebarRow.svelte";

	/**
	 * The sidebar in three modes (expanded, icons, hidden), drawn two ways; the
	 * user picks one in Settings → Appearance ("Sidebar icons"), the lab panel
	 * too ("Sidebar" → Direction):
	 *
	 * - A Continuity ("Top"): one column that only changes width. The nav sits
	 *   at the top in every mode and the rail is the expanded sidebar with its
	 *   labels clipped off, pinned playlists included (as covers).
	 * - B Calm centre ("Centered"): the rail is the nav alone, centred
	 *   vertically; a translate glides it between the top and the centre while
	 *   the width animates and the labels and the pins fade.
	 *
	 * Both: no border and no panel (one surface with the window), every row
	 * the same anatomy (`SidebarRow`), and the content held at the expanded
	 * width while the container animates, so there is no swap of trees.
	 *
	 * Playlists: in a region that scrolls on its own (the nav never scrolls
	 * away). Expanded, the section heading is a menu (`PlaylistListMenu`): show
	 * the pinned ones or all playlists, sort them, group all of them by kind.
	 * The rail always shows the pins in pin order (A) or nothing (B); its
	 * Playlists icon opens a flyout with every playlist (`PlaylistFlyout`), so
	 * there is one way to playlists, not two.
	 *
	 * Rhythm (S26): the playing source's row (Library, or the playing
	 * playlist, expanded or as a rail cover) carries the playing track row's
	 * backdrop inside its rounded box, on hover or always (lab "Spectrum"),
	 * at the player bar's Rhythm strength, cleared behind its label and
	 * count (`SidebarRow`). The rows keep their counts (S23b's playing marks
	 * are gone, and S25c's foot backdrop with them).
	 *
	 * Foot (S39): Settings, gear and label, in the nav's row style (lab
	 * "Settings": Foot, the default; List puts it back in the nav). The cache
	 * meter shows above it only when the cache is nearly full (lab "Cache":
	 * Near full, the default; Always is the meter as it was). The "Recently
	 * played" nav item is a lab option, off by default: the right panel's
	 * Recently played is the full history. Ctrl+, opens Settings in every mode,
	 * hidden included.
	 */

	let { view = $bindable("library") }: { view?: View } = $props();

	type Item = {
		view: View;
		label: string;
		icon: Component<{ class?: string; "stroke-width"?: number }>;
		/** A quiet number on the right; absent rather than zero when empty. */
		count?: number;
	};

	const items = $derived<Item[]>([
		{ view: "library", label: "Library", icon: Library, count: TRACK_COUNT },
		{ view: "search", label: "Search", icon: Search },
		{ view: "playlists", label: "Playlists", icon: ListMusic, count: playlists.length },
		...(sidebar.history
			? [{ view: "history" as const, label: "Recently played", icon: History, count: player.played.length || undefined }]
			: []),
		...(sidebar.settingsPlace === "list" ? [{ view: "settings" as const, label: "Settings", icon: Settings }] : []),
	]);

	// --- What the playlist region lists ------------------------------------
	//
	// The rail shows pins in pin order whatever the menu says; expanded follows
	// the menu. A change of list (a menu choice, or A collapsing to the rail)
	// crossfades: out, swap, in. Pins changing inside the same list (pinned
	// from the flyout) update in place.

	type ListSpec = { show: PlaylistShow; sort: PlaylistOrder; grouped: boolean };

	const menuSpec = $derived<ListSpec>({ show: sidebar.show, sort: sidebar.effectiveSort, grouped: sidebar.grouped });
	const wanted = $derived<ListSpec>(
		// B's rail hides the region, so it keeps the expanded list: nothing to swap.
		sidebar.direction === "continuity" &&
			(sidebar.mode === "icons" || (sidebar.mode === "hidden" && sidebar.lastVisible === "icons"))
			? { show: "pinned", sort: "pins", grouped: false }
			: menuSpec,
	);
	const specKey = (spec: ListSpec) => `${spec.show} ${spec.sort} ${spec.show === "all" && spec.grouped}`;

	let shown = $state<ListSpec>(untrack(() => wanted));
	let swapping = $state(false);
	let swapTimer = 0;
	const swapMs = $derived(reducedMotion.current ? 60 : 90);

	$effect(() => {
		const next = wanted;
		untrack(() => {
			clearTimeout(swapTimer);
			if (specKey(next) === specKey(shown)) {
				swapping = false;
				return;
			}
			if (!ready) {
				shown = next;
				return;
			}
			swapping = true;
			swapTimer = window.setTimeout(() => {
				shown = next;
				swapping = false;
				scroller?.scrollTo({ top: 0 });
			}, swapMs);
		});
	});

	const sections = $derived(sidebar.list(shown.show, shown.sort, shown.grouped));
	const listedCount = $derived(sections.reduce((n, section) => n + section.items.length, 0));
	/** Pin marks only where unpinned rows sit beside the pinned ones. */
	const markPins = $derived(shown.show === "all");

	/** The lab has no cache; its fake reading comes from the lab's "Cache used" slider. */
	const cache = $derived({
		used: `${sidebar.cacheUsed} GB`,
		limit: `${CACHE_LIMIT_GB} GB`,
		fraction: sidebar.cacheUsed / CACHE_LIMIT_GB,
	});
	/** Near full only warns: the meter stays out of the way until it is worth acting on. */
	const cacheShown = $derived(sidebar.cacheShow === "always" || sidebar.cacheNearFull);
	const cacheWarning = $derived(sidebar.cacheShow === "near" && sidebar.cacheNearFull);
	const settingsInFoot = $derived(sidebar.settingsPlace === "foot");

	const hidden = $derived(sidebar.mode === "hidden");
	const calm = $derived(sidebar.direction === "calm");
	/** The rail's shape, kept while it hides from the rail so nothing reflows on the way out. */
	const rail = $derived(sidebar.mode === "icons" || (hidden && sidebar.lastVisible === "icons"));
	/** Tooltips and the flyout only while the rail is actually showing. */
	const railShown = $derived(sidebar.mode === "icons");

	// Motion. Reduced motion: no width animation and no glide, only a short fade.
	const ms = $derived(reducedMotion.current ? 0 : sidebar.duration);
	const widthMs = $derived(sidebar.resizing && !sidebar.snapping ? 0 : ms);
	const fadeMs = $derived(reducedMotion.current ? 100 : Math.round(sidebar.duration * 0.6));

	/** A clips its labels away; B also fades them, since its rows are on the move. */
	const labelOpacity = $derived(calm && rail ? 0 : 1);
	/** B's rail is the nav alone. */
	const pinsShown = $derived(!(calm && rail));

	/** Rows are as wide as the expanded column, minus its 10px gutters. */
	const contentWidth = $derived(sidebar.width - 20);

	/** The heading's hairline starts 8px after the word and its chevron. */
	let headingWidth = $state(0);
	const ruleLeft = $derived(headingWidth + 6);

	// --- B's glide ----------------------------------------------------------

	/** The column above the footer, and the nav in it (12px top padding included). */
	let areaHeight = $state(0);
	let navHeight = $state(0);

	/**
	 * No glide until the first layout is measured: B starting in the rail
	 * should not slide into place. Two frames, because a frame runs its rAF
	 * callbacks before ResizeObserver.
	 */
	let ready = $state(false);
	onMount(() => {
		let frame = requestAnimationFrame(() => (frame = requestAnimationFrame(() => (ready = true))));
		return () => cancelAnimationFrame(frame);
	});

	/** B centres the nav while it is a rail, and stays centred while it hides from one. */
	const glide = $derived(calm && rail ? Math.max(0, Math.round((areaHeight - (navHeight - 12)) / 2) - 12) : 0);

	// --- The pins region: scrolls, with soft edges where there is more ------

	let scroller = $state<HTMLElement | null>(null);
	let moreAbove = $state(false);
	let moreBelow = $state(false);

	function measureScroll() {
		if (!scroller) return;
		moreAbove = scroller.scrollTop > 1;
		moreBelow = scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight - 1;
	}

	$effect(() => {
		if (!scroller) return;
		const observer = new ResizeObserver(measureScroll);
		observer.observe(scroller);
		if (scroller.firstElementChild) observer.observe(scroller.firstElementChild);
		return () => observer.disconnect();
	});

	const FADE = 20;
	const scrollMask = $derived(
		`linear-gradient(to bottom, ${moreAbove ? "transparent" : "#000"} 0, #000 ${FADE}px, #000 calc(100% - ${FADE}px), ${moreBelow ? "transparent" : "#000"} 100%)`,
	);

	// --- Rail tooltips ------------------------------------------------------

	let aside = $state<HTMLElement | null>(null);
	/** Drawn outside the clipping column, so it is not cut off at the rail's edge. */
	let tip = $state<{ text: string; y: number } | null>(null);
	let tipText = $state("");

	function showTip(row: HTMLElement | null, text: string) {
		if (!row || !aside || !railShown) {
			tip = null;
			return;
		}
		const r = row.getBoundingClientRect();
		const a = aside.getBoundingClientRect();
		tip = { text, y: r.top + r.height / 2 - a.top };
		tipText = text;
	}

	// --- Resizing (the app's edge, measured from the sidebar's own left) ----

	let handle = $state<HTMLDivElement | null>(null);

	function startResize(event: PointerEvent) {
		handle?.setPointerCapture(event.pointerId);
		sidebar.resizing = true;
		tip = null;
		closeFlyout(false);
		event.preventDefault();
	}

	function moveResize(event: PointerEvent) {
		if (!sidebar.resizing || !aside) return;
		sidebar.drag(event.clientX - aside.getBoundingClientRect().left);
	}

	function endResize(event: PointerEvent) {
		if (!sidebar.resizing) return;
		handle?.releasePointerCapture(event.pointerId);
		sidebar.commit();
	}

	function keyResize(event: KeyboardEvent) {
		const step = event.shiftKey ? 32 : 8;
		if (event.key === "ArrowLeft") sidebar.drag(sidebar.effectiveWidth - step);
		else if (event.key === "ArrowRight") sidebar.drag(sidebar.effectiveWidth + step);
		else if (event.key === "Home") sidebar.reset();
		else return;
		event.preventDefault();
		sidebar.commit();
	}

	function go(target: View, playlist: number | null = null) {
		view = target;
		sidebar.openPlaylist = playlist;
	}

	// --- The playlists flyout, from the rail's Playlists icon ---------------
	//
	// Icons mode only; expanded shows the pins and its Playlists row only
	// navigates.
	//
	// Hover (the lab's default): resting on the icon for OPEN_DELAY opens the
	// flyout without taking focus; leaving icon, bridge and flyout for
	// CLOSE_GRACE closes it, and coming back in time cancels that. A click on
	// the icon (Enter, Space) navigates to Playlists, as everywhere else.
	// Click: a click (Enter, Space) toggles the flyout; its footer navigates.
	// Either way ArrowRight on the focused icon opens it from the keyboard.
	// Opened by click or key it is "sticky": the search takes focus, and only
	// Escape, a click outside or a choice closes it, returning focus to the
	// icon. Typing in a hover-opened flyout makes it sticky too.

	const OPEN_DELAY = 150;
	const CLOSE_GRACE = 300;

	let trigger = $state<HTMLButtonElement | null>(null);
	let flyout = $state<ReturnType<typeof PlaylistFlyout> | null>(null);
	let flyoutOpen = $state(false);
	/** Opened by a click or a key (true), or by resting the pointer (false). */
	let sticky = $state(false);
	/** The hover intent timer is running: the icon's tooltip holds back. */
	let pending = $state(false);
	let anchor = $state({ top: 0, bottom: 0, right: 0 });
	let asideHeight = $state(0);
	let openTimer = 0;
	let closeTimer = 0;

	const hoverOpens = $derived(sidebar.flyoutOpensOn === "hover");

	function cancelOpen() {
		clearTimeout(openTimer);
		pending = false;
	}

	function openFlyout(asSticky: boolean, focus: boolean) {
		cancelOpen();
		clearTimeout(closeTimer);
		if (!trigger || !aside || !railShown) return;
		const t = trigger.getBoundingClientRect();
		const a = aside.getBoundingClientRect();
		anchor = { top: t.top - a.top, bottom: t.bottom - a.top, right: t.right - a.left };
		flyoutOpen = true;
		sticky = asSticky;
		tip = null;
		if (focus) void flyout?.focusSearch();
	}

	function closeFlyout(returnFocus: boolean) {
		cancelOpen();
		clearTimeout(closeTimer);
		if (!flyoutOpen) return;
		flyoutOpen = false;
		if (returnFocus && sticky) trigger?.focus({ preventScroll: true });
	}

	/** The Playlists row's click (and Enter, Space). */
	function playlistsClick() {
		if (railShown && !hoverOpens) {
			if (flyoutOpen) closeFlyout(true);
			else openFlyout(true, true);
			return;
		}
		closeFlyout(false);
		go("playlists");
	}

	function playlistsKey(event: KeyboardEvent) {
		if (!railShown || event.key !== "ArrowRight") return;
		event.preventDefault();
		openFlyout(true, true);
	}

	function playlistsHover(inside: boolean) {
		if (!railShown || !hoverOpens) return;
		if (inside) {
			clearTimeout(closeTimer);
			if (!flyoutOpen) {
				cancelOpen();
				pending = true;
				openTimer = window.setTimeout(() => openFlyout(false, false), OPEN_DELAY);
			}
		} else {
			cancelOpen();
			closeSoon();
		}
	}

	/** The icon's tooltip, never on top of its own flyout (open or about to open). */
	function playlistsTip(row: HTMLElement | null, label: string) {
		showTip(flyoutOpen || pending ? null : row, hoverOpens ? `${label} · → to browse` : label);
	}

	function flyoutHover(inside: boolean) {
		if (inside) clearTimeout(closeTimer);
		else closeSoon();
	}

	function closeSoon() {
		if (!flyoutOpen || sticky) return;
		clearTimeout(closeTimer);
		closeTimer = window.setTimeout(() => closeFlyout(false), CLOSE_GRACE);
	}

	function pick(id: number | null) {
		go("playlists", id);
		closeFlyout(true);
	}

	// --- The heading's list menu (expanded only) ---------------------------

	let listMenu = $state<ReturnType<typeof PlaylistListMenu> | null>(null);
	let headingButton = $state<HTMLButtonElement | null>(null);
	let menuOpen = $state(false);
	let menuAnchor = $state({ left: 0, top: 0 });

	function openMenu() {
		if (!headingButton || !aside || rail) return;
		const b = headingButton.getBoundingClientRect();
		const a = aside.getBoundingClientRect();
		menuAnchor = { left: b.left - a.left - 4, top: b.bottom - a.top + 4 };
		menuOpen = true;
		void listMenu?.focusFirst();
	}

	function closeMenu(returnFocus: boolean) {
		if (!menuOpen) return;
		menuOpen = false;
		if (returnFocus) headingButton?.focus({ preventScroll: true });
	}

	function headingKey(event: KeyboardEvent) {
		if (event.key !== "ArrowDown") return;
		event.preventDefault();
		openMenu();
	}

	// Collapsing takes the heading away: the menu goes with it.
	$effect(() => {
		if (rail) untrack(() => closeMenu(false));
	});

	function onkeydown(event: KeyboardEvent) {
		if (event.key === "Escape" && flyoutOpen) {
			event.preventDefault();
			closeFlyout(true);
			return;
		}
		// Ctrl+, (Cmd+, on a Mac), the desktop convention for preferences: it
		// opens Settings wherever Settings sits, and with the sidebar hidden.
		// Not under the fullscreen player, which would hide the view it opens.
		if ((event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key === ",") {
			if (fullscreen.open) return;
			event.preventDefault();
			closeFlyout(false);
			go("settings");
		}
	}

	function onpointerdown(event: PointerEvent) {
		if (!flyoutOpen) return;
		const target = event.target as Element | null;
		// The lab panel is not the app: tweaking it keeps the flyout open.
		if (flyout?.contains(target) || trigger?.contains(target) || target?.closest("[data-lab-chrome]")) return;
		closeFlyout(false);
	}

	// A mode or direction change moves the icon: close rather than chase it.
	let lastLayout = `${sidebar.mode} ${sidebar.direction}`;
	$effect(() => {
		const layout = `${sidebar.mode} ${sidebar.direction}`;
		if (layout === lastLayout) return;
		lastLayout = layout;
		untrack(() => closeFlyout(false));
	});

	// `?sidebarFlyout=1`: open on load, for screenshots, once B's glide has settled.
	let openedOnLoad = false;
	$effect(() => {
		if (!ready || openedOnLoad || !sidebar.flyoutOnLoad) return;
		openedOnLoad = true;
		untrack(() => openFlyout(true, false));
	});

	onMount(() => () => {
		clearTimeout(openTimer);
		clearTimeout(closeTimer);
	});
</script>

<svelte:window {onkeydown} {onpointerdown} />

<aside
	bind:this={aside}
	bind:clientHeight={asideHeight}
	class="relative z-10 shrink-0"
	style:width="{sidebar.effectiveWidth}px"
	style:transition="width {widthMs}ms var(--ease-standard)"
	aria-label="Main"
	aria-hidden={hidden}
	inert={hidden}
>
	<!-- The clip: the column inside keeps its expanded width while this one animates. -->
	<div class="absolute inset-0 overflow-hidden">
		<div class="flex h-full flex-col" style:width="{sidebar.width}px">
			<div class="relative flex min-h-0 flex-1 flex-col" bind:clientHeight={areaHeight}>
				<!-- The nav never scrolls; in B's rail it glides to the centre. -->
				<nav
					class="relative z-10 flex shrink-0 flex-col gap-1 px-2.5 pt-3"
					bind:clientHeight={navHeight}
					style:transform="translateY({glide}px)"
					style:transition={ready ? `transform ${ms}ms var(--ease-standard)` : "none"}
				>
					{#each items as item (item.view)}
						{@const current = view === item.view}
						{@const isPlaylists = item.view === "playlists"}
						<SidebarRow
							bind:element={() => (isPlaylists ? trigger : null), (el) => isPlaylists && (trigger = el)}
							label={item.label}
							{current}
							engaged={isPlaylists && flyoutOpen}
							spectrum={item.view === "library" && player.isPlayingFrom("library")}
							{rail}
							{contentWidth}
							{widthMs}
							{labelOpacity}
							labelMs={fadeMs}
							popup={isPlaylists && railShown && !hoverOpens ? { open: flyoutOpen } : undefined}
							keyshortcuts={isPlaylists && railShown ? "ArrowRight" : undefined}
							onclick={isPlaylists ? playlistsClick : () => go(item.view)}
							onhover={isPlaylists ? playlistsHover : undefined}
							onkeydown={isPlaylists ? playlistsKey : undefined}
							ontip={isPlaylists ? playlistsTip : showTip}
						>
							{#snippet lead()}
								<span class="relative grid place-items-center" style:width="40px" style:height="40px">
									<item.icon class="size-[19px] shrink-0" stroke-width={current ? 2.2 : 1.8} />
								</span>
							{/snippet}
							<span class="min-w-0 flex-1 truncate text-[13px] {current ? 'font-medium' : ''}" data-rhythm-quiet>{item.label}</span>
							{#if item.count !== undefined}
								<span class="shrink-0 text-[11px] text-muted-foreground tabular-nums" data-rhythm-quiet>
									{item.count.toLocaleString("en-US")}
								</span>
							{/if}
						</SidebarRow>
					{/each}
				</nav>

				<!-- Pinned playlists: A's rail and every expanded sidebar. -->
				<div
					class="flex min-h-0 flex-1 flex-col"
					style:opacity={pinsShown ? 1 : 0}
					style:transition="opacity {fadeMs}ms var(--ease-standard)"
					inert={!pinsShown}
				>
					<!--
					  The heading folds into the hairline: in the rail the word fades
					  and the rule slides under the covers' centre, so the row keeps
					  its height and nothing below it moves.
					-->
					<div class="relative mx-2.5 mt-1 h-7 shrink-0" style:width="{contentWidth}px">
						<!-- Expanded, the heading opens the list menu: quiet until hovered. -->
						<h2
							bind:clientWidth={headingWidth}
							class="absolute top-1/2 left-0 -translate-y-1/2 {rail ? 'pointer-events-none' : ''}"
							style:opacity={rail ? 0 : 1}
							style:transition="opacity {Math.round(fadeMs / 2)}ms var(--ease-standard)"
						>
							<button
								bind:this={headingButton}
								type="button"
								class="group/heading flex h-6 items-center gap-1 rounded-md px-1 text-[10px] font-semibold tracking-[0.08em] uppercase transition-colors duration-quick ease-standard hover:bg-foreground/[0.05] hover:text-foreground focus-visible:ring-1 focus-visible:ring-ring/50 focus-visible:outline-none {menuOpen
									? 'bg-foreground/[0.05] text-foreground'
									: 'text-muted-foreground'}"
								aria-haspopup="menu"
								aria-expanded={menuOpen}
								tabindex={rail ? -1 : 0}
								onclick={() => (menuOpen ? closeMenu(false) : openMenu())}
								onkeydown={headingKey}
							>
								{sidebar.show === "all" ? "Playlists" : "Pinned"}
								<ChevronDown
									class="size-3 transition-[opacity,rotate] duration-quick ease-standard group-hover/heading:opacity-100 group-focus-visible/heading:opacity-100 {menuOpen
										? 'rotate-180 opacity-100'
										: 'opacity-40'}"
									stroke-width={2.2}
									aria-hidden="true"
								/>
							</button>
						</h2>
						<span
							class="absolute top-1/2 h-px bg-border"
							style:left={rail ? "2px" : `${ruleLeft}px`}
							style:width={rail ? "36px" : `${contentWidth - ruleLeft}px`}
							style:opacity={rail && sidebar.pins.length === 0 ? 0 : 1}
							style:transition="left {widthMs}ms var(--ease-standard), width {widthMs}ms var(--ease-standard), opacity {fadeMs}ms var(--ease-standard)"
						></span>
					</div>

					<!-- Only this region scrolls; its edges soften where there is more. -->
					<div
						bind:this={scroller}
						class="min-h-0 flex-1 overflow-x-hidden overflow-y-auto pb-2 {rail
							? '[scrollbar-width:none]'
							: '[scrollbar-width:thin]'}"
						style:mask-image={scrollMask}
						onscroll={measureScroll}
					>
						<div
							class="flex flex-col px-2.5"
							style:opacity={swapping ? 0 : 1}
							style:transition="opacity {swapMs}ms var(--ease-standard)"
						>
							{#each sections as section (section.kind ?? "all")}
								{#if section.kind}
									<h3
										class="truncate px-1 pt-2 pb-1 text-[11px] font-medium whitespace-nowrap text-muted-foreground"
										style:width="{contentWidth}px"
									>
										{KIND_LABELS[section.kind]}
									</h3>
								{/if}
								<ul class="flex flex-col gap-0.5">
									{#each section.items as { playlist, pinned }, index (playlist.id)}
										{@const current = view === "playlists" && sidebar.openPlaylist === playlist.id}
										{@const firstUnpinned = markPins && !pinned && index > 0 && section.items[index - 1].pinned}
										<li class={firstUnpinned ? "mt-1.5" : ""}>
											<SidebarRow
												label={markPins && pinned ? `${playlist.name}, pinned` : playlist.name}
												{current}
												fill={false}
												spectrum={player.isPlayingFrom("playlist", playlist.id)}
												{rail}
												{contentWidth}
												{widthMs}
												{labelOpacity}
												labelMs={fadeMs}
												onclick={() => go("playlists", playlist.id)}
												ontip={(row) => showTip(row, playlist.name)}
											>
												{#snippet lead()}
													<span class="relative grid place-items-center" style:width="40px" style:height="40px">
														<span
															class="size-8 shrink-0 rounded-md shadow-sm outline-offset-2 {current
																? 'outline-[1.5px] outline-foreground/70 outline-solid'
																: ''}"
															style:background={playlistCover(playlist.name)}
														></span>
													</span>
												{/snippet}
												<span class="min-w-0 flex-1 truncate text-[13px] {current ? 'font-medium' : ''}" data-rhythm-quiet>
													{playlist.name}
												</span>
												{#if markPins && pinned}
													<Pin class="size-3 shrink-0 fill-current text-muted-foreground/80" stroke-width={1.8} />
												{/if}
												<span class="shrink-0 text-[11px] text-muted-foreground tabular-nums" data-rhythm-quiet>
													{playlist.trackIds.length}
												</span>
											</SidebarRow>
										</li>
									{/each}
								</ul>
							{/each}

							{#if listedCount === 0}
								<!-- Expanded only: an empty rail says nothing. -->
								<p
									class="px-1 text-[11px] leading-5 whitespace-nowrap text-muted-foreground"
									style:width="{contentWidth}px"
									style:opacity={rail ? 0 : 1}
									style:transition="opacity {fadeMs}ms var(--ease-standard)"
								>
									Pin playlists to keep them here.
								</p>
							{/if}
						</div>
					</div>
				</div>
			</div>

			<div class="flex shrink-0 flex-col gap-1 px-2.5 pt-1 pb-2.5">
				{#if cacheWarning}
					<!--
					  Near full (S39b): a warning, so it says what is wrong; the
					  destructive tone is on the bar's fill only, the words stay in
					  the black and white identity. Opens Settings, where the cache is.
					-->
					<SidebarRow
						label="Cache almost full, {sidebar.cacheUsed} of {cache.limit}. Open Settings"
						height={44}
						{rail}
						{contentWidth}
						{widthMs}
						{labelOpacity}
						labelMs={fadeMs}
						onclick={() => go("settings")}
						ontip={(row) => showTip(row, `Cache almost full · ${sidebar.cacheUsed} of ${cache.limit}`)}
					>
						{#snippet lead()}
							<!-- The rail clips the bar away: a dot of the same tone says it there. -->
							<span class="cache-lead">
								<HardDrive class="size-4" stroke-width={1.8} />
								<span class="cache-dot" style:opacity={rail ? 1 : 0}></span>
							</span>
						{/snippet}
						<span class="flex min-w-0 flex-1 flex-col gap-1.5">
							<span class="flex items-center gap-2 text-[11px]">
								<span class="flex-1 truncate font-medium text-foreground">Cache almost full</span>
								<span class="shrink-0 text-muted-foreground tabular-nums">{sidebar.cacheUsed} of {cache.limit}</span>
							</span>
							<span class="h-1 overflow-hidden rounded-full bg-muted">
								<span class="cache-fill-warning block h-full rounded-full" style:width="{cache.fraction * 100}%"></span>
							</span>
						</span>
					</SidebarRow>
				{:else if cacheShown}
					<!-- Storage: the one number behind the offline badges, as in the app. -->
					<SidebarRow
						label="Cache, {cache.used} of {cache.limit}"
						height={44}
						{rail}
						{contentWidth}
						{widthMs}
						{labelOpacity}
						labelMs={fadeMs}
						onclick={() => go("settings")}
						ontip={showTip}
					>
						{#snippet lead()}
							<HardDrive class="size-4" stroke-width={1.8} />
						{/snippet}
						<span class="flex min-w-0 flex-1 flex-col gap-1.5">
							<span class="flex items-center text-[11px] text-muted-foreground">
								<span class="flex-1 truncate">Cache</span>
								<span class="tabular-nums">{cache.used}</span>
							</span>
							<span class="h-1 overflow-hidden rounded-full bg-muted">
								<span class="block h-full rounded-full bg-foreground/45" style:width="{cache.fraction * 100}%"></span>
							</span>
						</span>
					</SidebarRow>
				{/if}

				{#if settingsInFoot}
					<!-- Settings at the foot (S39a): the nav's row, current while Settings is open. -->
					{@const current = view === "settings"}
					<SidebarRow
						label="Settings"
						{current}
						{rail}
						{contentWidth}
						{widthMs}
						{labelOpacity}
						labelMs={fadeMs}
						keyshortcuts="Control+,"
						onclick={() => go("settings")}
						ontip={(row) => showTip(row, "Settings · Ctrl+,")}
					>
						{#snippet lead()}
							<span class="relative grid place-items-center" style:width="40px" style:height="40px">
								<Settings class="size-[19px] shrink-0" stroke-width={current ? 2.2 : 1.8} />
							</span>
						{/snippet}
						<span class="min-w-0 flex-1 truncate text-[13px] {current ? 'font-medium' : ''}">Settings</span>
					</SidebarRow>
				{/if}

				{#if sidebar.control === "split"}
					<!-- The split model: this button folds, the title bar button hides. -->
					<SidebarRow
						label={rail ? "Expand sidebar" : "Collapse sidebar"}
						height={36}
						{rail}
						{contentWidth}
						{widthMs}
						{labelOpacity}
						labelMs={fadeMs}
						onclick={() => sidebar.toggleCollapsed()}
						ontip={showTip}
					>
						{#snippet lead()}
							<ChevronsLeft
								class="size-4"
								style="rotate: {rail ? 180 : 0}deg; transition: rotate {ms}ms var(--ease-standard)"
							/>
						{/snippet}
						<span class="text-[12px]">Collapse</span>
					</SidebarRow>
				{/if}
			</div>
		</div>
	</div>

	<PlaylistFlyout
		bind:this={flyout}
		open={flyoutOpen}
		{anchor}
		edge={sidebar.effectiveWidth}
		bounds={asideHeight}
		{ms}
		reduced={reducedMotion.current}
		current={view === "playlists" ? sidebar.openPlaylist : null}
		{trigger}
		onpick={pick}
		onhover={flyoutHover}
		onengage={() => (sticky = true)}
		onclose={() => closeFlyout(false)}
	/>

	<PlaylistListMenu
		bind:this={listMenu}
		open={menuOpen}
		anchor={menuAnchor}
		reduced={reducedMotion.current}
		trigger={headingButton}
		onclose={closeMenu}
	/>

	<!-- The rail's label: a real element rather than `title`, outside the clip. -->
	<span
		class="pointer-events-none absolute z-50 -translate-y-1/2 rounded-md border bg-popover px-2 py-1 text-xs whitespace-nowrap text-popover-foreground shadow-md transition-opacity duration-control ease-standard"
		style:left="{ICON_WIDTH - 2}px"
		style:top="{tip?.y ?? 0}px"
		style:opacity={railShown && tip ? 1 : 0}
		role="tooltip"
	>
		{tipText}
	</span>

	{#if !hidden}
		<!--
		  The resize edge: invisible until touched, wider than the line it shows.
		  Present in the rail too, so one drag can collapse and expand again
		  without unmounting its own handle. A window splitter, so focusable and
		  keyboard-operable.
		-->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div
			bind:this={handle}
			role="separator"
			aria-orientation="vertical"
			aria-label="Resize sidebar"
			aria-valuenow={sidebar.effectiveWidth}
			aria-valuemin={MIN_WIDTH}
			aria-valuemax={MAX_WIDTH}
			tabindex="0"
			class="group/handle absolute inset-y-0 right-0 z-20 w-1.5 cursor-col-resize touch-none focus-visible:outline-none"
			onpointerdown={startResize}
			onpointermove={moveResize}
			onpointerup={endResize}
			onpointercancel={endResize}
			onkeydown={keyResize}
			ondblclick={() => sidebar.reset()}
		>
			<span
				class="absolute inset-y-0 right-0 w-[2px] bg-foreground opacity-0 transition-opacity duration-quick ease-standard group-hover/handle:opacity-40 group-focus-visible/handle:opacity-70 {sidebar.resizing
					? '!opacity-70'
					: ''}"
			></span>
		</div>
	{/if}
</aside>

<style>
	/*
	 * Scoped, so a long-running dev server cannot serve them unstyled. The
	 * destructive token on the bar only: the one coloured mark in a black and
	 * white sidebar is the thing that needs attention.
	 */
	.cache-fill-warning {
		background-color: var(--destructive);
	}
	.cache-lead {
		position: relative;
		display: grid;
		place-items: center;
		color: var(--foreground);
	}
	.cache-dot {
		position: absolute;
		top: -2px;
		right: -3px;
		width: 6px;
		height: 6px;
		border-radius: 9999px;
		background-color: var(--destructive);
		transition: opacity 150ms ease;
	}
</style>
