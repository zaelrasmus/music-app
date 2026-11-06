<script lang="ts">
	import ArrowRight from "@lucide/svelte/icons/arrow-right";
	import Pin from "@lucide/svelte/icons/pin";
	import Search from "@lucide/svelte/icons/search";
	import { tick, untrack } from "svelte";
	import { playlists, type Playlist } from "../../../data/playlists";
	import { playlistCover } from "../playlist/covers.svelte";
	import { sidebar } from "./sidebar.svelte";

	/**
	 * Every playlist, beside the rail, opened from its Playlists icon: a search,
	 * the pinned ones, then the other playlists by name. Each appears once; a
	 * pin toggle moves it between the groups and changes the sidebar live. It overlays the view rather than pushing it, sits next to its
	 * trigger, and stays inside the sidebar's height (the window between title
	 * bar and player bar).
	 *
	 * Always mounted, so it can fade out in place; closed, it is hidden, inert
	 * and ignores the pointer. Opening, hover intent and closing belong to the
	 * sidebar (`AppSidebar`); this only reports the pointer and the focus.
	 */
	let {
		open,
		anchor,
		edge,
		bounds,
		ms,
		reduced,
		current,
		trigger,
		onpick,
		onhover,
		onengage,
		onclose,
	}: {
		open: boolean;
		/** The trigger's box, relative to the sidebar. */
		anchor: { top: number; bottom: number; right: number };
		/** The sidebar's right edge; the flyout starts a gap beyond it. */
		edge: number;
		/** The sidebar's height: the flyout never leaves it. */
		bounds: number;
		ms: number;
		reduced: boolean;
		/** The open playlist, if any. */
		current: number | null;
		trigger: HTMLElement | null;
		/** A playlist, or `null` for the Playlists view. */
		onpick: (id: number | null) => void;
		onhover: (inside: boolean) => void;
		/** The user started typing in it: hover must no longer close it. */
		onengage: () => void;
		/** Focus left it for something else. */
		onclose: () => void;
	} = $props();

	const GAP = 8;
	const WIDTH = 288;

	let query = $state("");
	let root = $state<HTMLElement | null>(null);
	let panel = $state<HTMLElement | null>(null);
	let list = $state<HTMLElement | null>(null);
	let input = $state<HTMLInputElement | null>(null);
	let height = $state(0);

	// A fresh search each time it opens.
	$effect(() => {
		if (!open) return;
		untrack(() => {
			query = "";
			list?.scrollTo({ top: 0 });
		});
	});

	const needle = $derived(query.trim().toLowerCase());
	const matches = (p: Playlist) => needle === "" || p.name.toLowerCase().includes(needle);
	const byId = new Map(playlists.map((p) => [p.id, p]));
	const pinned = $derived(sidebar.pins.map((id) => byId.get(id)).filter((p): p is Playlist => p !== undefined));
	const pinnedShown = $derived(pinned.filter(matches));
	const othersShown = $derived(
		playlists
			.filter((p) => !sidebar.isPinned(p.id))
			.sort((a, b) => a.name.localeCompare(b.name))
			.filter(matches),
	);

	/** Pin or unpin, and keep the focus on the toggle as its row changes group. */
	async function togglePin(id: number, event: MouseEvent) {
		const hadFocus = document.activeElement === event.currentTarget;
		sidebar.togglePin(id);
		if (!hadFocus) return;
		await tick();
		const toggle = panel?.querySelector<HTMLElement>(`[data-pin-toggle="${id}"]`);
		toggle?.focus();
		toggle?.scrollIntoView({ block: "nearest" });
	}

	const left = $derived(edge + GAP);
	const maxHeight = $derived(Math.max(160, Math.min(520, bounds - 2 * GAP)));
	/** Level with the trigger's top, pushed back inside the sidebar's height. */
	const top = $derived(Math.max(GAP, Math.min(anchor.top - GAP, bounds - height - GAP)));

	/** The gap between trigger and flyout counts as the flyout, for hover. */
	const bridge = $derived({
		left: anchor.right,
		width: Math.max(0, left - anchor.right),
		top: Math.min(anchor.top, top),
		height: Math.max(anchor.bottom, top + height) - Math.min(anchor.top, top),
	});

	const dur = $derived(reduced ? 100 : Math.round(ms * 0.6));

	/** For the sidebar: put the caret in the search (opened by click or keyboard). */
	export async function focusSearch() {
		await tick();
		input?.focus({ preventScroll: true });
	}

	/** For the sidebar's click-outside test. */
	export function contains(node: Node | null): boolean {
		return !!node && !!root?.contains(node);
	}

	/** Arrows move between rows (and from the search into the list); Tab still reaches the pin toggles. */
	function onkeydown(event: KeyboardEvent) {
		if (!panel || !["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
		const rows = [...panel.querySelectorAll<HTMLElement>("[data-flyout-row]")];
		if (rows.length === 0) return;
		const active = document.activeElement as HTMLElement | null;
		const inSearch = active === input;
		if (inSearch && (event.key === "Home" || event.key === "End")) return;
		const row = active?.closest<HTMLElement>("[data-flyout-item]")?.querySelector<HTMLElement>("[data-flyout-row]");
		const at = row ? rows.indexOf(row) : -1;
		let next: HTMLElement | null = null;
		if (event.key === "Home") next = rows[0];
		else if (event.key === "End") next = rows[rows.length - 1];
		else if (event.key === "ArrowDown") next = inSearch || at === -1 ? rows[0] : rows[Math.min(at + 1, rows.length - 1)];
		else if (at === 0) next = input;
		else if (at > 0) next = rows[at - 1];
		if (!next) return;
		event.preventDefault();
		next.focus();
		next.scrollIntoView({ block: "nearest" });
	}

	function onfocusout(event: FocusEvent) {
		const to = event.relatedTarget as Node | null;
		if (open && to && !root?.contains(to) && to !== trigger) onclose();
	}
</script>

{#snippet row(playlist: Playlist)}
	{@const isCurrent = current === playlist.id}
	{@const isPinned = sidebar.isPinned(playlist.id)}
	<li
		data-flyout-item
		class="group/row flex items-center rounded-md transition-colors duration-quick ease-standard hover:bg-foreground/[0.05] focus-within:bg-foreground/[0.05]"
	>
		<button
			type="button"
			data-flyout-row
			class="flex min-w-0 flex-1 items-center gap-2.5 rounded-md py-1.5 pl-2 text-left focus-visible:outline-none {isCurrent
				? 'text-foreground'
				: 'text-muted-foreground group-hover/row:text-foreground group-focus-within/row:text-foreground'}"
			onclick={() => onpick(playlist.id)}
		>
			<span class="size-7 shrink-0 rounded-[5px] shadow-sm" style:background={playlistCover(playlist.name)}
			></span>
			<span class="min-w-0 flex-1 truncate text-[13px] {isCurrent ? 'font-medium' : ''}">{playlist.name}</span>
			<span class="shrink-0 text-[11px] text-muted-foreground tabular-nums">{playlist.trackIds.length}</span>
		</button>
		<button
			type="button"
			class="mr-1 ml-1 grid size-7 shrink-0 place-items-center rounded-md transition-[opacity,color] duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:opacity-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring/50 {isPinned
				? 'text-foreground'
				: 'text-muted-foreground opacity-0 group-hover/row:opacity-100 group-focus-within/row:opacity-100 hover:text-foreground'}"
			aria-label={isPinned ? `Unpin ${playlist.name}` : `Pin ${playlist.name}`}
			aria-pressed={isPinned}
			title={isPinned ? "Unpin" : "Pin to the sidebar"}
			data-pin-toggle={playlist.id}
			onclick={(event) => togglePin(playlist.id, event)}
		>
			<Pin class="size-3.5 {isPinned ? 'fill-current' : ''}" stroke-width={1.8} />
		</button>
	</li>
{/snippet}

{#snippet heading(text: string)}
	<h3 class="px-2 pt-2.5 pb-1 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase">{text}</h3>
{/snippet}

<div class="contents" bind:this={root}>
	<!-- The hover bridge: the strip between the trigger and the flyout. -->
	{#if open}
		<div
			class="absolute z-40"
			style:left="{bridge.left}px"
			style:top="{bridge.top}px"
			style:width="{bridge.width}px"
			style:height="{bridge.height}px"
			onpointerenter={() => onhover(true)}
			onpointerleave={() => onhover(false)}
			aria-hidden="true"
		></div>
	{/if}

	<div
		bind:this={panel}
		bind:clientHeight={height}
		class="absolute z-50 flex flex-col overflow-hidden rounded-xl border bg-popover text-popover-foreground shadow-xl"
		style:left="{left}px"
		style:top="{top}px"
		style:width="{WIDTH}px"
		style:max-height="{maxHeight}px"
		style:opacity={open ? 1 : 0}
		style:translate={open || reduced ? "0 0" : "-8px 0"}
		style:visibility={open ? "visible" : "hidden"}
		style:pointer-events={open ? "auto" : "none"}
		style:transition="opacity {dur}ms var(--ease-standard), translate {dur}ms var(--ease-standard), visibility 0s linear {open
			? 0
			: dur}ms"
		role="dialog"
		aria-label="All playlists"
		inert={!open}
		tabindex="-1"
		onpointerenter={() => onhover(true)}
		onpointerleave={() => onhover(false)}
		{onkeydown}
		{onfocusout}
	>
		<div class="flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2">
			<div class="flex items-baseline justify-between">
				<h2 class="text-[13px] font-semibold">Playlists</h2>
				<span class="text-[11px] text-muted-foreground tabular-nums">{playlists.length}</span>
			</div>
			<label class="relative flex items-center">
				<Search class="pointer-events-none absolute left-2 size-3.5 text-muted-foreground" />
				<input
					bind:this={input}
					bind:value={query}
					type="search"
					placeholder="Search playlists"
					aria-label="Search playlists"
					class="h-8 w-full rounded-md border border-transparent bg-foreground/[0.05] pr-2 pl-7 text-[12px] text-foreground transition-colors duration-quick ease-standard outline-none placeholder:text-muted-foreground focus:border-input"
					onfocus={onengage}
					oninput={onengage}
					onkeydown={(event) => {
						// Escape clears a search first; the next one closes.
						if (event.key === "Escape" && query !== "") {
							event.stopPropagation();
							query = "";
						}
					}}
				/>
			</label>
		</div>

		<div bind:this={list} class="min-h-0 flex-1 overflow-y-auto px-1.5 pb-1.5 [scrollbar-width:thin]">
			<!-- A group without matches loses its header; nothing at all, one empty state. -->
			{#if pinnedShown.length === 0 && othersShown.length === 0}
				<p class="px-2 py-3 text-[12px] text-muted-foreground">No playlists match “{query.trim()}”.</p>
			{:else}
				{#if pinnedShown.length > 0}
					{@render heading("Pinned")}
					<ul class="flex flex-col">
						{#each pinnedShown as playlist (playlist.id)}
							{@render row(playlist)}
						{/each}
					</ul>
				{:else if pinned.length === 0 && needle === ""}
					<p class="px-2 pt-2.5 pb-1 text-[12px] text-muted-foreground">Pin a playlist to keep it in the sidebar.</p>
				{/if}

				{#if othersShown.length > 0}
					{@render heading("Other playlists")}
					<ul class="flex flex-col">
						{#each othersShown as playlist (playlist.id)}
							{@render row(playlist)}
						{/each}
					</ul>
				{/if}
			{/if}
		</div>

		<div class="shrink-0 border-t border-border p-1.5">
			<button
				type="button"
				class="flex h-8 w-full items-center gap-2 rounded-md px-2 text-left text-[12px] text-muted-foreground transition-colors duration-quick ease-standard hover:bg-foreground/[0.05] hover:text-foreground"
				onclick={() => onpick(null)}
			>
				<span class="flex-1">Open Playlists</span>
				<ArrowRight class="size-3.5" />
			</button>
		</div>
	</div>
</div>
