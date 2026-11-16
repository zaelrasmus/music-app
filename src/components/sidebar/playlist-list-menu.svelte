<script lang="ts">
    import { sidebar, type PlaylistOrder, type PlaylistShow } from "$lib/sidebar.svelte";
    import { playlistStore } from "$lib/playlists.svelte";
    import CheckIcon from "@lucide/svelte/icons/check";
    import { tick } from "svelte";

    /**
     * The expanded sidebar's list menu, under its section heading: what to
     * show (pinned or all playlists), how to sort it (the core's playlist
     * orders, plus pin order for the pinned list) and, for all playlists,
     * whether to group them by kind. The same settings as Settings →
     * Appearance → Sidebar. One level, no submenus.
     *
     * Ported from the design lab (`design/src/screens/desktop/sidebar/PlaylistListMenu.svelte`).
     * With nothing pinned the list shows all, so Pinned is checked only once
     * there is a pin, and until then it says why it does nothing.
     *
     * A menu of radio and checkbox items: arrows move, Home and End jump,
     * Enter or Space choose and leave it open so the list can be watched
     * changing behind it; Escape closes and returns focus to the heading, Tab
     * or a click outside close it. Always mounted, so it can fade out.
     */
    let {
        open,
        anchor,
        reduced,
        trigger,
        onclose,
    }: {
        open: boolean;
        /** Top-left, relative to the sidebar: under the heading. */
        anchor: { left: number; top: number };
        reduced: boolean;
        trigger: HTMLElement | null;
        /** `true` when focus should go back to the heading. */
        onclose: (returnFocus: boolean) => void;
    } = $props();

    const shows: { value: PlaylistShow; label: string }[] = [
        { value: "pinned", label: "Pinned" },
        { value: "all", label: "All playlists" },
    ];

    const hasPins = $derived(playlistStore.playlists.some((playlist) => playlist.pinned));
    const show = $derived(sidebar.effectiveShow(hasPins));

    /** The core's `PlaylistSort`, in its order; pin order only while showing pins. */
    const orders = $derived<{ value: PlaylistOrder; label: string }[]>([
        ...(show === "pinned" ? [{ value: "pins" as const, label: "Pin order" }] : []),
        { value: "recent", label: "Recently played" },
        { value: "plays", label: "Most played" },
        { value: "name", label: "Name" },
        { value: "created", label: "Date created" },
    ]);

    let menu = $state<HTMLElement | null>(null);

    function items(): HTMLElement[] {
        return menu ? [...menu.querySelectorAll<HTMLElement>("[data-menu-item]")] : [];
    }

    /** For the sidebar: focus the checked "Show" item (opened by click or key). */
    export async function focusFirst() {
        await tick();
        (menu?.querySelector<HTMLElement>("[data-menu-item][aria-checked=true]") ?? items()[0])?.focus();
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
            onclose(true);
            return;
        } else if (event.key === "Tab") {
            onclose(false);
            return;
        } else return;
        event.preventDefault();
        next?.focus();
    }

    function onpointerdown(event: PointerEvent) {
        if (!open) return;
        const target = event.target as Node | null;
        if (menu?.contains(target) || trigger?.contains(target)) return;
        onclose(false);
    }

    const dur = $derived(reduced ? 100 : 140);
    const itemClass =
        "flex h-7 w-full items-center gap-2 rounded-md pr-2 pl-1.5 text-left text-[12px] text-popover-foreground outline-none transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.08]";
</script>

<svelte:window {onpointerdown} />

{#snippet label(text: string)}
    <span
        class="text-muted-foreground block px-2 pt-1.5 pb-1 text-[10px] font-semibold tracking-[0.08em] uppercase"
        aria-hidden="true"
    >
        {text}
    </span>
{/snippet}

{#snippet mark(checked: boolean)}
    <span class="grid size-4 shrink-0 place-items-center">
        {#if checked}<CheckIcon class="size-3.5" stroke-width={2.2} />{/if}
    </span>
{/snippet}

<div
    bind:this={menu}
    class="bg-popover absolute z-50 flex w-48 flex-col rounded-lg border p-1 shadow-lg"
    style:left="{anchor.left}px"
    style:top="{anchor.top}px"
    style:opacity={open ? 1 : 0}
    style:translate={open || reduced ? "0 0" : "0 -4px"}
    style:visibility={open ? "visible" : "hidden"}
    style:pointer-events={open ? "auto" : "none"}
    style:transition="opacity {dur}ms var(--ease-standard), translate {dur}ms var(--ease-standard), visibility 0s linear {open
        ? 0
        : dur}ms"
    role="menu"
    aria-label="Sidebar playlists"
    tabindex="-1"
    inert={!open}
    {onkeydown}
>
    <div role="group" aria-label="Show">
        {@render label("Show")}
        {#each shows as option (option.value)}
            {@const checked = show === option.value}
            {@const unavailable = option.value === "pinned" && !hasPins}
            <button
                type="button"
                data-menu-item
                role="menuitemradio"
                aria-checked={checked}
                aria-disabled={unavailable}
                title={unavailable ? "Pin a playlist to keep it here" : undefined}
                tabindex="-1"
                class="{itemClass} {unavailable ? 'text-muted-foreground' : ''}"
                onclick={() => !unavailable && sidebar.setPlaylistShow(option.value)}
            >
                {@render mark(checked)}
                {option.label}
            </button>
        {/each}
    </div>

    <div class="bg-border mx-1 my-1 h-px" role="separator"></div>

    <div role="group" aria-label="Sort by">
        {@render label("Sort by")}
        {#each orders as option (option.value)}
            {@const checked = sidebar.effectiveOrder(hasPins) === option.value}
            <button
                type="button"
                data-menu-item
                role="menuitemradio"
                aria-checked={checked}
                tabindex="-1"
                class={itemClass}
                onclick={() => sidebar.setPlaylistOrder(option.value)}
            >
                {@render mark(checked)}
                {option.label}
            </button>
        {/each}
    </div>

    {#if show === "all"}
        <div class="bg-border mx-1 my-1 h-px" role="separator"></div>

        <div role="group" aria-label="Group">
            {@render label("Group")}
            <button
                type="button"
                data-menu-item
                role="menuitemcheckbox"
                aria-checked={sidebar.grouped}
                tabindex="-1"
                class={itemClass}
                onclick={() => sidebar.setGrouped(!sidebar.grouped)}
            >
                {@render mark(sidebar.grouped)}
                Group by type
            </button>
        </div>
    {/if}
</div>
