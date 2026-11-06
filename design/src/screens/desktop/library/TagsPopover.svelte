<script lang="ts">
	import ArrowLeft from "@lucide/svelte/icons/arrow-left";
	import Check from "@lucide/svelte/icons/check";
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import Minus from "@lucide/svelte/icons/minus";
	import Pencil from "@lucide/svelte/icons/pencil";
	import Plus from "@lucide/svelte/icons/plus";
	import Search from "@lucide/svelte/icons/search";
	import Settings2 from "@lucide/svelte/icons/settings-2";
	import Sparkles from "@lucide/svelte/icons/sparkles";
	import TagIcon from "@lucide/svelte/icons/tag";
	import Trash2 from "@lucide/svelte/icons/trash-2";
	import { onMount, tick, untrack } from "svelte";
	import { PALETTE, tagHue, tagStore, type Tag } from "../../../data/tags.svelte";
	import { libraryState } from "./library.svelte";
	import type { TagFilter, TagMatch } from "./tag-filter.svelte";

	/**
	 * The library's Tags pill and popover (S29d), after the user's reference:
	 * Any / All / Exact, a tag search, Untagged, then one row per tag with a
	 * box, its colour dot, its name and its song count.
	 *
	 * Filter mode. A click includes a tag (or takes it back out). Excluding is
	 * visible rather than only on right-click: the count's slot shows a minus
	 * button while the row is hovered or focused; right-click and the `-` key
	 * do the same. An excluded tag's box shows a minus and its name is struck.
	 * Untagged is exclusive with included tags. Enter in the search includes
	 * the one tag left, or creates the tag when nothing is named so.
	 *
	 * Manage mode ("Manage" in the footer) turns the same popover into the tag
	 * manager, so tags no longer live only in Settings: rename inline (click the
	 * name or the pencil), colour swatches with Automatic (the dot), delete with
	 * Undo, create from the search field. Escape leaves a rename first, then
	 * closes; focus goes back to the pill.
	 *
	 * Compact (S34c): the pill is the tag icon alone (and the count badge
	 * while tags filter); its tooltip and accessible name say what it is and
	 * how many tags filter.
	 *
	 * Whose filter (S35b): the library's by default, or a page's own (the
	 * playlist page), so each list narrows on its own. The tags themselves,
	 * and the manager, are the same everywhere.
	 */

	interface Props {
		/** Icon only, no word and no chevron. */
		compact?: boolean;
		/** The filter this popover sets; the library's when not given. */
		filter?: TagFilter;
	}

	let { compact = false, filter = libraryState }: Props = $props();

	// Screenshots open the library's popover only (whose filter, once: the page does not swap it).
	const onLibrary = untrack(() => filter === libraryState);
	let open = $state(onLibrary && libraryState.tagsOpenOnLoad);
	let manage = $state(onLibrary && libraryState.manageOnLoad);
	let search = $state("");
	let renaming = $state<number | null>(null);
	let draft = $state("");
	let renameError = $state<string | null>(null);
	let colouring = $state<number | null>(null);

	let pill = $state<HTMLButtonElement | null>(null);
	let pop = $state<HTMLElement | null>(null);
	let field = $state<HTMLInputElement | null>(null);

	const activeCount = $derived(
		filter.included.length + filter.excluded.length + (filter.untagged ? 1 : 0),
	);

	const name = $derived(activeCount > 0 ? `Tags, ${activeCount} filtering` : "Tags");

	const needle = $derived(search.trim().toLowerCase());
	const visible = $derived(tagStore.tags.filter((t) => needle === "" || t.name.toLowerCase().includes(needle)));
	const showUntagged = $derived(!manage && (needle === "" || "untagged".includes(needle)));
	const canCreate = $derived(needle !== "" && !tagStore.find(search));

	const matches: { value: TagMatch; label: string }[] = [
		{ value: "any", label: "Any" },
		{ value: "all", label: "All" },
		{ value: "exact", label: "Exact" },
	];

	const meaning = $derived.by(() => {
		if (filter.untagged) return "Songs with no tags at all.";
		const base =
			filter.match === "any"
				? "Songs with at least one checked tag"
				: filter.match === "all"
					? "Songs with every checked tag"
					: "Songs with exactly the checked tags, no others";
		return filter.excluded.length > 0 ? `${base}, minus the struck ones.` : `${base}.`;
	});

	async function show() {
		open = true;
		await tick();
		field?.focus();
	}

	function close(returnFocus: boolean) {
		open = false;
		renaming = null;
		colouring = null;
		renameError = null;
		search = "";
		if (tagStore.lastDeleted) tagStore.lastDeleted = null;
		if (returnFocus) pill?.focus();
	}

	onMount(() => {
		if (open) tick().then(() => field?.focus());
	});

	function rows(): HTMLElement[] {
		return pop ? [...pop.querySelectorAll<HTMLElement>("[data-tag-main]")] : [];
	}

	function onpointerdown(event: PointerEvent) {
		if (!open) return;
		const target = event.target as Node | null;
		if (pop?.contains(target) || pill?.contains(target)) return;
		if ((target as Element | null)?.closest?.("[data-lab-chrome]")) return;
		close(false);
	}

	function onPopKeydown(event: KeyboardEvent) {
		if (event.key === "Escape") {
			event.preventDefault();
			event.stopPropagation();
			close(true);
			return;
		}
		if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
		const all = rows();
		const at = all.indexOf(document.activeElement as HTMLElement);
		if (at < 0 && document.activeElement !== field) return;
		event.preventDefault();
		if (document.activeElement === field) {
			if (event.key === "ArrowDown") all[0]?.focus();
			return;
		}
		if (event.key === "ArrowUp" && at === 0) field?.focus();
		else all[event.key === "ArrowDown" ? Math.min(at + 1, all.length - 1) : at - 1]?.focus();
	}

	function onFieldKeydown(event: KeyboardEvent) {
		if (event.key !== "Enter") return;
		event.preventDefault();
		const exact = tagStore.find(search);
		if (manage) {
			if (canCreate) create();
			return;
		}
		const target = exact ?? (visible.length === 1 ? visible[0] : null);
		if (target) {
			filter.toggleInclude(target.id);
			search = "";
		} else if (canCreate) create();
	}

	function create() {
		tagStore.create(search);
		search = "";
		field?.focus();
	}

	function onRowKeydown(event: KeyboardEvent, tag: Tag) {
		if (event.key === "-" || event.key === "x" || event.key === "Delete") {
			event.preventDefault();
			filter.toggleExclude(tag.id);
		}
	}

	async function startRename(tag: Tag) {
		colouring = null;
		renaming = tag.id;
		draft = tag.name;
		renameError = null;
		await tick();
		const input = pop?.querySelector<HTMLInputElement>("[data-rename]");
		input?.focus();
		input?.select();
	}

	function commitRename() {
		if (renaming === null) return;
		const id = renaming;
		if (draft.trim() === "") {
			renameError = "A tag needs a name.";
			return;
		}
		if (!tagStore.rename(id, draft)) {
			renameError = `Another tag is called “${draft.trim()}”.`;
			return;
		}
		renaming = null;
		renameError = null;
		tick().then(() => pop?.querySelector<HTMLElement>(`[data-name-of="${id}"]`)?.focus());
	}

	function cancelRename() {
		const id = renaming;
		renaming = null;
		renameError = null;
		tick().then(() => pop?.querySelector<HTMLElement>(`[data-name-of="${id}"]`)?.focus());
	}

	function remove(tag: Tag) {
		if (colouring === tag.id) colouring = null;
		tagStore.destroy(tag.id);
	}

	function count(n: number) {
		return n.toLocaleString("en-US");
	}
</script>

<svelte:window {onpointerdown} />

<div class="relative">
	<button
		bind:this={pill}
		type="button"
		class="pill"
		class:open
		class:active={activeCount > 0}
		class:square={compact}
		aria-haspopup="dialog"
		aria-expanded={open}
		aria-label={name}
		title={compact ? name : undefined}
		onclick={() => (open ? close(false) : show())}
	>
		<TagIcon class="size-4" />
		{#if !compact}
			<span class="label">Tags</span>
		{/if}
		{#if activeCount > 0}
			<span class="badge" aria-hidden="true">{activeCount}</span>
		{/if}
		{#if !compact}
			<ChevronDown class="size-3.5 text-muted-foreground" />
		{/if}
	</button>

	{#if open}
		<div
			bind:this={pop}
			class="pop absolute top-full right-0 z-50 mt-1.5 flex w-[296px] flex-col rounded-lg border bg-popover text-popover-foreground shadow-lg"
			role="dialog"
			aria-label={manage ? "Manage tags" : "Filter by tags"}
			tabindex="-1"
			onkeydown={onPopKeydown}
		>
			{#if manage}
				<div class="flex items-center gap-1.5 px-2 pt-2">
					<button
						type="button"
						class="icon-btn"
						aria-label="Back to the filter"
						onclick={() => {
							manage = false;
							renaming = null;
							colouring = null;
							tick().then(() => field?.focus());
						}}
					>
						<ArrowLeft class="size-4" />
					</button>
					<span class="text-[13px] font-semibold">Manage tags</span>
					<span class="ml-auto pr-1 text-[11px] text-muted-foreground tabular-nums">{tagStore.tags.length}</span>
				</div>
			{:else}
				<div class="px-2 pt-2">
					<div class="segmented" role="radiogroup" aria-label="Songs must match">
						{#each matches as option (option.value)}
							{@const checked = filter.match === option.value}
							<button
								type="button"
								role="radio"
								aria-checked={checked}
								class:checked
								disabled={filter.untagged}
								onclick={() => (filter.match = option.value)}
							>
								{option.label}
							</button>
						{/each}
					</div>
					<p class="mt-1.5 flex items-baseline gap-2 px-1 text-[11px] leading-snug text-muted-foreground">
						<span class="flex-1">{meaning}</span>
						{#if filter.tagFiltering}
							<button type="button" class="link" onclick={() => filter.clearTags()}>Clear</button>
						{/if}
					</p>
				</div>
			{/if}

			<div class="field-wrap relative px-2 pt-2 pb-1.5">
				{#if manage}
					<Plus class="field-icon size-3.5" />
				{:else}
					<Search class="field-icon size-3.5" />
				{/if}
				<input
					bind:this={field}
					bind:value={search}
					class="search"
					placeholder={manage ? "New tag, or search…" : "Search tags…"}
					aria-label={manage ? "New tag or search" : "Search tags"}
					onkeydown={onFieldKeydown}
				/>
			</div>

			<div class="list" role="group" aria-label="Tags">
				{#if showUntagged}
					{@const checked = filter.untagged}
					<div class="row">
						<button
							type="button"
							class="main"
							data-tag-main
							aria-pressed={checked}
							aria-label="Untagged, {count(tagStore.untaggedCount)} songs"
							onclick={() => filter.toggleUntagged()}
						>
							<span class="box" class:on={checked}>
								{#if checked}<Check class="size-3" stroke-width={3} />{/if}
							</span>
							<span class="dot hollow" aria-hidden="true"></span>
							<span class="name italic">Untagged</span>
						</button>
						<span class="slot"><span class="count">{count(tagStore.untaggedCount)}</span></span>
					</div>
					{#if visible.length > 0}
						<div class="mx-2 my-1 h-px bg-border" role="separator"></div>
					{/if}
				{/if}

				{#each visible as tag (tag.id)}
					{#if manage}
						{@const editing = renaming === tag.id}
						<div class="row manage" class:editing>
							<button
								type="button"
								class="swatch-dot"
								style:--tag-h={tagHue(tag.id, tag.color)}
								aria-label="Colour of {tag.name}"
								aria-expanded={colouring === tag.id}
								onclick={() => (colouring = colouring === tag.id ? null : tag.id)}
							></button>
							{#if editing}
								<input
									data-rename
									class="rename"
									bind:value={draft}
									aria-label="Rename {tag.name}"
									aria-invalid={renameError !== null}
									onkeydown={(e) => {
										if (e.key === "Enter") {
											e.preventDefault();
											commitRename();
										} else if (e.key === "Escape") {
											e.preventDefault();
											e.stopPropagation();
											cancelRename();
										}
									}}
									onblur={() => {
										if (renaming === tag.id && !tagStore.rename(tag.id, draft)) cancelRename();
										else if (renaming === tag.id) renaming = null;
									}}
								/>
							{:else}
								<button
									type="button"
									class="main name-btn"
									data-tag-main
									data-name-of={tag.id}
									title="Rename"
									onclick={() => startRename(tag)}
								>
									<span class="name">{tag.name}</span>
								</button>
								<span class="count">{count(tagStore.count(tag.id))}</span>
								<button type="button" class="icon-btn reveal" aria-label="Rename {tag.name}" onclick={() => startRename(tag)}>
									<Pencil class="size-3.5" />
								</button>
								<button type="button" class="icon-btn reveal danger" aria-label="Delete {tag.name}" onclick={() => remove(tag)}>
									<Trash2 class="size-3.5" />
								</button>
							{/if}
						</div>
						{#if editing && renameError}
							<p class="px-9 pb-1 text-[11px] text-destructive" role="alert">{renameError}</p>
						{/if}
						{#if colouring === tag.id}
							<div class="swatches" role="group" aria-label="Colour of {tag.name}">
								<button
									type="button"
									class="auto"
									class:selected={tag.color === null}
									aria-pressed={tag.color === null}
									title="Automatic: a colour from the palette, kept when renamed"
									onclick={() => tagStore.setColor(tag.id, null)}
								>
									<Sparkles class="size-3" />
									Auto
								</button>
								{#each PALETTE as color (color)}
									{@const selected = tag.color === color}
									<button
										type="button"
										class="swatch"
										class:selected
										style:--tag-h={tagHue(tag.id, color)}
										aria-label="{color}"
										aria-pressed={selected}
										title={color}
										onclick={() => tagStore.setColor(tag.id, color)}
									></button>
								{/each}
							</div>
						{/if}
					{:else}
						{@const state = filter.stateOf(tag.id)}
						<div class="row" class:excluded={state === "exclude"}>
							<button
								type="button"
								class="main"
								data-tag-main
								aria-pressed={state === "include"}
								aria-label="{tag.name}, {count(tagStore.count(tag.id))} songs{state === 'exclude' ? ', left out' : ''}"
								onclick={() => filter.toggleInclude(tag.id)}
								oncontextmenu={(e) => {
									e.preventDefault();
									filter.toggleExclude(tag.id);
								}}
								onkeydown={(e) => onRowKeydown(e, tag)}
							>
								<span class="box" class:on={state === "include"} class:off={state === "exclude"}>
									{#if state === "include"}
										<Check class="size-3" stroke-width={3} />
									{:else if state === "exclude"}
										<Minus class="size-3" stroke-width={3} />
									{/if}
								</span>
								<span class="dot" style:--tag-h={tagHue(tag.id, tag.color)} aria-hidden="true"></span>
								<span class="name">{tag.name}</span>
							</button>
							<span class="slot">
								<span class="count">{count(tagStore.count(tag.id))}</span>
								<button
									type="button"
									class="exclude"
									class:pressed={state === "exclude"}
									tabindex="-1"
									aria-label={state === "exclude" ? `Stop leaving out ${tag.name}` : `Leave out ${tag.name}`}
									title={state === "exclude" ? "Stop leaving out" : "Leave out songs with this tag"}
									onclick={() => filter.toggleExclude(tag.id)}
								>
									<Minus class="size-3.5" stroke-width={2.4} />
								</button>
							</span>
						</div>
					{/if}
				{/each}

				{#if canCreate}
					<button type="button" class="create" data-tag-main onclick={create}>
						<Plus class="size-3.5" />
						Create “{search.trim()}”
					</button>
				{:else if visible.length === 0 && !showUntagged}
					<p class="px-3 py-2 text-[12px] text-muted-foreground">No tags yet. Type a name to create one.</p>
				{/if}
			</div>

			{#if manage && tagStore.lastDeleted}
				<div class="undo" role="status">
					<span class="min-w-0 flex-1 truncate">Deleted “{tagStore.lastDeleted.tag.name}”</span>
					<button type="button" class="link strong" onclick={() => tagStore.undoDelete()}>Undo</button>
				</div>
			{/if}

			<div class="foot">
				{#if manage}
					<span class="flex-1">Deleting a tag takes it off every song. The songs stay.</span>
					<button type="button" class="link strong" onclick={() => (manage = false)}>Done</button>
				{:else}
					<span class="flex-1">Click to include · <span class="out">right-click</span> or <kbd>−</kbd> to leave out</span>
					<button
						type="button"
						class="link strong inline-flex items-center gap-1"
						onclick={() => {
							manage = true;
							search = "";
							tick().then(() => field?.focus());
						}}
					>
						<Settings2 class="size-3.5" />
						Manage
					</button>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	/* Height, corners and side padding from the library's toolbar (S33), a 36px pill elsewhere. */
	.pill {
		display: inline-flex;
		height: var(--lib-control, 36px);
		flex-shrink: 0;
		align-items: center;
		gap: 6px;
		border-radius: var(--lib-radius, 999px);
		border: 1px solid var(--lib-border, var(--border));
		background: var(--lib-fill, transparent);
		padding: 0 var(--lib-pad-end, 10px) 0 var(--lib-pad-start, 12px);
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		transition: background-color 120ms var(--ease-standard);
	}

	.pill:hover {
		background: var(--lib-fill-hover, var(--accent));
	}

	.pill:active,
	.pill.open {
		background: var(--lib-fill-open, var(--accent));
	}

	/* Icon only (S34c): a square, wider only by the count badge. */
	.pill.square {
		min-width: var(--lib-control, 36px);
		justify-content: center;
		padding-inline: calc((var(--lib-control, 36px) - 18px) / 2);
	}

	.pill:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.badge {
		display: grid;
		min-width: 18px;
		height: 18px;
		place-items: center;
		border-radius: 999px;
		background: var(--foreground);
		color: var(--background);
		padding: 0 5px;
		font-size: 11px;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}

	.pop {
		animation: rise 140ms var(--ease-standard);
	}

	@keyframes rise {
		from {
			opacity: 0;
			translate: 0 -4px;
		}
	}

	.segmented {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: 2px;
		border-radius: 8px;
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
		padding: 2px;
	}

	.segmented button {
		height: 26px;
		border-radius: 6px;
		font-size: 12px;
		font-weight: 500;
		color: var(--muted-foreground);
		transition:
			background-color 120ms var(--ease-standard),
			color 120ms var(--ease-standard);
	}

	.segmented button:hover:not(:disabled) {
		color: var(--foreground);
	}

	.segmented button.checked {
		background: var(--background);
		color: var(--foreground);
		box-shadow: 0 1px 2px oklch(0 0 0 / 0.25);
	}

	.segmented button:disabled {
		opacity: 0.45;
	}

	.segmented button:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	.field-wrap :global(.field-icon) {
		pointer-events: none;
		position: absolute;
		top: calc(50% + 1px);
		left: 18px;
		translate: 0 -50%;
		color: var(--muted-foreground);
	}

	.search {
		height: 32px;
		width: 100%;
		border-radius: 6px;
		border: 1px solid var(--input);
		background: transparent;
		padding: 0 10px 0 30px;
		font-size: 13px;
		outline: none;
	}

	.search::placeholder {
		color: var(--muted-foreground);
	}

	.search:focus-visible {
		border-color: var(--ring);
		box-shadow: 0 0 0 3px color-mix(in oklch, var(--ring) 50%, transparent);
	}

	.list {
		display: flex;
		max-height: 288px;
		flex-direction: column;
		overflow-y: auto;
		padding: 0 4px 4px;
	}

	.row {
		display: flex;
		min-height: 32px;
		align-items: center;
		gap: 4px;
		border-radius: 6px;
		padding-right: 4px;
		transition: background-color 120ms var(--ease-standard);
	}

	.row:hover,
	.row:focus-within {
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
	}

	.main {
		display: flex;
		min-width: 0;
		flex: 1;
		align-items: center;
		gap: 9px;
		align-self: stretch;
		padding: 0 6px;
		text-align: left;
		font-size: 13px;
		outline: none;
		border-radius: 6px;
	}

	.main:focus-visible {
		box-shadow: inset 0 0 0 2px var(--ring);
	}

	.box {
		display: grid;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 4px;
		border: 1.5px solid color-mix(in oklch, var(--foreground) 35%, transparent);
		transition:
			background-color 120ms var(--ease-standard),
			border-color 120ms var(--ease-standard);
	}

	.box.on {
		border-color: var(--foreground);
		background: var(--foreground);
		color: var(--background);
	}

	/* Leaving out is the one negative here: the app's destructive red. */
	.box.off {
		border-color: var(--destructive);
		background: color-mix(in oklch, var(--destructive) 18%, transparent);
		color: var(--destructive);
	}

	.dot {
		width: 8px;
		height: 8px;
		flex-shrink: 0;
		border-radius: 999px;
		background: oklch(0.7 0.15 var(--tag-h));
	}

	.dot.hollow {
		background: transparent;
		box-shadow: inset 0 0 0 1.5px color-mix(in oklch, var(--foreground) 35%, transparent);
	}

	.name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.excluded .name {
		color: var(--muted-foreground);
		text-decoration: line-through;
	}

	/* One slot, two things, as on a track row: the count at rest, the minus on hover. */
	.slot {
		display: grid;
		width: 40px;
		flex-shrink: 0;
		justify-items: end;
	}

	.slot > * {
		grid-area: 1 / 1;
	}

	.count {
		padding-right: 4px;
		font-size: 11px;
		color: var(--muted-foreground);
		font-variant-numeric: tabular-nums;
		transition: opacity 120ms var(--ease-standard);
	}

	.exclude {
		display: grid;
		width: 24px;
		height: 24px;
		place-items: center;
		border-radius: 6px;
		color: var(--muted-foreground);
		opacity: 0;
		transition:
			opacity 120ms var(--ease-standard),
			color 120ms var(--ease-standard),
			background-color 120ms var(--ease-standard);
	}

	.row:hover .slot .count,
	.row:focus-within .slot .count {
		opacity: 0;
	}

	.row:hover .exclude,
	.row:focus-within .exclude {
		opacity: 1;
	}

	.exclude:hover,
	.exclude.pressed {
		color: var(--destructive);
		background: color-mix(in oklch, var(--destructive) 14%, transparent);
	}

	.manage {
		padding-left: 8px;
		gap: 6px;
	}

	.name-btn {
		padding-left: 2px;
	}

	.swatch-dot {
		width: 14px;
		height: 14px;
		flex-shrink: 0;
		border-radius: 999px;
		background: oklch(0.7 0.15 var(--tag-h));
		box-shadow: 0 0 0 2px transparent;
		transition: box-shadow 120ms var(--ease-standard), scale 120ms var(--ease-standard);
	}

	.swatch-dot:hover,
	.swatch-dot[aria-expanded="true"],
	.swatch-dot:focus-visible {
		outline: none;
		scale: 1.15;
		box-shadow: 0 0 0 2px color-mix(in oklch, var(--foreground) 40%, transparent);
	}

	.rename {
		height: 26px;
		min-width: 0;
		flex: 1;
		border-radius: 5px;
		border: 1px solid var(--ring);
		background: transparent;
		padding: 0 6px;
		font-size: 13px;
		outline: none;
	}

	.rename[aria-invalid="true"] {
		border-color: var(--destructive);
	}

	.icon-btn {
		display: grid;
		width: 26px;
		height: 26px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 6px;
		color: var(--muted-foreground);
		transition:
			opacity 120ms var(--ease-standard),
			color 120ms var(--ease-standard),
			background-color 120ms var(--ease-standard);
	}

	.icon-btn:hover,
	.icon-btn:focus-visible {
		outline: none;
		color: var(--foreground);
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
	}

	.icon-btn.danger:hover,
	.icon-btn.danger:focus-visible {
		color: var(--destructive);
		background: color-mix(in oklch, var(--destructive) 14%, transparent);
	}

	.reveal {
		opacity: 0;
	}

	.row:hover .reveal,
	.row:focus-within .reveal {
		opacity: 1;
	}

	.manage .count {
		padding-right: 2px;
	}

	.swatches {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
		padding: 4px 8px 8px 30px;
	}

	.swatch {
		width: 16px;
		height: 16px;
		border-radius: 999px;
		background: oklch(0.7 0.15 var(--tag-h));
		transition: scale 120ms var(--ease-standard);
	}

	.swatch:hover,
	.swatch:focus-visible {
		outline: none;
		scale: 1.2;
	}

	.swatch.selected {
		box-shadow:
			0 0 0 2px var(--popover),
			0 0 0 3.5px var(--foreground);
	}

	.auto {
		display: inline-flex;
		height: 20px;
		align-items: center;
		gap: 3px;
		border-radius: 999px;
		border: 1px solid var(--border);
		padding: 0 7px;
		font-size: 11px;
		color: var(--muted-foreground);
	}

	.auto.selected {
		border-color: var(--foreground);
		color: var(--foreground);
	}

	.create {
		display: flex;
		height: 32px;
		align-items: center;
		gap: 8px;
		border-radius: 6px;
		padding: 0 8px;
		text-align: left;
		font-size: 13px;
		color: var(--muted-foreground);
		outline: none;
	}

	.create:hover,
	.create:focus-visible {
		color: var(--foreground);
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
	}

	.undo {
		display: flex;
		align-items: center;
		gap: 8px;
		margin: 0 6px 6px;
		border-radius: 6px;
		background: color-mix(in oklch, var(--foreground) 7%, transparent);
		padding: 6px 10px;
		font-size: 12px;
	}

	.foot {
		display: flex;
		align-items: center;
		gap: 10px;
		border-top: 1px solid var(--border);
		padding: 8px 10px;
		font-size: 11px;
		line-height: 1.35;
		color: var(--muted-foreground);
	}

	.out {
		color: var(--destructive);
	}

	kbd {
		font-family: inherit;
		color: var(--foreground);
	}

	.link {
		flex-shrink: 0;
		font-size: 11px;
		color: var(--muted-foreground);
		text-decoration: underline;
		text-underline-offset: 2px;
		transition: color 120ms var(--ease-standard);
	}

	.link.strong {
		font-size: 12px;
		font-weight: 500;
		color: var(--foreground);
		text-decoration: none;
	}

	.link:hover,
	.link:focus-visible {
		outline: none;
		color: var(--foreground);
		text-decoration: underline;
	}

	@media (prefers-reduced-motion: reduce) {
		.pop {
			animation-duration: 1ms;
		}
	}
</style>
