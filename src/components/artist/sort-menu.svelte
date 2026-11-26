<script lang="ts">
    import { tick } from "svelte";
    import { basisLabel, sortLabel, SORT_ORDER, type ArtistSource, type SongSort, type SortOption } from "$lib/artist-page.svelte";
    import CheckIcon from "@lucide/svelte/icons/check";
    import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";

    /**
     * The Songs tab's sort (odd/tasks/artist-page.md S5; the artboard's
     * `.menu`): the five sorts, each saying what it orders by, and a sort
     * this provider cannot give kept in its place, disabled, its reason
     * where the description would be (as `settings-choice.svelte` keeps a
     * disabled choice and says why).
     *
     * The keys and the closing are `library/choice-menu.svelte`'s: arrows
     * move, Home and End jump, Enter or Space choose, Escape closes back to
     * the button, Tab or a click outside close it. A disabled sort can be
     * reached and read, not chosen.
     */
    interface Props {
        source: ArtistSource | null;
        sorts: SortOption[];
        value: SongSort;
        disabled?: boolean;
        onselect: (sort: SongSort) => void;
    }

    let { source, sorts, value, disabled = false, onselect }: Props = $props();

    let open = $state(false);
    let button = $state<HTMLButtonElement | null>(null);
    let menu = $state<HTMLElement | null>(null);

    const options = $derived(
        SORT_ORDER.flatMap((sort) => sorts.find((o) => o.sort === sort) ?? []),
    );
    const label = $derived(sortLabel(source, value));

    function items(): HTMLElement[] {
        return menu ? [...menu.querySelectorAll<HTMLElement>("[role=menuitemradio]")] : [];
    }

    async function show() {
        open = true;
        await tick();
        (menu?.querySelector<HTMLElement>("[aria-checked=true]") ?? items()[0])?.focus();
    }

    function close(returnFocus: boolean) {
        open = false;
        if (returnFocus) button?.focus({ preventScroll: true });
    }

    function choose(option: SortOption) {
        if (!option.available) return;
        onselect(option.sort);
        close(true);
    }

    function onkeydown(event: KeyboardEvent) {
        const all = items();
        const at = all.indexOf(document.activeElement as HTMLElement);
        let next: HTMLElement | undefined;
        if (event.key === "ArrowDown") next = all[(at + 1) % all.length];
        else if (event.key === "ArrowUp") next = all[(at - 1 + all.length) % all.length];
        else if (event.key === "Home") next = all[0];
        else if (event.key === "End") next = all[all.length - 1];
        else if (event.key === "Escape") {
            event.preventDefault();
            event.stopPropagation();
            close(true);
            return;
        } else if (event.key === "Tab") {
            close(false);
            return;
        } else return;
        event.preventDefault();
        next?.focus();
    }

    function onpointerdown(event: PointerEvent) {
        if (!open) return;
        const target = event.target as Node | null;
        if (menu?.contains(target) || button?.contains(target)) return;
        close(false);
    }
</script>

<svelte:window {onpointerdown} />

<div class="relative">
    <button
        bind:this={button}
        type="button"
        class="page-button sort disabled:opacity-40"
        aria-label="Sort: {label}"
        aria-haspopup="menu"
        aria-expanded={open}
        {disabled}
        onclick={() => (open ? close(false) : show())}
        onkeydown={(e) => {
            if (e.key === "ArrowDown" && !open) {
                e.preventDefault();
                show();
            }
        }}
    >
        {label}
        <ChevronDownIcon class="text-muted-foreground size-3.5" />
    </button>

    {#if open}
        <div
            bind:this={menu}
            class="menu bg-popover absolute top-full left-0 z-50 mt-1.5 flex w-66 flex-col rounded-lg border p-1 shadow-lg"
            role="menu"
            aria-label="Sort"
            tabindex="-1"
            {onkeydown}
        >
            {#each options as option (option.sort)}
                {@const why = option.available ? basisLabel(option.basis) : (option.reason ?? "Not offered here")}
                <button
                    type="button"
                    role="menuitemradio"
                    aria-checked={option.sort === value}
                    aria-disabled={!option.available}
                    tabindex="-1"
                    class="item text-popover-foreground"
                    title={option.available ? undefined : why}
                    onclick={() => choose(option)}
                >
                    <span class="grid size-4 shrink-0 place-items-center pt-0.5">
                        {#if option.sort === value}<CheckIcon class="size-3.5" stroke-width={2.2} />{/if}
                    </span>
                    <span class="flex min-w-0 flex-col">
                        <span>{sortLabel(source, option.sort)}</span>
                        <small class="text-muted-foreground text-[11px]">{why}</small>
                    </span>
                </button>
            {/each}
        </div>
    {/if}
</div>

<style>
    .sort {
        gap: 6px;
    }

    .item {
        display: flex;
        width: 100%;
        align-items: flex-start;
        gap: 8px;
        border-radius: 6px;
        padding: 6px 8px 6px 6px;
        font-size: 13px;
        text-align: left;
        outline: none;
        transition: background-color 120ms var(--ease-standard);
    }

    .item:hover,
    .item:focus-visible {
        background: color-mix(in oklch, var(--fill-ink) calc(6% * var(--fill-boost)), transparent);
    }

    .item:focus-visible {
        box-shadow: inset 0 0 0 2px var(--ring);
    }

    .item[aria-disabled="true"] {
        cursor: default;
        color: var(--muted-foreground);
    }

    .menu {
        animation: rise 140ms var(--ease-standard);
    }

    @keyframes rise {
        from {
            opacity: 0;
            translate: 0 -4px;
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .menu {
            animation-duration: 1ms;
        }
    }
</style>
