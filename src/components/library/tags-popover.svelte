<script lang="ts" module>
    /**
     * Whose tag filter the popover and the active filters strip drive: the
     * library's (`libraryView`, the default) or the open playlist's
     * (`playlistStore`), so a playlist's tags never narrow the library.
     *
     * Leaving tags out, Untagged and Exact are the library query's only
     * (P10): a source without `toggleExclude` and `toggleUntagged` gets
     * include rows and Any / All, as before.
     */
    export type TagFilterSource = {
        readonly selectedTagIds: number[];
        readonly excludedTagIds?: number[];
        readonly untagged?: boolean;
        readonly mode: TagMode;
        toggleTag(tagId: number): void;
        toggleExclude?(tagId: number): void;
        toggleUntagged?(): void;
        setMode(mode: TagMode): void;
        clearTags(): void;
        dropTag(tagId: number): void;
    };
</script>

<script lang="ts">
    import { tick } from "svelte";
    import type { TagMode } from "$lib/bindings/TagMode";
    import { libraryView } from "$lib/library-view.svelte";
    import { tagStore, type Tag } from "$lib/tags.svelte";
    import { trackStore } from "$lib/tracks.svelte";
    import { tagHue } from "$lib/tag-colors";
    import ArrowLeftIcon from "@lucide/svelte/icons/arrow-left";
    import CheckIcon from "@lucide/svelte/icons/check";
    import MinusIcon from "@lucide/svelte/icons/minus";
    import PencilIcon from "@lucide/svelte/icons/pencil";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import SearchIcon from "@lucide/svelte/icons/search";
    import Settings2Icon from "@lucide/svelte/icons/settings-2";
    import SparklesIcon from "@lucide/svelte/icons/sparkles";
    import TagIcon from "@lucide/svelte/icons/tag";
    import Trash2Icon from "@lucide/svelte/icons/trash-2";

    /**
     * The library's Tags pill and popover (refresh S29d), ported from the
     * lab's `TagsPopover`: Any / All / Exact with a line saying what it
     * means, a tag search, Untagged, then one row per tag with a box, its
     * colour dot, its name and its song count. A click includes a tag or
     * takes it back out; Enter in the search includes the tag it names, or
     * the one tag left, or creates the tag when nothing is named so (as the
     * lab, it is created, not included).
     *
     * Leaving a tag out is visible, not only on right-click: the count's slot
     * shows a minus button while the row is hovered or focused; right-click
     * and the `-` key do the same. A left-out tag's box shows a minus and its
     * name is struck. Untagged is exclusive with included tags. A playlist's
     * filter has none of these (see `TagFilterSource`).
     *
     * Manage ("Manage" in the footer) turns the same popover into the tag
     * manager, so tags no longer live only in Settings: rename inline (click
     * the name or the pencil; Enter keeps, Escape or an invalid name puts
     * the old one back), colour swatches with Automatic, and delete with
     * Undo (`tagStore.deleteLater`: the tag goes at once, the delete runs
     * when the undo notice closes), and a new tag from the search field
     * (Enter or "Create"). Escape leaves a rename first, then closes.
     *
     * Compact (refresh S34c, a constant): the pill is the tag icon alone, a
     * count badge on its corner while tags filter (laid over the pill, so the
     * toolbar never changes width while filtering, S30a); its tooltip and
     * accessible name say how many tags filter. Escape closes and puts focus
     * back on the pill.
     */

    interface Props {
        /** Whose filter this is (default: the library's). */
        filter?: TagFilterSource;
    }

    let { filter = libraryView }: Props = $props();

    let open = $state(false);
    let manage = $state(false);
    let search = $state("");
    let renaming = $state<number | null>(null);
    let draft = $state("");
    let renameError = $state<string | null>(null);
    let colouring = $state<number | null>(null);

    let pill = $state<HTMLButtonElement | null>(null);
    let pop = $state<HTMLElement | null>(null);
    let field = $state<HTMLInputElement | null>(null);

    /** Whether this filter can leave tags out, pick Untagged and match Exact. */
    const full = $derived(filter.toggleExclude !== undefined && filter.toggleUntagged !== undefined);

    /** Ids that still name a shown tag (a deleted one drops out). */
    const shownIds = $derived(new Set(tagStore.shown.map((t) => t.id)));
    const active = $derived(filter.selectedTagIds.filter((id) => shownIds.has(id)));
    const left = $derived((filter.excludedTagIds ?? []).filter((id) => shownIds.has(id)));
    const untagged = $derived(filter.untagged ?? false);
    const activeCount = $derived(active.length + left.length + (untagged ? 1 : 0));
    const name = $derived(activeCount > 0 ? `Tags, ${activeCount} filtering` : "Tags");

    /** Library songs with no tag at all, as the query counts them. */
    const untaggedCount = $derived(
        trackStore.tracks.reduce((n, t) => n + (tagStore.byTrack.has(t.id) ? 0 : 1), 0),
    );

    const needle = $derived(search.trim().toLowerCase());
    const visible = $derived(
        tagStore.shown.filter((t) => needle === "" || t.name.toLowerCase().includes(needle)),
    );
    /** The tag the search names exactly, case and surrounding space aside. */
    const named = $derived(tagStore.shown.find((t) => t.name.toLowerCase() === needle));
    const canCreate = $derived(needle !== "" && !named);
    let creating = $state(false);
    const showUntagged = $derived(full && !manage && (needle === "" || "untagged".includes(needle)));

    const matches = $derived<{ value: TagMode; label: string }[]>([
        { value: "any", label: "Any" },
        { value: "all", label: "All" },
        ...(full ? [{ value: "exact" as const, label: "Exact" }] : []),
    ]);

    const meaning = $derived.by(() => {
        if (untagged) return "Songs with no tags at all.";
        const base =
            filter.mode === "any"
                ? "Songs with at least one checked tag"
                : filter.mode === "all"
                  ? "Songs with every checked tag"
                  : "Songs with exactly the checked tags, no others";
        return left.length > 0 ? `${base}, minus the struck ones.` : `${base}.`;
    });

    async function show() {
        open = true;
        await tick();
        field?.focus({ preventScroll: true });
    }

    function close(returnFocus: boolean) {
        open = false;
        manage = false;
        renaming = null;
        colouring = null;
        renameError = null;
        search = "";
        if (returnFocus) pill?.focus({ preventScroll: true });
    }

    async function setManage(on: boolean) {
        manage = on;
        renaming = null;
        colouring = null;
        renameError = null;
        search = "";
        if (on) void tagStore.loadPalette();
        await tick();
        field?.focus({ preventScroll: true });
    }

    function rows(): HTMLElement[] {
        return pop ? [...pop.querySelectorAll<HTMLElement>("[data-tag-main]")] : [];
    }

    function onpointerdown(event: PointerEvent) {
        if (!open) return;
        const target = event.target as Node | null;
        if (pop?.contains(target) || pill?.contains(target)) return;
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
        if (manage) {
            if (canCreate) void create();
            return;
        }
        const target = named ?? (visible.length === 1 ? visible[0] : null);
        if (target) {
            filter.toggleTag(target.id);
            search = "";
        } else if (canCreate) void create();
    }

    /** The search's name as a new tag; the field empties once the core has it. */
    async function create() {
        if (creating) return;
        creating = true;
        const tag = await tagStore.create(search);
        creating = false;
        if (tag) search = "";
        field?.focus({ preventScroll: true });
    }

    function focusName(id: number | null) {
        void tick().then(() =>
            pop?.querySelector<HTMLElement>(`[data-name-of="${id}"]`)?.focus(),
        );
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

    /** Why a name cannot be kept, or null: empty, or another tag's. The core has the last word. */
    function problem(tag: Tag, name: string): string | null {
        if (name === "") return "A tag needs a name.";
        const clash = tagStore.tags.some(
            (t) => t.id !== tag.id && t.name.toLowerCase() === name.toLowerCase(),
        );
        return clash ? `Another tag is called “${name}”.` : null;
    }

    async function commitRename(tag: Tag) {
        const trimmed = draft.trim();
        renameError = problem(tag, trimmed);
        if (renameError !== null) return;
        renaming = null;
        if (trimmed !== tag.name) await tagStore.rename(tag.id, trimmed);
        focusName(tag.id);
    }

    function cancelRename() {
        const id = renaming;
        renaming = null;
        renameError = null;
        focusName(id);
    }

    /** Gone from the list, the rows and the filter at once; deleted for good once its undo notice closes. */
    function remove(tag: Tag) {
        if (colouring === tag.id) colouring = null;
        libraryView.dropTag(tag.id);
        if (filter !== libraryView) filter.dropTag(tag.id);
        tagStore.deleteLater(tag);
    }

    /** `-` (as the lab, also `x` and Delete) leaves the focused tag out, or takes it back. */
    function onRowKeydown(event: KeyboardEvent, tag: Tag) {
        if (!filter.toggleExclude) return;
        if (event.key === "-" || event.key === "x" || event.key === "Delete") {
            event.preventDefault();
            filter.toggleExclude(tag.id);
        }
    }

    function count(n: number) {
        return n.toLocaleString("en-US");
    }
</script>

<svelte:window {onpointerdown} />

{#snippet filterRow(tag: Tag)}
    {@const checked = filter.selectedTagIds.includes(tag.id)}
    {@const out = left.includes(tag.id)}
    <div class="row" class:excluded={out}>
        <button
            type="button"
            class="main"
            data-tag-main
            aria-pressed={checked}
            aria-label="{tag.name}, {count(tag.trackCount)} songs{out ? ', left out' : ''}"
            onclick={() => filter.toggleTag(tag.id)}
            oncontextmenu={(e) => {
                if (!filter.toggleExclude) return;
                e.preventDefault();
                filter.toggleExclude(tag.id);
            }}
            onkeydown={(e) => onRowKeydown(e, tag)}
        >
            <span class="box" class:on={checked} class:off={out}>
                {#if checked}
                    <CheckIcon class="size-3" stroke-width={3} />
                {:else if out}
                    <MinusIcon class="size-3" stroke-width={3} />
                {/if}
            </span>
            <span class="dot" style:--tag-h={tagHue(tag.id, tag.color)} aria-hidden="true"></span>
            <span class="name">{tag.name}</span>
        </button>
        {#if full}
            <!-- One slot, two things, as on a track row: the count at rest, the minus on hover. -->
            <span class="slot">
                <span class="count">{count(tag.trackCount)}</span>
                <button
                    type="button"
                    class="exclude"
                    class:pressed={out}
                    tabindex="-1"
                    aria-label={out ? `Stop leaving out ${tag.name}` : `Leave out ${tag.name}`}
                    title={out ? "Stop leaving out" : "Leave out songs with this tag"}
                    onclick={() => filter.toggleExclude?.(tag.id)}
                >
                    <MinusIcon class="size-3.5" stroke-width={2.4} />
                </button>
            </span>
        {:else}
            <span class="count">{count(tag.trackCount)}</span>
        {/if}
    </div>
{/snippet}

{#snippet untaggedRow()}
    <div class="row">
        <button
            type="button"
            class="main"
            data-tag-main
            aria-pressed={untagged}
            aria-label="Untagged, {count(untaggedCount)} songs"
            onclick={() => filter.toggleUntagged?.()}
        >
            <span class="box" class:on={untagged}>
                {#if untagged}<CheckIcon class="size-3" stroke-width={3} />{/if}
            </span>
            <span class="dot hollow" aria-hidden="true"></span>
            <span class="name italic">Untagged</span>
        </button>
        <span class="slot"><span class="count">{count(untaggedCount)}</span></span>
    </div>
    {#if visible.length > 0}
        <div class="bg-border mx-2 my-1 h-px" role="separator"></div>
    {/if}
{/snippet}

{#snippet manageRow(tag: Tag)}
    {@const editing = renaming === tag.id}
    <div class="row manage">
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
                        void commitRename(tag);
                    } else if (e.key === "Escape") {
                        e.preventDefault();
                        e.stopPropagation();
                        cancelRename();
                    }
                }}
                onblur={() => {
                    // Leaving a name that can be kept keeps it; anything else puts the old one back.
                    if (renaming !== tag.id) return;
                    if (problem(tag, draft.trim()) === null) void commitRename(tag);
                    else {
                        renaming = null;
                        renameError = null;
                    }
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
            <span class="count">{count(tag.trackCount)}</span>
            <button
                type="button"
                class="icon-btn reveal"
                aria-label="Rename {tag.name}"
                onclick={() => startRename(tag)}
            >
                <PencilIcon class="size-3.5" />
            </button>
            <button
                type="button"
                class="icon-btn reveal danger"
                aria-label="Delete {tag.name}"
                onclick={() => remove(tag)}
            >
                <Trash2Icon class="size-3.5" />
            </button>
        {/if}
    </div>
    {#if editing && renameError}
        <p class="text-destructive px-9 pb-1 text-[11px]" role="alert">{renameError}</p>
    {/if}
    {#if colouring === tag.id}
        <!-- Swatches, not colour names: nobody knows what "fuchsia" looks like in this palette until they see it. -->
        <div class="swatches" role="group" aria-label="Colour of {tag.name}">
            <button
                type="button"
                class="auto"
                class:selected={tag.color === null}
                aria-pressed={tag.color === null}
                title="Automatic: a colour from the palette, kept when renamed"
                onclick={() => tagStore.setColor(tag.id, null)}
            >
                <SparklesIcon class="size-3" />
                Auto
            </button>
            {#each tagStore.palette as color (color)}
                {@const selected = tag.color === color}
                <button
                    type="button"
                    class="swatch"
                    class:selected
                    style:--tag-h={tagHue(tag.id, color)}
                    aria-label={color}
                    aria-pressed={selected}
                    title={color}
                    onclick={() => tagStore.setColor(tag.id, color)}
                ></button>
            {/each}
        </div>
    {/if}
{/snippet}

<div class="relative">
    <button
        bind:this={pill}
        type="button"
        class="page-button square relative"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={name}
        title={name}
        onclick={() => (open ? close(false) : show())}
    >
        <TagIcon class="size-4" />
        {#if activeCount > 0}
            <span class="badge" aria-hidden="true">{activeCount}</span>
        {/if}
    </button>

    {#if open}
        <div
            bind:this={pop}
            class="pop bg-popover text-popover-foreground absolute top-full right-0 z-50 mt-1.5 flex w-[296px] flex-col rounded-lg border shadow-lg"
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
                        onclick={() => setManage(false)}
                    >
                        <ArrowLeftIcon class="size-4" />
                    </button>
                    <span class="text-[13px] font-semibold">Manage tags</span>
                    <span class="text-muted-foreground ml-auto pr-1 text-[11px] tabular-nums">
                        {tagStore.shown.length}
                    </span>
                </div>
            {:else}
                <div class="px-2 pt-2">
                    <div
                        class="segmented"
                        style:--choices={matches.length}
                        role="radiogroup"
                        aria-label="Songs must match"
                    >
                        {#each matches as option (option.value)}
                            {@const checked = filter.mode === option.value}
                            <button
                                type="button"
                                role="radio"
                                aria-checked={checked}
                                class:checked
                                disabled={untagged}
                                onclick={() => filter.setMode(option.value)}
                            >
                                {option.label}
                            </button>
                        {/each}
                    </div>
                    <p class="text-muted-foreground mt-1.5 flex items-baseline gap-2 px-1 text-[11px] leading-snug">
                        <span class="flex-1">{meaning}</span>
                        {#if activeCount > 0}
                            <button type="button" class="link" onclick={() => filter.clearTags()}>Clear</button>
                        {/if}
                    </p>
                </div>
            {/if}

            <div class="field-wrap relative px-2 pt-2 pb-1.5">
                {#if manage}
                    <PlusIcon class="field-icon size-3.5" />
                {:else}
                    <SearchIcon class="field-icon size-3.5" />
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
                    {@render untaggedRow()}
                {/if}
                {#each visible as tag (tag.id)}
                    {#if manage}
                        {@render manageRow(tag)}
                    {:else}
                        {@render filterRow(tag)}
                    {/if}
                {/each}

                {#if canCreate}
                    <button
                        type="button"
                        class="create"
                        data-tag-main
                        disabled={creating}
                        onclick={() => void create()}
                    >
                        <PlusIcon class="size-3.5" />
                        Create “{search.trim()}”
                    </button>
                {:else if visible.length === 0 && !showUntagged}
                    <p class="text-muted-foreground px-3 py-2 text-[12px]">
                        No tags yet. Type a name to create one.
                    </p>
                {/if}
            </div>

            <div class="foot">
                {#if manage}
                    <span class="flex-1">Deleting a tag takes it off every song. The songs stay.</span>
                    <button type="button" class="link strong" onclick={() => setManage(false)}>Done</button>
                {:else}
                    {#if full}
                        <span class="flex-1">
                            Click to include · <span class="out">right-click</span> or <kbd>−</kbd> to leave out
                        </span>
                    {:else}
                        <span class="flex-1">Click a tag to include it.</span>
                    {/if}
                    <button
                        type="button"
                        class="link strong inline-flex items-center gap-1"
                        onclick={() => setManage(true)}
                    >
                        <Settings2Icon class="size-3.5" />
                        Manage
                    </button>
                {/if}
            </div>
        </div>
    {/if}
</div>

<style>
    /* The count on the pill's corner, over it: the pill keeps its square while tags filter. */
    .badge {
        position: absolute;
        top: -5px;
        right: -5px;
        display: grid;
        min-width: 16px;
        height: 16px;
        place-items: center;
        border-radius: 999px;
        background: var(--foreground);
        color: var(--background);
        box-shadow: 0 0 0 2px var(--background);
        padding: 0 4px;
        font-size: 10px;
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
        grid-template-columns: repeat(var(--choices, 2), 1fr);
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

    /* Untagged: no tag to match, so the match has nothing to say. */
    .segmented button:disabled {
        opacity: 0.45;
    }

    .segmented button.checked {
        background: var(--background);
        color: var(--foreground);
        box-shadow: 0 1px 2px oklch(0 0 0 / 0.25);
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

    .count {
        flex-shrink: 0;
        padding-right: 4px;
        font-size: 11px;
        color: var(--muted-foreground);
        font-variant-numeric: tabular-nums;
        transition: opacity 120ms var(--ease-standard);
    }

    .slot {
        display: grid;
        width: 40px;
        flex-shrink: 0;
        justify-items: end;
    }

    .slot > * {
        grid-area: 1 / 1;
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

    .row:hover .slot .count:has(+ .exclude),
    .row:focus-within .slot .count:has(+ .exclude) {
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
        transition:
            box-shadow 120ms var(--ease-standard),
            scale 120ms var(--ease-standard);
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
