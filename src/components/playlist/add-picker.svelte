<script lang="ts" generics="K extends string | number">
    import CoverArt from "$components/cover-art.svelte";
    import CheckIcon from "@lucide/svelte/icons/check";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import SearchIcon from "@lucide/svelte/icons/search";
    import { tick } from "svelte";

    /**
     * A button that opens a picker to add things to the playlist (refresh
     * S35d), ported from the lab's `AddPicker`: "Add songs" (the library,
     * searched by title or artist) and an automatic playlist's "+ Add
     * artist". The popover holds a search field (focused on open), the
     * matches and, per match, Add; what is already in turns to "Added" in
     * place, so several can be added in one opening and the list never
     * jumps. Done, Escape or a click outside close it; Escape returns focus
     * to the button. The page's list behind it updates as songs land.
     *
     * The button is the page's own button in the toolbar's look
     * (`.page-button`, from the page frame), or a quieter text link
     * (`quiet`: "+ Add artist" after the chips).
     */
    type Item = {
        id: K;
        title: string;
        subtitle?: string;
        /** Artwork: generated from `seed`, or the stored or remote picture. */
        cover?: { seed: string; coverKey?: string | null; src?: string | null; round?: boolean };
    };

    interface Props {
        /** The button's words ("Add songs"). */
        label: string;
        /** The search field's placeholder. */
        placeholder: string;
        /** The matches for a search, lowercased, in order (the picker shows the first 50). */
        search: (query: string) => Item[];
        added: (id: K) => boolean;
        onadd: (id: K) => void;
        /** Said when the search finds nothing. */
        empty?: string;
        /** The footer's line, what adding does. */
        note?: string;
        /** A text link instead of the page's button. */
        quiet?: boolean;
    }

    let {
        label,
        placeholder,
        search,
        added,
        onadd,
        empty = "Nothing matches.",
        note = "Added songs go to the end.",
        quiet = false,
    }: Props = $props();

    let open = $state(false);
    let query = $state("");
    let button = $state<HTMLButtonElement | null>(null);
    let pop = $state<HTMLElement | null>(null);
    let field = $state<HTMLInputElement | null>(null);

    const matches = $derived(open ? search(query.trim().toLowerCase()).slice(0, 50) : []);

    async function show() {
        open = true;
        query = "";
        await tick();
        field?.focus({ preventScroll: true });
    }

    function close(returnFocus: boolean) {
        open = false;
        if (returnFocus) button?.focus({ preventScroll: true });
    }

    function onpointerdown(event: PointerEvent) {
        if (!open) return;
        const target = event.target as Node | null;
        if (pop?.contains(target) || button?.contains(target)) return;
        close(false);
    }
</script>

<svelte:window {onpointerdown} />

<div class="relative">
    <button
        bind:this={button}
        type="button"
        class={quiet
            ? "quiet-link text-muted-foreground focus-visible:ring-ring inline-flex items-center gap-1 text-[12px] font-medium focus-visible:ring-2 focus-visible:outline-none"
            : "page-button focus-visible:ring-ring focus-visible:ring-2 focus-visible:outline-none"}
        aria-haspopup="dialog"
        aria-expanded={open}
        onclick={() => (open ? close(false) : show())}
    >
        <PlusIcon class={quiet ? "size-3.5" : "size-4"} />
        {label}
    </button>

    {#if open}
        <div
            bind:this={pop}
            class="pop bg-popover text-popover-foreground absolute top-full left-0 z-50 mt-1.5 flex flex-col rounded-lg border shadow-lg"
            role="dialog"
            aria-label={label}
            tabindex="-1"
            onkeydown={(e) => {
                if (e.key !== "Escape") return;
                e.preventDefault();
                e.stopPropagation();
                close(true);
            }}
        >
            <div class="search-row relative p-2 pb-1">
                <SearchIcon class="search-icon text-muted-foreground pointer-events-none absolute size-4" />
                <input
                    bind:this={field}
                    bind:value={query}
                    {placeholder}
                    aria-label={placeholder}
                    class="search placeholder:text-muted-foreground h-8 w-full rounded-md bg-foreground/[0.06] pr-2 pl-8 text-[13px] outline-none"
                />
            </div>

            <ul class="list flex flex-col p-1">
                {#each matches as item (item.id)}
                    {@const isIn = added(item.id)}
                    <li class="flex items-center gap-3 rounded-md px-2 py-1.5 hover:bg-foreground/[0.04]">
                        {#if item.cover}
                            <CoverArt
                                seed={item.cover.seed}
                                coverKey={item.cover.coverKey ?? null}
                                src={item.cover.src ?? null}
                                class="size-8 {item.cover.round ? 'rounded-full' : 'rounded-[5px]'}"
                                glyph={false}
                            />
                        {/if}
                        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <span class="truncate text-[13px] leading-tight">{item.title}</span>
                            {#if item.subtitle}
                                <span class="text-muted-foreground truncate text-[11px] leading-tight">{item.subtitle}</span>
                            {/if}
                        </span>
                        {#if isIn}
                            <span class="added text-muted-foreground inline-flex shrink-0 items-center gap-1 text-[12px]">
                                <CheckIcon class="size-3.5" />
                                Added
                            </span>
                        {:else}
                            <button
                                type="button"
                                class="add focus-visible:ring-ring shrink-0 text-[12px] font-medium focus-visible:ring-2 focus-visible:outline-none"
                                aria-label="Add {item.title}"
                                onclick={() => onadd(item.id)}
                            >
                                Add
                            </button>
                        {/if}
                    </li>
                {:else}
                    <li class="text-muted-foreground px-2 py-3 text-[12px]">{empty}</li>
                {/each}
            </ul>

            <div class="text-muted-foreground flex items-center gap-2 border-t px-3 py-2 text-[11px]">
                <span class="flex-1">{note}</span>
                <button type="button" class="done text-foreground text-[12px] font-semibold" onclick={() => close(true)}>Done</button>
            </div>
        </div>
    {/if}
</div>

<style>
    .pop {
        width: 360px;
        animation: rise 140ms var(--ease-standard);
    }

    .list {
        max-height: 320px;
        overflow-y: auto;
    }

    .add {
        height: 26px;
        border-radius: 6px;
        padding-inline: 10px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        transition: background-color 120ms var(--ease-standard);
    }

    .add:hover {
        background: color-mix(in oklch, var(--foreground) 14%, transparent);
    }

    .added {
        height: 26px;
        padding-inline: 4px;
    }

    /* In the field's 32px, 10px from its start. */
    .search-row :global(.search-icon) {
        top: 16px;
        left: 18px;
    }

    .search:focus-visible {
        box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
    }

    .quiet-link {
        height: 26px;
        border-radius: 999px;
        padding-inline: 8px;
        transition:
            color 120ms var(--ease-standard),
            background-color 120ms var(--ease-standard);
    }

    .quiet-link:hover {
        background: color-mix(in oklch, var(--foreground) 6%, transparent);
        color: var(--foreground);
    }

    .done:hover {
        text-decoration: underline;
    }

    @keyframes rise {
        from {
            opacity: 0;
            translate: 0 -4px;
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .pop {
            animation-duration: 1ms;
        }
    }
</style>
