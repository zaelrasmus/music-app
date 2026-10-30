<script lang="ts">
    import type { Component } from "svelte";
    import Disc3Icon from "@lucide/svelte/icons/disc-3";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import MicVocalIcon from "@lucide/svelte/icons/mic-vocal";
    import { fullscreen, MODE_LABELS, MODES, type FullscreenMode } from "$lib/fullscreen/fullscreen.svelte";

    /**
     * The mode switch: a frosted pill of three icons in the shell's 1 / 2 / 3
     * order, the active one under a sliding white indicator. A tablist: Left /
     * Right / Home / End move between the tabs, the label and the shortcut
     * show in a tooltip.
     */
    let { panelId }: { panelId: string } = $props();

    const ICONS: Record<FullscreenMode, Component<{ class?: string }>> = {
        lyrics: MicVocalIcon,
        queue: ListMusicIcon,
        visualizer: Disc3Icon,
    };

    const index = $derived(MODES.indexOf(fullscreen.mode));
    let tabs: HTMLButtonElement[] = $state([]);

    function key(event: KeyboardEvent) {
        let next: number | null = null;
        if (event.key === "ArrowRight") next = (index + 1) % MODES.length;
        else if (event.key === "ArrowLeft") next = (index - 1 + MODES.length) % MODES.length;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = MODES.length - 1;
        if (next === null) return;
        event.preventDefault();
        fullscreen.mode = MODES[next];
        tabs[next]?.focus();
    }
</script>

<div
    role="tablist"
    aria-label="Fullscreen view"
    tabindex="-1"
    class="border-foreground/10 bg-background/35 relative flex rounded-full border p-1 shadow-[0_8px_30px_-10px_oklch(0_0_0/0.6)] backdrop-blur-xl"
    onkeydown={key}
>
    <!-- The sliding indicator. -->
    <span
        class="bg-foreground absolute top-1 bottom-1 left-1 w-12 rounded-full shadow-sm transition-transform duration-(--fs-slow) ease-(--fs-ease-emph)"
        style:transform="translateX({index * 100}%)"
        aria-hidden="true"
    ></span>

    {#each MODES as mode, i (mode)}
        {@const Icon = ICONS[mode]}
        {@const selected = fullscreen.mode === mode}
        <button
            bind:this={tabs[i]}
            type="button"
            role="tab"
            aria-selected={selected}
            aria-controls={panelId}
            aria-keyshortcuts={String(i + 1)}
            tabindex={selected ? 0 : -1}
            class="group/tab focus-visible:ring-ring relative grid h-10 w-12 place-items-center rounded-full transition-colors duration-(--fs-slow) ease-(--fs-ease) focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none {selected
                ? 'text-background'
                : 'text-foreground/70 hover:text-foreground'}"
            onclick={() => (fullscreen.mode = mode)}
        >
            <Icon class="size-[18px]" />
            <span class="sr-only">{MODE_LABELS[mode]}</span>
            <!-- Tooltip: the label and its key. -->
            <span
                class="bg-popover text-popover-foreground pointer-events-none absolute bottom-full mb-3 flex translate-y-1 items-center gap-2 rounded-lg px-2.5 py-1.5 text-xs font-medium whitespace-nowrap opacity-0 shadow-lg transition-[opacity,translate] duration-(--fs-quick) ease-(--fs-ease) group-hover/tab:translate-y-0 group-hover/tab:opacity-100 group-hover/tab:delay-300 group-focus-visible/tab:translate-y-0 group-focus-visible/tab:opacity-100"
                aria-hidden="true"
            >
                {MODE_LABELS[mode]}
                <kbd
                    class="border-foreground/15 bg-foreground/10 text-muted-foreground grid min-w-5 place-items-center rounded border px-1 font-sans text-[11px]"
                    >{i + 1}</kbd
                >
            </span>
        </button>
    {/each}
</div>
