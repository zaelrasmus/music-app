<script lang="ts" module>
	export type Tab = "home" | "library" | "search" | "playlists" | "settings";
</script>

<script lang="ts">
	import House from "@lucide/svelte/icons/house";
	import Library from "@lucide/svelte/icons/library";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Search from "@lucide/svelte/icons/search";
	import Settings from "@lucide/svelte/icons/settings";
	import type { Component } from "svelte";

	/**
	 * The bottom navigation (`AppShell.kt`, Material 3 `NavigationBar`): five
	 * tabs, the selected one's icon on a pill. Padded clear of the gesture bar.
	 */
	let { tab = $bindable("library") }: { tab?: Tab } = $props();

	const items: { tab: Tab; label: string; icon: Component<{ class?: string }> }[] = [
		{ tab: "home", label: "Home", icon: House },
		{ tab: "library", label: "Library", icon: Library },
		{ tab: "search", label: "Search", icon: Search },
		{ tab: "playlists", label: "Playlists", icon: ListMusic },
		{ tab: "settings", label: "Settings", icon: Settings },
	];
</script>

<nav class="flex shrink-0 bg-card" style:padding-bottom="var(--safe-bottom, 0px)" aria-label="Main">
	{#each items as item (item.tab)}
		{@const selected = tab === item.tab}
		<button
			type="button"
			class="flex h-20 flex-1 flex-col items-center justify-center gap-1"
			aria-current={selected ? "page" : undefined}
			onclick={() => (tab = item.tab)}
		>
			<span
				class="grid h-8 w-16 place-items-center rounded-full transition-colors duration-base ease-standard {selected
					? 'bg-secondary text-secondary-foreground'
					: 'text-muted-foreground'}"
			>
				<item.icon class="size-6" />
			</span>
			<span class="text-xs font-medium {selected ? 'text-foreground' : 'text-muted-foreground'}">{item.label}</span>
		</button>
	{/each}
</nav>
