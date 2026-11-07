<script lang="ts">
	import PanelLeft from "@lucide/svelte/icons/panel-left";
	import PanelLeftDashed from "@lucide/svelte/icons/panel-left-dashed";
	import PanelRight from "@lucide/svelte/icons/panel-right";
	import FullscreenLabSection from "../fullscreen/FullscreenLabSection.svelte";
	import FullscreenPlayer from "../fullscreen/FullscreenPlayer.svelte";
	import { fullscreen } from "../fullscreen/fullscreen.svelte";
	import { titlebar } from "../../stages/desktop/titlebar.svelte";
	import { adaptive } from "./adaptive.svelte";
	import AdaptiveLabSection from "./AdaptiveLabSection.svelte";
	import LibraryLabSection from "./library/LibraryLabSection.svelte";
	import { pageLook } from "./library/library.svelte";
	import LibraryView from "./LibraryView.svelte";
	import RightPanel from "./panel/RightPanel.svelte";
	import RightPanelLabSection from "./panel/RightPanelLabSection.svelte";
	import { rightPanel } from "./panel/right-panel.svelte";
	import PlayerBar from "./PlayerBar.svelte";
	import PlayerBarLabSection from "./player-bar/PlayerBarLabSection.svelte";
	import PlaylistLabSection from "./playlist/PlaylistLabSection.svelte";
	import { playlistPages } from "./playlist/playlist-page.svelte";
	import PlaylistView from "./playlist/PlaylistView.svelte";
	import PlaylistsView from "./playlists/PlaylistsView.svelte";
	import SearchView from "./search/SearchView.svelte";
	import SettingsView from "./settings/SettingsView.svelte";
	import AppSidebar from "./sidebar/AppSidebar.svelte";
	import SidebarLabSection from "./sidebar/SidebarLabSection.svelte";
	import TitlebarLabSection from "./TitlebarLabSection.svelte";
	import { sidebar, type View } from "./sidebar/sidebar.svelte";

	/*
	 * The main desktop window's content, after the app's `+layout.svelte`:
	 * title bar strip, then the sidebar beside the open view and the right panel,
	 * then the player bar.
	 *
	 * Stage contract: the root paints `--window-surface` (the stage's Mica or
	 * Acrylic material) and falls back to `--background`; the top
	 * `--lab-titlebar-height` (the stage's `titlebar.height`: the user's
	 * 36-72px, S41a) holds the app's own title bar controls, under the
	 * stage's overlaid window buttons.
	 *
	 * Title bar (S41): every page (the library, a playlist, the Playlists
	 * index, Search) reaches up under the strip, as a raised right panel
	 * does, and draws the bar's backdrop itself (always, or once its toolbar
	 * sticks, on the plain window surface: the "Title bar" lab section). The strip then
	 * goes on top for its two buttons and lets every other pointer through,
	 * and the boxes clip only sideways. The strip draws nothing for the page: no copy of its
	 * toolbar, no label. With Toolbar on scroll In the bar, the page's own
	 * toolbar docks in the title bar row as the list scrolls (S32), and the
	 * layout asks the stage for a bar that fits it (`titlebar.floor`: the
	 * controls' size and 10px over and under), per setting and view, never
	 * per scroll. The layout tells the page the bar's height and what its
	 * toolbar keeps clear at its right end: the panel button and the window
	 * buttons, or a panel in the bar (open or closed, so opening the panel
	 * never moves the toolbar).
	 *
	 * `?view=settings` (or another view) opens that view for one visit, for
	 * screenshots; `?view=playlists&openPlaylist=<id>` opens a playlist's page.
	 *
	 * A playlist's page (S35) is `playlist/PlaylistView`, on the library's
	 * shared frame and head: it docks the same way (S32), so the layout gives
	 * it the same bar height and right end. It plays with the playlist as the
	 * player's source (`player.source`, S23).
	 *
	 * With no playlist open, the Playlists view is the index of every
	 * playlist (S38, `playlists/PlaylistsView`), on the same frame and head,
	 * docking the same way. A card opens its page (`sidebar.openPlaylist`);
	 * a playlist made on the index is found through the pages' store, which
	 * knows the visit's new playlists (the seeded data does not).
	 *
	 * The Search view (S40, `search/SearchView`) is on the same frame and
	 * head, docking the same way: its search field docks in the title bar.
	 */

	const VIEWS: readonly View[] = ["library", "search", "playlists", "history", "settings"];
	const urlView = new URLSearchParams(location.search).get("view") as View | null;

	let view = $state<View>(urlView && VIEWS.includes(urlView) ? urlView : "library");

	/** The playlist opened from the sidebar, whose page the Playlists view shows. */
	const openPlaylist = $derived(playlistPages.all().find((p) => p.id === sidebar.openPlaylist));
	const playlistPage = $derived(view === "playlists" ? openPlaylist : undefined);

	/** The width the main view and a docked right panel share. */
	let contentWidth = $state(0);
	/** The title bar strip's height, for a right panel that reaches into it. */
	let titlebarHeight = $state(0);
	/**
	 * A raised right panel lies under the strip: the strip goes on top for its
	 * buttons but lets every other pointer through, so the panel's tabs work and
	 * its empty header still drags the window. Below it, the boxes clip only
	 * sideways, so the panel can rise out of them.
	 */
	const raised = $derived(rightPanel.raisedNow);
	/** The library, a playlist page, the Playlists index or the Search page is open: its column reaches up under the strip (S41f). */
	const pageView = $derived(view === "library" || view === "playlists" || view === "search");
	const reaching = $derived(pageView && titlebarHeight > 0);
	const rowOverflow = $derived(raised || reaching ? "overflow-x-clip" : "overflow-hidden");

	/** Air over and under a toolbar docked in the bar, px (S41a). */
	const DOCK_AIR = 10;
	/** In the bar: the bar grows to fit the docked toolbar while a page that docks is open. */
	$effect(() => {
		titlebar.floor = pageView && pageLook.toolbarOnScroll === "bar" ? pageLook.toolbarSize + 2 * DOCK_AIR : 0;
	});
	// The stage outlives this screen: hand the bar back at the user's height.
	$effect(() => () => {
		titlebar.floor = 0;
	});

	/** The main view's width: the content box minus a docked panel (and its gaps). */
	let mainWidth = $state(0);
	/** The right panel's button (28px) and the stage's window buttons (3 x 46px), px. */
	const BUTTONS_END = 144 + 28;
	/** A docked panel in the bar takes its width of the strip, open or not. */
	const panelReserve = $derived(
		rightPanel.place === "bar" && !rightPanel.floats(contentWidth) ? rightPanel.width : 0,
	);
	/**
	 * Docking: what the library's toolbar keeps clear at its right end, px,
	 * from the main view's right edge. From the window's right edge it is the
	 * buttons and a 12px gap, or the panel's reserve and the content's 32px;
	 * the part a docked panel already takes from the view is not kept twice,
	 * so the toolbar's right end stays put as that panel opens or closes.
	 */
	const toolbarEnd = $derived(
		Math.max(32, Math.max(BUTTONS_END + 12, panelReserve + 32) - Math.max(0, contentWidth - mainWidth)),
	);

	/**
	 * Ctrl+B does what the sidebar's title bar button does, in either control
	 * model; Ctrl+Alt+B shows or hides the right panel.
	 */
	function onkeydown(event: KeyboardEvent) {
		if (!(event.ctrlKey || event.metaKey) || event.shiftKey) return;
		// With Alt, `code`: Alt (Option on a Mac) changes the character typed.
		if (event.key.toLowerCase() !== "b" && !(event.altKey && event.code === "KeyB")) return;
		// The panel sits under the fullscreen player: no toggling it unseen.
		if (event.altKey && fullscreen.open) return;
		event.preventDefault();
		if (event.altKey) rightPanel.toggleOpen();
		else sidebar.titleButton();
	}

	const titles: Record<View, string> = {
		library: "Library",
		search: "Search",
		playlists: "Playlists",
		history: "Recently played",
		settings: "Settings",
	};
</script>

<svelte:window {onkeydown} />

<TitlebarLabSection />
<SidebarLabSection />
<RightPanelLabSection />
<PlayerBarLabSection />
<FullscreenLabSection />
<LibraryLabSection />
<PlaylistLabSection />
<AdaptiveLabSection />

<!--
  `isolate`: the screen's own z-indexes (a raised right panel, the title bar
  strip) stay inside it, under the stage's window buttons.
-->
<div
	class="relative isolate flex h-full w-full flex-col overflow-hidden text-foreground"
	style:background="var(--window-surface, var(--background))"
	style:--adaptive-source={adaptive.rootStyle.source}
	style:--adaptive-glow={adaptive.rootStyle.glow}
	style:--adaptive={adaptive.rootStyle.ink}
	style:--adaptive-bar-wash={adaptive.rootStyle.barWash}
	style:--adaptive-panel-tint={adaptive.rootStyle.panelTint}
	style:transition={adaptive.rootStyle.transition}
>
	<!-- The app's `titlebar.svelte`, minus the window controls the stage draws. -->
	<div
		class="flex shrink-0 items-center overflow-hidden pl-1.5 {raised || reaching ? 'pointer-events-none relative z-20' : ''}"
		style:height="var(--lab-titlebar-height, 0px)"
		bind:clientHeight={titlebarHeight}
	>
		<button
			type="button"
			class="pointer-events-auto inline-grid size-7 shrink-0 place-items-center rounded-md text-titlebar-foreground transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground"
			aria-label={sidebar.titleAction}
			title="{sidebar.titleAction} (Ctrl+B)"
			onclick={() => sidebar.titleButton()}
		>
			{#if sidebar.mode !== "hidden"}
				<PanelLeftDashed class="size-[15px]" />
			{:else}
				<PanelLeft class="size-[15px]" />
			{/if}
		</button>

		<!-- The right panel's button, left of the stage's window buttons (3 x 46px). -->
		<button
			id="right-panel-toggle"
			type="button"
			class="pointer-events-auto mr-[144px] ml-auto inline-grid size-7 shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground {rightPanel.open
				? 'text-foreground'
				: 'text-titlebar-foreground'}"
			aria-label={rightPanel.open ? "Hide the side panel" : "Show the side panel"}
			aria-pressed={rightPanel.open}
			aria-controls="right-panel"
			title="{rightPanel.open ? 'Hide' : 'Show'} the side panel (Ctrl+Alt+B)"
			onclick={() => rightPanel.toggleOpen()}
		>
			<PanelRight class="size-[15px]" />
		</button>
	</div>

	<div class="flex min-h-0 flex-1 {rowOverflow}">
		<AppSidebar bind:view />

		<!-- The main view and the right panel; a floating panel stays inside this box. -->
		<div class="relative flex min-w-0 flex-1 {rowOverflow}" bind:clientWidth={contentWidth}>
			<main class="relative min-w-0 flex-1 {reaching ? 'overflow-x-clip' : 'overflow-hidden'}" bind:clientWidth={mainWidth}>
				{#if view === "library"}
					<LibraryView {titlebarHeight} {toolbarEnd} />
				{:else if view === "settings"}
					<SettingsView />
				{:else if playlistPage}
					<PlaylistView id={playlistPage.id} {titlebarHeight} {toolbarEnd} />
				{:else if view === "playlists"}
					<PlaylistsView {titlebarHeight} {toolbarEnd} />
				{:else if view === "search"}
					<SearchView {titlebarHeight} {toolbarEnd} />
				{:else}
					<header class="flex flex-col gap-1 px-8 pt-6 pb-4">
						<h1 class="text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">{titles[view]}</h1>
						<p class="text-[13px] text-muted-foreground">Not designed in the lab yet.</p>
					</header>
				{/if}
			</main>

			<RightPanel
				available={contentWidth}
				{titlebarHeight}
				onSeeAllHistory={() => {
					view = "history";
					sidebar.openPlaylist = null;
				}}
			/>
		</div>
	</div>

	<PlayerBar />

	<!-- Over everything above, under the stage's window buttons. -->
	<FullscreenPlayer />
</div>
