<script lang="ts">
	import ArrowDownWideNarrow from "@lucide/svelte/icons/arrow-down-wide-narrow";
	import ArrowUpNarrowWide from "@lucide/svelte/icons/arrow-up-narrow-wide";
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import RefreshCw from "@lucide/svelte/icons/refresh-cw";
	import X from "@lucide/svelte/icons/x";
	import { tick, type Snippet } from "svelte";
	import { coverSeed } from "../../../data/cover";
	import { songs } from "../../../data/format";
	import { library } from "../../../data/tracks";
	import ActiveFilters from "../library/ActiveFilters.svelte";
	import ChoiceMenu from "../library/ChoiceMenu.svelte";
	import { defaultDirection, pageLook, type Direction, type TitleMode } from "../library/library.svelte";
	import PageHeader, { type BandGlow, type Dock } from "../library/PageHeader.svelte";
	import TagsPopover from "../library/TagsPopover.svelte";
	import { formatLibraryTotal } from "../library/total";
	import { sidebar } from "../sidebar/sidebar.svelte";
	import AddPicker from "./AddPicker.svelte";
	import { playlistCover } from "./covers.svelte";
	import { playlistNotice } from "./notice.svelte";
	import {
		ARTISTS,
		kindLabel,
		PLAYLIST_SORT_OPTIONS,
		playlistDirectional,
		playlistLook,
		providerOf,
		syncedAgo,
		type PlaylistPage,
		type PlaylistSort,
	} from "./playlist-page.svelte";

	/**
	 * The playlist page's head (S35a, b, d, f), on the library's shared
	 * `PageHeader`: the same toolbar row, sizes, corners, style, filter
	 * button, docking and docked name, from the same switches (`pageLook`),
	 * so moving between the two pages changes what the head says, never how
	 * it behaves.
	 *
	 * The title block (S35a): the cover (176px or 232px, the sidebar's cover
	 * for the same playlist, so the two read as one object) on the left; on its
	 * right, from the top: what kind of playlist it is (`kindLabel`, from the
	 * sidebar's `playlistFacts`), the name, the meta ("42 songs · 2 hr 31
	 * min"; while filtering, "12 of 42 songs") and, under it, the line only
	 * this kind has (S35d). The text sits on the cover's bottom edge, so the
	 * meta and the kind's line lead straight into the toolbar under them.
	 *
	 * Rename in place: the name is a button; a click (or Rename in the ⋯
	 * menu) swaps it for a field in the same type, Enter saves, Escape
	 * cancels, an empty name is refused with a word under the field; leaving
	 * the field saves a valid name and drops an empty one.
	 *
	 * Per kind (S35d): made by you, "Add songs" (a picker over the library);
	 * automatic, "Filling from:" its artists as chips (× stops filling from
	 * one, its songs leave; "+ Add artist" picks another, its songs join),
	 * six then "+N"; imported, where it comes from and when it last synced,
	 * and Sync (fake: a second's spin, then "synced just now").
	 *
	 * The toolbar (S35b): Play, Shuffle, the search button, Tags (this
	 * playlist's own filter), Sort ("Custom order" first, then the library's
	 * sorts without Default, `PLAYLIST_SORT_OPTIONS`), and ⋯ where the
	 * library has View: Rename, Change cover (fake: another generated
	 * gradient, Undo in the strip), Pin to sidebar / Unpin (the sidebar's own
	 * pins, `sidebar.togglePin`), Export (not wired in the lab: the strip
	 * says so) and Delete playlist (at once, the page offers Undo).
	 *
	 * Docked (S32 decision, L45, S35b): this page's name only lives here, so
	 * the docked name carries it: a 20px cover, then "Late night drive · 42
	 * songs".
	 *
	 * Description (S36f), under the name, muted 13px: two lines, then
	 * "more" at the end of the second opens it whole ("less" folds it back;
	 * shown only when the text is cut). A click on the text edits it in
	 * place, a field in the same type and width so nothing jumps: Enter or
	 * leaving the field saves, Escape cancels, saving it empty clears it.
	 * No description: "Add a description" in its place, the same field on a
	 * click. The meta line follows it, as on Spotify.
	 *
	 * Cover (S36e, lab "Cover": 176 / 232): its size, `--cover`. The
	 * playlist's backdrop is the view's (`PlaylistView`), behind the whole
	 * column, not this block's.
	 *
	 * Scrim (S36c, over the Blurred cover): the picture behind the header is
	 * left bright (reference 1, L61), so the text block carries its own: a
	 * soft patch of the surface the size of the text, not of the column, so
	 * the picture beside the text keeps its light. The backdrop brings every
	 * cover's header to the same peak grey (`coverTones`' `HEAD_TARGET`),
	 * so one strength holds 4.5:1 for the muted text over all of them. While
	 * renaming or describing, the block takes the column's width so the
	 * field keeps the room the text had.
	 */
	interface Props {
		page: PlaylistPage;
		mode: TitleMode;
		collapsed?: boolean;
		/** A scrim behind the title block's text (over the Blurred cover). */
		scrim?: boolean;
		onPlay: () => void;
		onShuffle: () => void;
		children?: Snippet;
		pinHeight?: number;
		titleHeight?: number;
		dock?: Dock | null;
		/** Over a backdrop (S36d): the band's fill, frost and layer, passed to `PageHeader`. */
		bandFill?: string | null;
		bandFrost?: boolean;
		bandLayer?: Snippet;
		/** Under the bar: the stuck band wears the Toolbar tone (S43a). */
		toned?: boolean;
		/** Toolbar backdrop Hint (S43c): the glow behind the docked cover. */
		glow?: BandGlow | null;
	}

	let {
		page,
		mode,
		collapsed = false,
		scrim = false,
		onPlay,
		onShuffle,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
		bandFill = null,
		bandFrost = false,
		bandLayer,
		toned = true,
		glow = null,
	}: Props = $props();

	/** The title block's last line: the docked name waits until it has scrolled out. */
	let lastLine = $state<HTMLElement | null>(null);
	let nameButton = $state<HTMLButtonElement | null>(null);
	let nameField = $state<HTMLInputElement | null>(null);

	let renaming = $state(false);
	let draft = $state("");
	let renameError = $state<string | null>(null);

	let describing = $state(false);
	let descriptionDraft = $state("");
	let descriptionField = $state<HTMLTextAreaElement | null>(null);
	let descriptionText = $state<HTMLElement | null>(null);
	let descriptionButton = $state<HTMLButtonElement | null>(null);
	/** The description shown whole ("more"); cut: it overflows two lines. */
	let descriptionOpen = $state(false);
	let descriptionCut = $state(false);

	const compact = $derived(pageLook.labels === "compact");
	const cover = $derived(playlistCover(page.coverSeed));
	const count = $derived(page.trackIds.length);

	const meta = $derived(
		page.filtering
			? `${page.results.length} of ${songs(count)}`
			: [songs(count), formatLibraryTotal(page.totalSecs)].filter((m): m is string => !!m).join(" · "),
	);

	const docked = $derived(
		pageLook.dockedName
			? { name: page.name, meta: songs(page.filtering ? page.results.length : count), cover }
			: null,
	);

	async function startRename() {
		draft = page.name;
		renameError = null;
		renaming = true;
		await tick();
		nameField?.focus({ preventScroll: true });
		nameField?.select();
	}

	async function startDescribe() {
		descriptionDraft = page.description;
		describing = true;
		await tick();
		descriptionField?.focus({ preventScroll: true });
		descriptionField?.setSelectionRange(descriptionDraft.length, descriptionDraft.length);
	}

	async function endDescribe(save: boolean) {
		if (!describing) return;
		if (save) page.describe(descriptionDraft);
		describing = false;
		await tick();
		descriptionButton?.focus({ preventScroll: true });
	}

	/** Cut: measured while folded (the text's own height against its two-line box), on every change of text or width. */
	$effect(() => {
		const node = descriptionText;
		if (!node) return;
		void page.description;
		const measure = () => {
			if (!descriptionOpen) descriptionCut = node.scrollHeight > node.clientHeight + 1;
		};
		measure();
		const observer = new ResizeObserver(measure);
		observer.observe(node);
		return () => observer.disconnect();
	});

	async function endRename(save: boolean) {
		if (!renaming) return;
		if (save && !page.rename(draft)) {
			renameError = "A playlist needs a name.";
			return;
		}
		renaming = false;
		renameError = null;
		await tick();
		nameButton?.focus({ preventScroll: true });
	}

	const option = $derived(PLAYLIST_SORT_OPTIONS.find((o) => o.id === page.sort)!);

	const sortGroups = $derived.by(() => {
		const groups = [
			{
				label: "Sort by",
				options: PLAYLIST_SORT_OPTIONS.map((o) => ({ value: o.id as string, label: o.label, hint: o.hint })),
				value: page.sort as string,
				onselect: (v: string) => {
					page.sort = v as PlaylistSort;
				},
			},
		];
		if (page.sort !== "custom") {
			const natural = defaultDirection(page.sort);
			const other: Direction = natural === "asc" ? "desc" : "asc";
			groups.push({
				label: "Order",
				options: [natural, other].map((d) => ({ value: d, label: d === "asc" ? option.asc : option.desc, hint: undefined })),
				value: page.direction,
				onselect: (v: string) => {
					page.direction = v as Direction;
				},
			});
		}
		return groups;
	});

	const pinned = $derived(sidebar.isPinned(page.id));

	const moreGroups = $derived([
		{
			kind: "action" as const,
			label: "Playlist",
			options: [
				{ value: "rename", label: "Rename" },
				{ value: "cover", label: "Change cover", hint: "Lab: picks another generated cover." },
				{ value: "pin", label: pinned ? "Unpin from sidebar" : "Pin to sidebar" },
				{ value: "export", label: "Export", hint: "Not wired in the lab." },
			],
			onselect: onMore,
		},
		{
			kind: "action" as const,
			label: "Delete",
			options: [{ value: "delete", label: "Delete playlist", danger: true }],
			onselect: onMore,
		},
	]);

	function onMore(value: string) {
		switch (value) {
			case "rename":
				startRename();
				break;
			case "cover": {
				const before = page.coverSeed;
				page.changeCover();
				playlistNotice.show({ message: "New cover (lab: another generated one)", action: { label: "Undo", run: () => (page.coverSeed = before) } });
				break;
			}
			case "pin":
				sidebar.togglePin(page.id);
				playlistNotice.show({ message: sidebar.isPinned(page.id) ? `Pinned “${page.name}” to the sidebar` : `Unpinned “${page.name}”` });
				break;
			case "export":
				playlistNotice.show({ message: "Export is not wired in the lab: no file was written" });
				break;
			case "delete":
				page.deleted = true;
				playlistNotice.show({ message: `Deleted “${page.name}”`, action: { label: "Undo", run: () => (page.deleted = false) } });
				break;
		}
	}

	/** Automatic: the first six artists, the rest behind "+N". */
	let allArtists = $state(false);
	const ARTIST_CHIPS = 6;
	const shownArtists = $derived(allArtists ? page.artists : page.artists.slice(0, ARTIST_CHIPS));

	function searchSongs(query: string) {
		return library
			.filter((t) => query === "" || t.title.toLowerCase().includes(query) || t.artist.toLowerCase().includes(query))
			.map((t) => ({ id: t.id, title: t.title, subtitle: t.artist, cover: coverSeed(t) }));
	}

	function searchArtists(query: string) {
		return ARTISTS.filter((a) => query === "" || a.toLowerCase().includes(query)).map((a) => ({ id: a, title: a }));
	}
</script>

{#snippet kindLine()}
	{#if page.kind === "automatic"}
		<div class="flex flex-wrap items-center gap-1.5">
			<span class="mr-1 text-[12px] text-muted-foreground">Filling from:</span>
			{#each shownArtists as artist (artist)}
				<span class="artist-chip">
					<span class="truncate">{artist}</span>
					<button type="button" class="remove" aria-label="Stop filling from {artist}" title="Stop filling from {artist}" onclick={() => page.removeArtist(artist)}>
						<X class="size-3" />
					</button>
				</span>
			{/each}
			{#if page.artists.length > ARTIST_CHIPS}
				<button type="button" class="more-chip" onclick={() => (allArtists = !allArtists)}>
					{allArtists ? "Fewer" : `+${page.artists.length - ARTIST_CHIPS}`}
				</button>
			{/if}
			<AddPicker
				quiet
				label="Add artist"
				placeholder="Search artists"
				search={searchArtists}
				added={(a) => page.artists.includes(a)}
				onadd={(a) => page.addArtist(a)}
				empty="No artist by that name in the library."
				note="Their songs in the library join the playlist."
			/>
		</div>
	{:else if page.kind === "imported"}
		<div class="flex items-center gap-3">
			<span class="text-[12px] text-muted-foreground">From {providerOf(page.id)} · {page.syncing ? "syncing…" : syncedAgo(page.syncedHours)}</span>
			<button
				type="button"
				class="sync inline-flex items-center gap-1.5 text-[12px] font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
				class:spinning={page.syncing}
				disabled={page.syncing}
				onclick={() => page.sync()}
			>
				<RefreshCw class="size-3.5" />
				Sync
			</button>
		</div>
	{:else}
		<AddPicker
			label="Add songs"
			placeholder="Search the library"
			search={searchSongs}
			added={(id) => page.has(id)}
			onadd={(id) => page.add(id)}
		/>
	{/if}
{/snippet}

{#snippet description()}
	{#if describing}
		<textarea
			bind:this={descriptionField}
			bind:value={descriptionDraft}
			class="description description-field"
			aria-label="Playlist description"
			placeholder="Add a description"
			rows="2"
			onkeydown={(e) => {
				if (e.key === "Enter" && !e.shiftKey) {
					e.preventDefault();
					endDescribe(true);
				} else if (e.key === "Escape") {
					e.preventDefault();
					e.stopPropagation();
					endDescribe(false);
				}
			}}
			onblur={() => endDescribe(true)}
		></textarea>
	{:else if page.description}
		<div class="description-row">
			<button
				bind:this={descriptionButton}
				type="button"
				class="description description-button"
				class:open={descriptionOpen}
				title="Click to edit the description"
				onclick={startDescribe}
			>
				<span bind:this={descriptionText} class="description-text">{page.description}</span>
			</button>
			{#if descriptionCut || descriptionOpen}
				<button type="button" class="description-more" aria-expanded={descriptionOpen} onclick={() => (descriptionOpen = !descriptionOpen)}>
					{descriptionOpen ? "less" : "more"}
				</button>
			{/if}
		</div>
	{:else}
		<button bind:this={descriptionButton} type="button" class="description description-button description-empty" onclick={startDescribe}>
			Add a description
		</button>
	{/if}
{/snippet}

{#snippet title()}
	<div class="title-row" style:--cover="{playlistLook.coverSize}px">
		<span class="cover" style:background={cover} aria-hidden="true"></span>
		<div class="flex min-w-0 flex-1 flex-col">
			<div class="text-block" class:scrim class:editing={renaming || describing}>
				<span class="kind">{kindLabel(page.id, page.kind)}</span>
				{#if renaming}
					<input
						bind:this={nameField}
						bind:value={draft}
						class="name name-field"
						aria-label="Playlist name"
						aria-invalid={renameError !== null}
						aria-describedby={renameError ? "playlist-rename-error" : undefined}
						oninput={() => (renameError = null)}
						onkeydown={(e) => {
							if (e.key === "Enter") {
								e.preventDefault();
								endRename(true);
							} else if (e.key === "Escape") {
								e.preventDefault();
								e.stopPropagation();
								endRename(false);
							}
						}}
						onblur={() => {
							if (draft.trim() === "") endRename(false);
							else endRename(true);
						}}
					/>
				{:else}
					<h1 class="min-w-0">
						<button bind:this={nameButton} type="button" class="name name-button" title="Click to rename" onclick={startRename}>
							{page.name}
						</button>
					</h1>
				{/if}
				{#if renameError}
					<p id="playlist-rename-error" class="text-[12px] text-destructive">{renameError}</p>
				{:else}
					{@render description()}
					<p class="mt-1 truncate text-[13px] text-muted-foreground">{meta}</p>
				{/if}
				<div class="mt-3" bind:this={lastLine}>
					{@render kindLine()}
				</div>
			</div>
		</div>
	</div>
{/snippet}

{#snippet tools()}
	<TagsPopover {compact} filter={page.tags} />

	<ChoiceMenu label="Sort: {option.label}" groups={sortGroups}>
		{#snippet trigger()}
			{#if playlistDirectional(page.sort)}
				{#if page.direction === "desc"}
					<ArrowDownWideNarrow class="size-4 text-muted-foreground" />
				{:else}
					<ArrowUpNarrowWide class="size-4 text-muted-foreground" />
				{/if}
			{/if}
			<span>{option.label}</span>
			<ChevronDown class="size-3.5 text-muted-foreground" />
		{/snippet}
	</ChoiceMenu>

	<ChoiceMenu label="More for {page.name}" groups={moreGroups} width={192} square>
		{#snippet trigger()}
			<Ellipsis class="size-4" />
		{/snippet}
	</ChoiceMenu>
{/snippet}

{#snippet filters()}
	<ActiveFilters filter={page.tags} />
{/snippet}

<PageHeader
	{mode}
	{collapsed}
	empty={page.trackIds.length === 0}
	{onPlay}
	{onShuffle}
	label={page.name}
	filterLabel="Filter playlist"
	bind:query={page.query}
	{title}
	watch={lastLine}
	{docked}
	{tools}
	strip={page.tags.tagFiltering ? filters : undefined}
	{dock}
	{bandFill}
	{bandFrost}
	{bandLayer}
	{toned}
	{glow}
	bind:pinHeight
	bind:titleHeight
>
	{@render children?.()}
</PageHeader>

<style>
	/* The cover and the text on one bottom line; a spacing below 0 (the raised panel's row, `--head-top`) moves the block, never the toolbar. */
	.title-row {
		container: playlist-title / inline-size;
		display: flex;
		align-items: flex-end;
		gap: 24px;
		margin-top: min(var(--head-top, 0px), 0px);
	}

	.cover {
		width: var(--cover);
		height: var(--cover);
		flex-shrink: 0;
		border-radius: 10px;
		box-shadow: 0 10px 30px -12px rgb(0 0 0 / 0.55);
	}

	/* As wide as its text (the scrim's size); the column's width while a field is open. */
	.text-block {
		position: relative;
		display: flex;
		width: fit-content;
		min-width: 0;
		max-width: 100%;
		flex-direction: column;
	}

	.text-block.editing {
		width: auto;
	}

	/* Behind the text, under the cover too (the title row is a stacking context): a feathered patch, full strength over the text itself. */
	.text-block.scrim::before {
		position: absolute;
		inset: -28px -36px -24px -20px;
		z-index: -1;
		border-radius: 32px;
		background: color-mix(in srgb, var(--background) 50%, transparent);
		filter: blur(14px);
		content: "";
		pointer-events: none;
	}

	.kind {
		font-size: 12px;
		font-weight: 500;
		color: var(--muted-foreground);
	}

	/* The name: the page's identity, a step over the library's 28px; the field in the same type, so the swap does not move a line. */
	.name {
		display: block;
		max-width: 100%;
		overflow: hidden;
		margin-top: 2px;
		font-size: 36px;
		font-weight: 700;
		line-height: 1.15;
		letter-spacing: -0.02em;
		text-align: left;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.name-button {
		border-radius: 6px;
		cursor: text;
	}

	.name-button:hover {
		text-decoration: underline;
		text-decoration-color: color-mix(in oklch, var(--foreground) 30%, transparent);
		text-decoration-thickness: 2px;
		text-underline-offset: 6px;
	}

	.name-button:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.name-field {
		width: 100%;
		border-radius: 0;
		background: transparent;
		color: inherit;
		outline: none;
		box-shadow: inset 0 -2px 0 color-mix(in oklch, var(--foreground) 40%, transparent);
	}

	.name-field[aria-invalid="true"] {
		box-shadow: inset 0 -2px 0 var(--destructive);
	}

	/* The description: muted 13px, two lines; the field takes the same box, so editing moves nothing but what grows. */
	.description {
		display: block;
		width: 100%;
		max-width: 44rem;
		margin-top: 4px;
		font-size: 13px;
		line-height: 20px;
		color: var(--muted-foreground);
		text-align: left;
	}

	.description-row {
		display: flex;
		max-width: 44rem;
		align-items: flex-end;
		gap: 8px;
	}

	.description-row .description {
		min-width: 0;
		flex: 1 1 auto;
	}

	.description-button {
		border-radius: 4px;
		cursor: text;
	}

	.description-button:hover .description-text,
	.description-empty:hover {
		color: var(--foreground);
	}

	.description-button:focus-visible,
	.description-more:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.description-text {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.open .description-text {
		display: block;
		-webkit-line-clamp: unset;
		line-clamp: unset;
	}

	.description-more {
		flex-shrink: 0;
		border-radius: 4px;
		font-size: 13px;
		font-weight: 600;
		line-height: 20px;
		color: var(--foreground);
	}

	.description-more:hover {
		text-decoration: underline;
	}

	.description-field {
		field-sizing: content;
		min-height: 40px;
		resize: none;
		border-radius: 0;
		background: transparent;
		color: var(--foreground);
		outline: none;
		box-shadow: inset 0 -1px 0 color-mix(in oklch, var(--foreground) 40%, transparent);
	}

	.description-field::placeholder {
		color: var(--muted-foreground);
	}

	/* Chips like the tag filters' (`TagChip` md), without a colour: an artist is not a tag. */
	.artist-chip {
		display: inline-flex;
		max-width: 11rem;
		height: 26px;
		align-items: center;
		gap: 4px;
		border-radius: 999px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		padding: 0 5px 0 10px;
		font-size: 12px;
		font-weight: 500;
	}

	.artist-chip .remove {
		display: grid;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 999px;
		opacity: 0.6;
		transition:
			opacity 120ms var(--ease-standard),
			background-color 120ms var(--ease-standard);
	}

	.artist-chip .remove:hover,
	.artist-chip .remove:focus-visible {
		opacity: 1;
		background: color-mix(in oklch, var(--foreground) 12%, transparent);
		outline: none;
	}

	.more-chip {
		height: 26px;
		border-radius: 999px;
		padding-inline: 9px;
		color: var(--muted-foreground);
		font-size: 12px;
		font-weight: 500;
	}

	.more-chip:hover {
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
		color: var(--foreground);
	}

	.sync {
		height: 26px;
		border-radius: 8px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		padding-inline: 10px;
		transition: background-color 120ms var(--ease-standard);
	}

	.sync:hover:not(:disabled) {
		background: color-mix(in oklch, var(--foreground) 12%, transparent);
	}

	.sync:disabled {
		color: var(--muted-foreground);
	}

	.spinning :global(svg) {
		animation: spin 900ms linear infinite;
	}

	@keyframes spin {
		to {
			rotate: 360deg;
		}
	}

	/* A narrow page: the cover steps down so the name keeps its room. */
	@container playlist-title (max-width: 560px) {
		.cover {
			width: 112px;
			height: 112px;
		}

		.name {
			font-size: 28px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.spinning :global(svg) {
			animation-duration: 3s;
		}
	}
</style>
