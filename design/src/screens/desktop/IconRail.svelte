<script lang="ts" module>
	export type View = "library" | "search" | "playlists" | "history" | "settings";
</script>

<script lang="ts">
	import History from "@lucide/svelte/icons/history";
	import Library from "@lucide/svelte/icons/library";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Search from "@lucide/svelte/icons/search";
	import Settings from "@lucide/svelte/icons/settings";
	import type { Component } from "svelte";

	/**
	 * The collapsed sidebar: the icon rail of the app's `app-sidebar.svelte`
	 * (icons mode). Icons float on the window background, centred vertically,
	 * the active one filled, each with a label on hover.
	 */
	let { view = $bindable("library") }: { view?: View } = $props();

	const items: { view: View; label: string; icon: Component<{ class?: string; "stroke-width"?: number }> }[] = [
		{ view: "library", label: "Library", icon: Library },
		{ view: "search", label: "Search", icon: Search },
		{ view: "playlists", label: "Playlists", icon: ListMusic },
		{ view: "history", label: "Recently played", icon: History },
		{ view: "settings", label: "Settings", icon: Settings },
	];
</script>

<!-- `ICON_WIDTH` in the app's sidebar store: 60px. -->
<nav class="relative z-10 flex w-[60px] shrink-0 flex-col items-center justify-center gap-1.5" aria-label="Main">
	{#each items as item (item.view)}
		{@const active = view === item.view}
		<button
			type="button"
			class="group/item relative flex size-10 items-center justify-center rounded-lg transition-colors duration-quick ease-standard {active
				? 'bg-foreground/[0.09] text-foreground'
				: 'text-muted-foreground hover:bg-foreground/[0.05] hover:text-foreground'}"
			aria-current={active ? "page" : undefined}
			aria-label={item.label}
			onclick={() => (view = item.view)}
		>
			<item.icon class="size-[19px] shrink-0" stroke-width={active ? 2.2 : 1.8} />

			<!-- The rail's label: a real element rather than `title`. -->
			<span
				class="pointer-events-none absolute top-1/2 left-[calc(100%+8px)] z-50 -translate-y-1/2 rounded-md border bg-popover px-2 py-1 text-xs whitespace-nowrap text-popover-foreground opacity-0 shadow-md transition-opacity duration-control ease-standard group-hover/item:opacity-100"
				role="tooltip"
			>
				{item.label}
			</span>
		</button>
	{/each}
</nav>
