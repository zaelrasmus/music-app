<script lang="ts">
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Plus from "@lucide/svelte/icons/plus";
	import { onMount, tick, untrack } from "svelte";
	import { player } from "../../../data/player.svelte";
	import { pageLook } from "../library/library.svelte";
	import type { Dock } from "../library/PageHeader.svelte";
	import PageFrame from "../library/PageFrame.svelte";
	import NoticeStrip from "../playlist/NoticeStrip.svelte";
	import { playlistNotice } from "../playlist/notice.svelte";
	import { playlistPages } from "../playlist/playlist-page.svelte";
	import { sidebar } from "../sidebar/sidebar.svelte";
	import NameField from "./NameField.svelte";
	import PlaylistCard from "./PlaylistCard.svelte";
	import PlaylistListRow from "./PlaylistListRow.svelte";
	import { playlistsIndex, type IndexItem, type MenuGroup } from "./playlists-index.svelte";
	import PlaylistsHeader from "./PlaylistsHeader.svelte";

	/**
	 * The Playlists index (S38): every playlist, as a grid of cards (the
	 * default) or a list of rows, on the pages' shared frame and head
	 * (`PageFrame`, `PageHeader`), so it scrolls, folds or docks in the title
	 * bar exactly as the library does, and the same look switches apply. No
	 * backdrop: there is no one cover to take it from.
	 *
	 * Grid (S38b): cards auto-fill the width at ~176px (176px minimum, the
	 * rest of a row shared out, so a wider window gets more columns, not
	 * bigger cards). List (S38c): library-like rows.
	 *
	 * A card or row opens the playlist's page (`sidebar.openPlaylist`, as the
	 * sidebar does; the view stays Playlists); its Play plays it from the top
	 * without opening it; ⋯ has Rename (in place), Pin / Unpin
	 * (`sidebar.togglePin`, the sidebar shows it at once) and Delete (at once,
	 * Undo in the notice strip, no dialog, as on the playlist page).
	 *
	 * New playlist (S38d): a card first in the grid (a row first in the list)
	 * with its name field focused. Enter makes an empty playlist, made by you,
	 * for the visit (`playlistPages.create`) and stays here, focus on its new
	 * card; Escape cancels; an empty name is refused. If the Kind filter or
	 * the search would hide it, they are cleared first, so what you made is
	 * in view. The lab's sidebar does not list it (it reads the seeded data).
	 *
	 * Keyboard (S38e): the cards' and rows' buttons (`data-nav`) take the
	 * arrows: Left / Right step through the order, Up / Down move to the card
	 * above or below (the nearest by x in the next row of the grid, so it
	 * follows what is on screen at any column count), Home / End to the first
	 * and last; Enter opens, Space plays (or pauses the playing one).
	 *
	 * Shared with the playlist page (S38f): names, covers, songs and the
	 * deleted state are its per-visit states, so a rename or a deletion on
	 * either page shows on both.
	 */
	interface Props {
		titlebarHeight?: number;
		toolbarEnd?: number;
	}

	let { titlebarHeight = 0, toolbarEnd = 32 }: Props = $props();

	let scroller = $state<HTMLElement | null>(null);
	let collection = $state<HTMLElement | null>(null);
	let collapsed = $state(false);
	let pinHeight = $state(0);
	let titleHeight = $state(0);

	/** The toolbar docks in the title bar row as the list scrolls (S32, S41c). */
	const docking = $derived(pageLook.toolbarOnScroll === "bar" && titlebarHeight > 0);
	/** How far the view reaches up under the title bar, px: the whole bar, in every setting (S41f). */
	const reach = $derived(titlebarHeight);
	const mode = $derived(docking ? "scroll" : pageLook.titleMode);
	/** Scroll: the pinned block, and under the bar the bar over it. */
	const pin = $derived(mode === "scroll" ? pinHeight + (docking ? 0 : titlebarHeight) : 0);
	const dock = $derived<Dock | null>(
		titlebarHeight > 0 ? { bar: titlebarHeight, end: toolbarEnd, toolbar: pageLook.toolbarOnScroll } : null,
	);

	const results = $derived(playlistsIndex.results);
	const grid = $derived(playlistsIndex.view === "grid");

	/** The New playlist field is open. */
	let creating = $state(false);
	/** The card or row whose name is a field. */
	let renaming = $state<number | null>(null);

	function onscroll() {
		if (!scroller) return;
		if (mode !== "fold") {
			collapsed = false;
			return;
		}
		const top = scroller.scrollTop;
		if (collapsed) collapsed = top > 24;
		else collapsed = top > 24 && scroller.scrollHeight - scroller.clientHeight > 140;
	}

	$effect(() => {
		void mode;
		untrack(onscroll);
	});

	onMount(() => {
		if (playlistsIndex.newOnLoad) startNew();
		// A notice from a playlist's page does not follow you here.
		playlistNotice.dismiss();
	});

	async function focusCard(id: number) {
		await tick();
		collection?.querySelector<HTMLElement>(`[data-nav][data-id="${id}"]`)?.focus();
	}

	function open(item: IndexItem) {
		sidebar.openPlaylist = item.id;
	}

	function play(item: IndexItem) {
		if (item.trackIds.length === 0) return;
		if (player.isPlayingFrom("playlist", item.id)) player.togglePlayPause();
		else player.playQueue(item.trackIds, 0, item.name, { kind: "playlist", id: item.id });
	}

	function startNew() {
		renaming = null;
		creating = true;
		scroller?.scrollTo({ top: 0 });
	}

	async function create(name: string) {
		const page = playlistPages.create(name);
		creating = false;
		if (playlistsIndex.kind !== "all" && playlistsIndex.kind !== "mine") playlistsIndex.kind = "all";
		if (playlistsIndex.searching && !page.name.toLowerCase().includes(playlistsIndex.query.trim().toLowerCase())) {
			playlistsIndex.query = "";
		}
		playlistNotice.show({ message: `Made “${page.name}”`, action: { label: "Open", run: () => (sidebar.openPlaylist = page.id) } });
		await focusCard(page.id);
	}

	function rename(item: IndexItem, name: string) {
		playlistPages.edit(item.id)?.rename(name);
	}

	function remove(item: IndexItem) {
		const page = playlistPages.edit(item.id);
		if (!page) return;
		page.deleted = true;
		playlistNotice.show({ message: `Deleted “${page.name}”`, action: { label: "Undo", run: () => (page.deleted = false) } });
	}

	function menuFor(item: IndexItem): MenuGroup[] {
		const onselect = (value: string) => {
			if (value === "rename") {
				creating = false;
				renaming = item.id;
			} else if (value === "pin") {
				sidebar.togglePin(item.id);
				playlistNotice.show({
					message: sidebar.isPinned(item.id) ? `Pinned “${item.name}” to the sidebar` : `Unpinned “${item.name}”`,
				});
			} else if (value === "delete") remove(item);
		};
		return [
			{
				kind: "action",
				label: "Playlist",
				options: [
					{ value: "rename", label: "Rename" },
					{ value: "pin", label: item.pinned ? "Unpin from sidebar" : "Pin to sidebar" },
				],
				onselect,
			},
			{ kind: "action", label: "Delete", options: [{ value: "delete", label: "Delete playlist", danger: true }], onselect },
		];
	}

	/** The nearest by x among the cards in the next row up or down: the grid's own rows, at any column count. */
	function vertical(all: HTMLElement[], from: HTMLElement, down: boolean): HTMLElement | undefined {
		const r = from.getBoundingClientRect();
		const cx = r.left + r.width / 2;
		const beyond = all
			.map((el) => ({ el, r: el.getBoundingClientRect() }))
			.filter(({ r: o }) => (down ? o.top > r.top + 1 : o.top < r.top - 1));
		if (beyond.length === 0) return undefined;
		const rowTop = down ? Math.min(...beyond.map((b) => b.r.top)) : Math.max(...beyond.map((b) => b.r.top));
		return beyond
			.filter((b) => Math.abs(b.r.top - rowTop) < 1)
			.sort((a, b) => Math.abs(a.r.left + a.r.width / 2 - cx) - Math.abs(b.r.left + b.r.width / 2 - cx))[0]?.el;
	}

	function onkeydown(event: KeyboardEvent) {
		const target = event.target as HTMLElement;
		if (!target.matches("[data-nav]") || event.altKey || event.ctrlKey || event.metaKey) return;
		const item = results.find((p) => p.id === Number(target.dataset.id));
		if (event.key === " ") {
			// Space plays; the button's own Space (a click on key up) would open it.
			event.preventDefault();
			if (item && !event.repeat) play(item);
			return;
		}
		const all = [...(collection?.querySelectorAll<HTMLElement>("[data-nav]") ?? [])];
		const at = all.indexOf(target);
		let next: HTMLElement | undefined;
		if (event.key === "ArrowRight") next = all[at + 1];
		else if (event.key === "ArrowLeft") next = all[at - 1];
		else if (event.key === "ArrowDown") next = grid ? vertical(all, target, true) : all[at + 1];
		else if (event.key === "ArrowUp") next = grid ? vertical(all, target, false) : all[at - 1];
		else if (event.key === "Home") next = all[0];
		else if (event.key === "End") next = all.at(-1);
		else return;
		event.preventDefault();
		next?.focus();
	}

	function onkeyup(event: KeyboardEvent) {
		if (event.key === " " && (event.target as HTMLElement).matches("[data-nav]")) event.preventDefault();
	}
</script>

{#snippet newField()}
	<NameField
		class="new-field"
		label="New playlist name"
		placeholder="Name your playlist"
		leave="keep"
		onsave={(name) => {
			create(name);
		}}
		oncancel={(via) => {
			creating = false;
			// Back to what opened it, the toolbar's New playlist (it rides in the band: no scroll).
			if (via === "key") document.querySelector<HTMLElement>(".new-main")?.focus({ preventScroll: true });
		}}
	/>
{/snippet}

{#snippet body()}
	<div class="body" class:grid>
		{#if playlistsIndex.all.length === 0 && !creating}
			<!-- S38f: nothing at all. -->
			<div class="state">
				<ListMusic class="state-icon" />
				<p class="text-sm font-medium">No playlists yet</p>
				<p class="text-[13px] text-muted-foreground">Make one and add songs from your library, or import one from YouTube or SoundCloud.</p>
				<button type="button" class="page-button mt-3 inline-flex items-center gap-2 text-[13px] font-medium" onclick={startNew}>
					<Plus class="size-4" />
					New playlist
				</button>
			</div>
		{:else if results.length === 0 && !creating}
			<!-- S38f: nothing matches the search or the kind. -->
			<div class="state">
				<p class="text-sm font-medium">
					{playlistsIndex.searching ? `No playlists match “${playlistsIndex.query.trim()}”` : "No playlists of this kind"}
				</p>
				<p class="text-[13px] text-muted-foreground">
					{playlistsIndex.searching && playlistsIndex.kind !== "all"
						? "Try a shorter name, or show every kind."
						: playlistsIndex.searching
							? "Try a shorter name."
							: "Show every kind, or make one."}
				</p>
				<button type="button" class="page-button mt-3 inline-flex items-center text-[13px] font-medium" onclick={() => playlistsIndex.clear()}>
					Clear filters
				</button>
			</div>
		{:else}
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<ul
				bind:this={collection}
				class={grid ? "cards" : "rows"}
				aria-label="Playlists"
				{onkeydown}
				{onkeyup}
			>
				{#if creating}
					<li>
						{#if grid}
							<div class="new-card">
								<span class="new-cover" aria-hidden="true"><Plus class="size-8" /></span>
								{@render newField()}
								<span class="new-hint">Enter to make it · Esc to cancel</span>
							</div>
						{:else}
							<div class="new-row">
								<span class="new-cover small" aria-hidden="true"><Plus class="size-4" /></span>
								{@render newField()}
								<span class="new-hint">Enter to make it · Esc to cancel</span>
							</div>
						{/if}
					</li>
				{/if}
				{#each results as item (item.id)}
					<li>
						{#if grid}
							<PlaylistCard
								{item}
								renaming={renaming === item.id}
								groups={menuFor(item)}
								onopen={() => open(item)}
								onrename={(name) => rename(item, name)}
								onrenameend={(refocus) => {
									renaming = null;
									if (refocus) focusCard(item.id);
								}}
							/>
						{:else}
							<PlaylistListRow
								{item}
								renaming={renaming === item.id}
								groups={menuFor(item)}
								onopen={() => open(item)}
								onrename={(name) => rename(item, name)}
								onrenameend={(refocus) => {
									renaming = null;
									if (refocus) focusCard(item.id);
								}}
							/>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/snippet}

{#snippet head()}
	<PlaylistsHeader {mode} {collapsed} onnew={startNew} {dock} />
{/snippet}

{#snippet notice()}
	<NoticeStrip />
{/snippet}

<PageFrame {reach} {pin} bind:scroller {onscroll} head={mode === "scroll" ? undefined : head} aside={notice}>
	{#if mode === "scroll"}
		<PlaylistsHeader
			{mode}
			onnew={startNew}
			{dock}
			bind:pinHeight
			bind:titleHeight
		>
			{@render body()}
		</PlaylistsHeader>
	{:else}
		{@render body()}
	{/if}
</PageFrame>

<style>
	/* The covers' and rows' left edge on the title's (32px): the cards' 8px box and the rows' 12px padding come out of it. */
	.body {
		padding: 0 20px 32px;
	}

	.body.grid {
		padding-inline: 24px;
	}

	.cards {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
		gap: 8px 8px;
	}

	.rows {
		display: flex;
		flex-direction: column;
	}

	/* A card's or row's open menu over the ones after it. */
	.cards > li:has(:global(.pill.open)),
	.rows > li:has(:global(.pill.open)) {
		position: relative;
		z-index: 2;
	}

	.state {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 4px;
		padding: 24px 12px;
	}

	.state :global(.state-icon) {
		width: 28px;
		height: 28px;
		margin-bottom: 8px;
		color: var(--muted-foreground);
	}

	.state :global(.page-button:focus-visible) {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	/* New playlist: a card in the grid's first place, the cover's square drawn as a dashed outline. */
	.new-card {
		display: flex;
		flex-direction: column;
		gap: 10px;
		padding: 8px;
	}

	.new-cover {
		display: grid;
		aspect-ratio: 1;
		place-items: center;
		border-radius: 8px;
		border: 1.5px dashed color-mix(in oklch, var(--foreground) 28%, transparent);
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
		color: var(--muted-foreground);
	}

	.new-cover.small {
		width: 40px;
		height: 40px;
		border-radius: 6px;
	}

	.new-card :global(.new-field),
	.new-row :global(.new-field) {
		padding-inline: 2px;
		font-size: 13px;
		font-weight: 600;
		line-height: 18px;
	}

	.new-hint {
		padding-inline: 2px;
		color: var(--muted-foreground);
		font-size: 12px;
		line-height: 16px;
	}

	.new-card .new-hint {
		margin-top: -8px;
	}

	.new-row {
		display: grid;
		grid-template-columns: 40px minmax(0, 18rem) auto;
		align-items: center;
		column-gap: 12px;
		border-radius: 8px;
		background: color-mix(in oklch, var(--foreground) 4%, transparent);
		padding: 8px 16px 8px 12px;
	}
</style>
