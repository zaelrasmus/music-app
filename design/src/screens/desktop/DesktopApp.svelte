<script lang="ts">
	import PanelLeft from "@lucide/svelte/icons/panel-left";
	import PanelLeftDashed from "@lucide/svelte/icons/panel-left-dashed";
	import FullscreenLabSection from "../fullscreen/FullscreenLabSection.svelte";
	import FullscreenPlayer from "../fullscreen/FullscreenPlayer.svelte";
	import IconRail, { type View } from "./IconRail.svelte";
	import LibraryView from "./LibraryView.svelte";
	import PlayerBar from "./PlayerBar.svelte";

	/*
	 * The main desktop window's content, after the app's `+layout.svelte`:
	 * title bar strip, then the rail beside the open view, then the player bar.
	 *
	 * Stage contract: the root paints `--window-surface` (the stage's Mica or
	 * Acrylic material) and falls back to `--background`; the top
	 * `--lab-titlebar-height` (36px with the stage's custom title bar, 0px
	 * otherwise) holds the app's own title bar controls, under the stage's
	 * overlaid window buttons.
	 */

	let view = $state<View>("library");
	/** The title bar's toggle: the app cycles expanded / icons / hidden; the lab has icons and hidden. */
	let railShown = $state(true);

	const titles: Record<View, string> = {
		library: "Library",
		search: "Search",
		playlists: "Playlists",
		history: "Recently played",
		settings: "Settings",
	};
</script>

<FullscreenLabSection />

<div
	class="relative flex h-full w-full flex-col overflow-hidden text-foreground"
	style:background="var(--window-surface, var(--background))"
>
	<!-- The app's `titlebar.svelte`, minus the window controls the stage draws. -->
	<div class="flex shrink-0 items-center overflow-hidden pl-1.5" style:height="var(--lab-titlebar-height, 0px)">
		<button
			type="button"
			class="inline-grid size-7 shrink-0 place-items-center rounded-md text-titlebar-foreground transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground"
			aria-label={railShown ? "Hide sidebar" : "Show sidebar"}
			onclick={() => (railShown = !railShown)}
		>
			{#if railShown}
				<PanelLeftDashed class="size-[15px]" />
			{:else}
				<PanelLeft class="size-[15px]" />
			{/if}
		</button>
	</div>

	<div class="flex min-h-0 flex-1 overflow-hidden">
		{#if railShown}
			<IconRail bind:view />
		{/if}

		<main class="relative min-w-0 flex-1 overflow-hidden">
			{#if view === "library"}
				<LibraryView />
			{:else}
				<div class="flex flex-col gap-1 px-8 pt-6">
					<h1 class="text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">{titles[view]}</h1>
					<p class="text-[13px] text-muted-foreground">Not designed in the lab yet.</p>
				</div>
			{/if}
		</main>
	</div>

	<PlayerBar />

	<!-- Over everything above, under the stage's window buttons. -->
	<FullscreenPlayer />
</div>
