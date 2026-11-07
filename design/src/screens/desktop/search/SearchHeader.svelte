<script lang="ts">
	import LoaderCircle from "@lucide/svelte/icons/loader-circle";
	import Search from "@lucide/svelte/icons/search";
	import X from "@lucide/svelte/icons/x";
	import type { Snippet } from "svelte";
	import { KIND_LABELS, KINDS, SOURCES } from "../../../data/catalogue";
	import type { TitleMode } from "../library/library.svelte";
	import PageHeader, { type Dock } from "../library/PageHeader.svelte";
	import { searchState } from "./search.svelte";

	/**
	 * The Search page's head (S40b, c, i), on the shared `PageHeader`: the
	 * same title block, toolbar row, sizes, corners, style and docking as the
	 * library, a playlist and the Playlists index, from the same switches
	 * (`pageLook`).
	 *
	 * Title "Search", the meta line saying what the list is ("25 songs on YT
	 * Music"). The toolbar row: the search field first, at the x Play has on
	 * the library's toolbar, wide (up to 36rem) and a step taller than the
	 * other controls (36px over 28: the hero, S40b), focused on open; on the
	 * right the source as one segmented control, YT Music · YouTube ·
	 * SoundCloud, in the app's order (remembered; switching keeps the query
	 * and reruns it there). Under the row, pinned with it (the library's
	 * active filters' place): the kind chips Songs · Playlists · Artists,
	 * one always selected; a kind the source cannot answer stays in its
	 * place, dimmed, with a tooltip saying where it can be found (S40c), so
	 * nothing appears, disappears or moves when the source changes (the
	 * app's second tab row came and went per source). Errors: one line under
	 * the chips with Retry (S40i).
	 *
	 * Docking: the row is the band's (S32): it docks in the title bar row as
	 * the page scrolls, the field keeping focus and text through the
	 * handoff. The field's 36px fits the 48px bar row with 6px over it (the
	 * band's top padding set to 6px here instead of the head's 10px for 28px
	 * controls), so its centre stays on the bar's centre line; the chips
	 * dock under it, as the library's filters strip does.
	 *
	 * Interim, as on the Playlists index (until `PageHeader` has an actions
	 * slot, T42): `PageHeader` always draws Play and Shuffle at the row's
	 * start and its own filter at the right group's start; neither belongs
	 * on a search page, so this head removes both (`display: none`: out of
	 * the tab order and the accessibility tree), and the free space (the
	 * docked name's room: the field says where you are). The right group is
	 * unwrapped (`display: contents`) so the field becomes the row's first
	 * item. All of it is this head's scoped CSS (`.search-head`).
	 *
	 * Keys: `Ctrl+F` anywhere and `/` outside a field focus the field (caught
	 * before `PageHeader`'s own handler, whose filter is hidden here); Enter
	 * searches now (no debounce); Escape clears it.
	 */
	interface Props {
		mode: TitleMode;
		collapsed?: boolean;
		children?: Snippet;
		pinHeight?: number;
		titleHeight?: number;
		dock?: Dock | null;
		/** Focus the field on mount (not when the page opens on a result). */
		autofocus?: boolean;
	}

	let {
		mode,
		collapsed = false,
		children,
		pinHeight = $bindable(0),
		titleHeight = $bindable(0),
		dock = null,
		autofocus = true,
	}: Props = $props();

	let field = $state<HTMLInputElement | null>(null);
	/** `PageHeader`'s own filter text: hidden here, never typed in. */
	let unused = $state("");

	const info = $derived(searchState.info);
	const answer = $derived(searchState.answer);

	const meta = $derived.by(() => {
		if (searchState.blank || !answer) return `${KIND_LABELS[searchState.kind]} on ${info.name}`;
		const n = answer.results.length;
		const word = KIND_LABELS[answer.kind].toLowerCase();
		const one = word.slice(0, -1);
		return `${n === 0 ? "No" : n} ${n === 1 ? one : word} on ${SOURCES.find((s) => s.id === answer.source)!.name}`;
	});

	function focusField() {
		// The field rides in the sticky band: a plain focus() would scroll the list to its place in the flow.
		field?.focus({ preventScroll: true });
		field?.select();
	}

	/**
	 * Focused on open (S40b), and again whenever the field is made anew while
	 * nothing else holds focus: `PageHeader` first lays out without docking
	 * (the title bar's height is measured after the first frame) and then
	 * rebuilds its row in the docking branch, which drops the first field
	 * and its focus.
	 */
	$effect(() => {
		const el = field;
		if (!el || !autofocus) return;
		const active = document.activeElement;
		if (!active || active === document.body) el.focus({ preventScroll: true });
	});

	/** Before `PageHeader`'s bubbling handler (capture), which would focus its hidden filter. */
	$effect(() => {
		const onkeydown = (event: KeyboardEvent) => {
			if (event.defaultPrevented) return;
			const ctrlF = (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "f";
			const slash = event.key === "/" && !event.ctrlKey && !event.metaKey && !event.altKey;
			if (!ctrlF && !slash) return;
			if (slash && (event.target as HTMLElement | null)?.closest("input, textarea, select, [contenteditable]")) return;
			event.preventDefault();
			focusField();
		};
		window.addEventListener("keydown", onkeydown, { capture: true });
		return () => window.removeEventListener("keydown", onkeydown, { capture: true });
	});
</script>

{#snippet title()}
	<h1 class="heading truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Search</h1>
	<p class="mt-1 truncate text-[13px] text-muted-foreground">{meta}</p>
{/snippet}

{#snippet tools()}
	<div class="query" class:busy={searchState.busy}>
		<Search class="query-icon" />
		<input
			bind:this={field}
			value={searchState.query}
			type="search"
			placeholder="Search {info.name}"
			aria-label="Search {info.name}"
			aria-keyshortcuts="Control+F /"
			title="Search {info.name} (Ctrl+F or /)"
			autocomplete="off"
			spellcheck="false"
			oninput={(e) => searchState.type(e.currentTarget.value)}
			onkeydown={(e) => {
				if (e.key === "Enter") {
					e.preventDefault();
					searchState.runNow();
				} else if (e.key === "Escape" && searchState.query !== "") {
					e.preventDefault();
					searchState.type("");
				}
			}}
		/>
		{#if searchState.busy}
			<span class="end-icon" role="status" aria-label="Searching {info.name}"><LoaderCircle class="spinner" /></span>
		{:else if searchState.query !== ""}
			<button
				type="button"
				class="end-icon clear"
				aria-label="Clear search"
				onclick={() => {
					searchState.type("");
					focusField();
				}}
			>
				<X class="clear-icon" />
			</button>
		{/if}
	</div>

	<!-- The source: one choice, always one on (a segmented control, as the app's). -->
	<div class="sources" role="radiogroup" aria-label="Search on">
		{#each SOURCES as source (source.id)}
			{@const selected = searchState.source === source.id}
			<button
				type="button"
				role="radio"
				aria-checked={selected}
				class="source"
				class:selected
				onclick={() => searchState.setSource(source.id)}
			>
				{source.name}
			</button>
		{/each}
	</div>
{/snippet}

{#snippet strip()}
	<div class="kinds" role="radiogroup" aria-label="Search for">
		{#each KINDS as kind (kind)}
			{@const can = searchState.canSearch(searchState.source, kind)}
			{@const selected = searchState.kind === kind}
			<!-- Not `disabled`: a disabled button shows no tooltip, and the tooltip is the point. -->
			<button
				type="button"
				role="radio"
				aria-checked={selected}
				aria-disabled={!can}
				class="kind"
				class:selected
				class:unavailable={!can}
				title={can ? undefined : searchState.whyNot(kind)}
				onclick={() => searchState.setKind(kind)}
			>
				{KIND_LABELS[kind]}
			</button>
		{/each}
	</div>
	{#if searchState.error}
		<p class="error" role="alert">
			<span class="min-w-0 truncate">Couldn't search {info.name}: {searchState.error}.</span>
			<button type="button" class="retry" onclick={() => searchState.retry()}>Retry</button>
		</p>
	{/if}
{/snippet}

<div class="search-head" class:docking={dock?.toolbar === "bar"}>
	<PageHeader
		{mode}
		{collapsed}
		empty
		onPlay={() => {}}
		onShuffle={() => {}}
		label="Search"
		filterLabel="Search"
		bind:query={unused}
		{title}
		{tools}
		{strip}
		{dock}
		bind:pinHeight
		bind:titleHeight
	>
		{@render children?.()}
	</PageHeader>
</div>

<style>
	/* Holds the sticky band and the rows (it spans the list, so the band stays pinned). */
	.search-head {
		display: contents;
	}

	/* Under the bar: the field is 8px taller than the controls, so the pinned or folded row rises 4px to keep its centre on the others' line (S42d). */
	.search-head:not(.docking) {
		--pin-lift: 4px;
	}

	/* A spacing below 0 (the raised panel's row, `--head-top` from the head) moves the heading only. */
	.heading {
		margin-top: min(var(--head-top, 0px), 0px);
	}

	/* Interim (see above): no Play, Shuffle, filter or docked name here; the field takes Play's place. */
	.search-head :global(.toolbar > div:has(> button.primary)),
	.search-head :global(.toolbar > .free),
	.search-head :global(.toolbar > div.min-w-0:last-child > :first-child) {
		display: none;
	}

	.search-head :global(.toolbar > div.min-w-0:last-child) {
		display: contents;
	}

	/* Docked: the field (the controls' size and 8px) centred in the bar row, 4px less over it; the chips under it as before. */
	.search-head.docking :global(.pinned.docked) {
		padding-top: calc(var(--dock-pad) - 4px);
	}

	.query {
		--query-height: calc(var(--lib-control, 28px) + 8px);
		position: relative;
		display: flex;
		min-width: 12rem;
		max-width: 36rem;
		flex: 1 1 36rem;
		align-items: center;
	}

	.query :global(.query-icon) {
		position: absolute;
		left: 12px;
		width: 18px;
		height: 18px;
		color: var(--muted-foreground);
		pointer-events: none;
	}

	input {
		width: 100%;
		height: var(--query-height);
		border: 1px solid var(--lib-border, var(--border));
		border-radius: var(--lib-radius, 8px);
		background: var(--lib-fill, transparent);
		padding: 0 calc(var(--query-height) + 2px) 0 40px;
		color: var(--foreground);
		font-size: 15px;
		outline: none;
		transition:
			background-color 120ms var(--ease-standard),
			box-shadow 120ms var(--ease-standard);
	}

	input::placeholder {
		color: var(--muted-foreground);
	}

	/* The browser's own clear button: this field has its own. */
	input::-webkit-search-cancel-button {
		display: none;
	}

	input:hover {
		background: var(--lib-fill-hover, var(--accent));
	}

	/* As the library's filled field: the deeper fill and a 1px inset line, no heavy ring. */
	input:focus {
		background: var(--lib-fill-open, var(--accent));
		box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
	}

	.end-icon {
		position: absolute;
		right: calc((var(--query-height) - 24px) / 2);
		display: grid;
		width: 24px;
		height: 24px;
		place-items: center;
		border-radius: 999px;
		color: var(--muted-foreground);
	}

	.clear:hover {
		background: var(--accent);
		color: var(--foreground);
	}

	.end-icon :global(.clear-icon) {
		width: 14px;
		height: 14px;
	}

	.end-icon :global(.spinner) {
		width: 16px;
		height: 16px;
		animation: spin 900ms linear infinite;
	}

	@keyframes spin {
		to {
			rotate: 360deg;
		}
	}

	/* The source: a segmented control in the toolbar's size and corners, at the row's right end. */
	.sources {
		display: flex;
		height: var(--lib-control, 28px);
		flex-shrink: 0;
		align-items: center;
		gap: 2px;
		margin-left: auto;
		border-radius: var(--lib-radius, 8px);
		background: var(--lib-fill, color-mix(in oklch, var(--foreground) 8%, transparent));
		padding: 2px;
	}

	.source {
		height: 100%;
		border-radius: calc(var(--lib-radius, 8px) - 2px);
		padding-inline: 10px;
		color: var(--muted-foreground);
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		transition:
			background-color 120ms var(--ease-standard),
			color 120ms var(--ease-standard);
	}

	.source:hover {
		color: var(--foreground);
	}

	.source.selected {
		background: var(--background);
		color: var(--foreground);
		box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
	}

	.source:focus-visible,
	.kind:focus-visible,
	.retry:focus-visible,
	.clear:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.kinds {
		display: flex;
		align-items: center;
		gap: 8px;
	}

	/* Round, as the app's filter chips; the selected one the theme's bright fill. */
	.kind {
		height: 28px;
		border-radius: 999px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		padding-inline: 12px;
		font-size: 13px;
		font-weight: 500;
		transition:
			background-color 120ms var(--ease-standard),
			opacity 120ms var(--ease-standard);
	}

	.kind:hover {
		background: color-mix(in oklch, var(--foreground) 12%, transparent);
	}

	.kind.selected {
		background: var(--foreground);
		color: var(--background);
	}

	.kind.unavailable {
		opacity: 0.38;
		cursor: not-allowed;
	}

	.kind.unavailable:hover {
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
	}

	.error {
		display: flex;
		align-items: center;
		gap: 12px;
		margin-top: 10px;
		color: var(--destructive);
		font-size: 13px;
	}

	.retry {
		flex-shrink: 0;
		border-radius: 6px;
		padding: 2px 8px;
		color: var(--foreground);
		font-weight: 600;
	}

	.retry:hover {
		background: color-mix(in oklch, var(--foreground) 10%, transparent);
	}

	@media (prefers-reduced-motion: reduce) {
		.end-icon :global(.spinner) {
			animation-duration: 2400ms;
		}
	}
</style>
