<script lang="ts">
	import BottomNav, { type Tab } from "./BottomNav.svelte";
	import FullPlayer from "./FullPlayer.svelte";
	import HomeScreen from "./HomeScreen.svelte";
	import LibraryScreen from "./LibraryScreen.svelte";
	import NowPlayingBar from "./NowPlayingBar.svelte";
	import PlaylistsScreen from "./PlaylistsScreen.svelte";

	/*
	 * The phone app, after `AppShell.kt`: the open tab above the now-playing
	 * bar and the bottom navigation; the bar opens the full player over
	 * everything.
	 *
	 * Stage contract: fills its container and pads with `--safe-top/-bottom/
	 * -left/-right`. Lists scroll under the status bar; the sticky tab headers,
	 * the navigation and the full player are padded clear of it.
	 *
	 * Capture switches (headless screenshots cannot click): `?nowplaying=1`
	 * opens the full player on load, `?tab=home|library|search|playlists|settings`
	 * picks the tab.
	 */

	const TABS: readonly Tab[] = ["home", "library", "search", "playlists", "settings"];
	const params = new URLSearchParams(location.search);
	const requested = params.get("tab") as Tab | null;

	let tab = $state<Tab>(requested && TABS.includes(requested) ? requested : "library");
	let playerOpen = $state(params.get("nowplaying") === "1");
	/** One scroller per tab would keep each tab's position; one is enough for a start. */
	let scroller = $state<HTMLElement | null>(null);

	$effect(() => {
		void tab;
		scroller?.scrollTo({ top: 0 });
	});
</script>

<div
	class="relative flex h-full w-full flex-col overflow-hidden bg-background text-foreground"
	style:padding-left="var(--safe-left, 0px)"
	style:padding-right="var(--safe-right, 0px)"
>
	<!-- No scrollbar gutter: Android draws none at rest. -->
	<div bind:this={scroller} class="min-h-0 flex-1 overflow-y-auto overscroll-contain [scrollbar-width:none]">
		{#if tab === "home"}
			<HomeScreen />
		{:else if tab === "library"}
			<LibraryScreen />
		{:else if tab === "playlists"}
			<PlaylistsScreen />
		{:else}
			<p class="px-4 text-sm text-muted-foreground" style:padding-top="calc(var(--safe-top, 0px) + 1rem)">
				{tab === "search" ? "Search" : "Settings"} is not designed in the lab yet.
			</p>
		{/if}
	</div>

	<NowPlayingBar onOpen={() => (playerOpen = true)} />
	<BottomNav bind:tab />

	<FullPlayer open={playerOpen} onClose={() => (playerOpen = false)} />
</div>
