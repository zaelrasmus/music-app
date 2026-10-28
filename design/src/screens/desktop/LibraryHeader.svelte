<script lang="ts">
	import ArrowDownWideNarrow from "@lucide/svelte/icons/arrow-down-wide-narrow";
	import ArrowUpNarrowWide from "@lucide/svelte/icons/arrow-up-narrow-wide";
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import List from "@lucide/svelte/icons/list";
	import Play from "@lucide/svelte/icons/play";
	import Search from "@lucide/svelte/icons/search";
	import Shuffle from "@lucide/svelte/icons/shuffle";
	import Users from "@lucide/svelte/icons/users";
	import X from "@lucide/svelte/icons/x";

	/**
	 * The library's head, after the app's `list-header.svelte`,
	 * `search-field.svelte` and `sort-control.svelte`: title and meta, Play /
	 * Shuffle with By artist on the right, then search and the sort pills.
	 */
	interface Props {
		/** "10000 songs", "665 hr 13 min": joined with " · ". */
		meta: (string | null)[];
		empty: boolean;
		onPlay: () => void;
		onShuffle: () => void;
		query: string;
		grouped: boolean;
		newestFirst: boolean;
	}

	let {
		meta,
		empty,
		onPlay,
		onShuffle,
		query = $bindable(),
		grouped = $bindable(),
		newestFirst = $bindable(),
	}: Props = $props();

	const parts = $derived(meta.filter((m): m is string => !!m));

	/** The white pill. One per screen, on the action everyone came for. */
	const solid =
		"inline-flex h-9 shrink-0 items-center gap-2 rounded-full bg-primary px-4 text-[13px] font-medium text-primary-foreground transition-opacity duration-quick ease-standard hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
	const outline =
		"inline-flex h-9 shrink-0 items-center gap-2 rounded-full border border-border px-4 text-[13px] font-medium transition-colors duration-quick ease-standard hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
	/** The app's `Button variant="outline" size="sm"` with `rounded-full`. */
	const small =
		"inline-flex h-8 shrink-0 items-center gap-1 rounded-full border border-input bg-background pr-2.5 pl-2 text-sm font-medium shadow-xs transition-colors duration-quick ease-standard hover:bg-muted dark:bg-input/30 dark:hover:bg-input/50";
	const pill =
		"inline-flex h-9 items-center rounded-full border border-border text-[13px] transition-colors duration-quick ease-standard hover:bg-accent";
</script>

<div class="flex flex-col gap-4">
	<div class="flex min-w-0 flex-col gap-1">
		<h1 class="truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Library</h1>
		{#if parts.length > 0}
			<p class="truncate text-[13px] text-muted-foreground">{parts.join(" · ")}</p>
		{/if}
	</div>

	<div class="flex flex-wrap items-center gap-2">
		<button type="button" class={solid} disabled={empty} onclick={onPlay}>
			<Play class="size-4 fill-current" />
			Play
		</button>
		<button type="button" class={outline} disabled={empty} onclick={onShuffle}>
			<Shuffle class="size-4" />
			Shuffle
		</button>

		<div class="ml-auto flex items-center gap-2">
			<button type="button" class={small} aria-pressed={grouped} onclick={() => (grouped = !grouped)}>
				{#if grouped}
					<List class="size-4" />
					Flat list
				{:else}
					<Users class="size-4" />
					By artist
				{/if}
			</button>
		</div>
	</div>

	<div class="flex flex-col gap-2">
		{#if grouped}
			<p class="text-xs text-muted-foreground">
				Grouped by artist — searching, sorting and tag filters apply to the flat list.
			</p>
		{:else}
			<div class="flex flex-wrap items-center gap-2">
				<div class="relative max-w-md min-w-[14rem] flex-1">
					<Search class="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
					<input
						bind:value={query}
						placeholder="Search titles and artists…"
						class="h-9 w-full min-w-0 rounded-md border border-input bg-transparent pr-9 pl-9 text-sm shadow-xs transition-[color,box-shadow] duration-quick ease-standard outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
						onkeydown={(e) => {
							if (e.key === "Escape") query = "";
						}}
					/>
					{#if query !== ""}
						<button
							type="button"
							class="absolute top-1/2 right-1.5 grid size-6 -translate-y-1/2 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground"
							aria-label="Clear search"
							onclick={() => (query = "")}
						>
							<X class="size-3.5" />
						</button>
					{/if}
				</div>

				<div class="flex items-center gap-1">
					<!-- The sort menu itself is not built; the pill shows the app's default. -->
					<button type="button" class="{pill} gap-1.5 pr-2.5 pl-3.5 font-medium" aria-label="Sort by Date added">
						<span class="text-muted-foreground">Sort</span>
						Date added
						<ChevronDown class="size-3.5 text-muted-foreground" />
					</button>
					<button
						type="button"
						class="{pill} shrink-0 gap-1.5 px-3 text-muted-foreground hover:text-foreground"
						aria-label="Reverse the order"
						onclick={() => (newestFirst = !newestFirst)}
					>
						{#if newestFirst}
							<ArrowDownWideNarrow class="size-4" />
							Newest first
						{:else}
							<ArrowUpNarrowWide class="size-4" />
							Oldest first
						{/if}
					</button>
				</div>
			</div>
		{/if}
	</div>
</div>
