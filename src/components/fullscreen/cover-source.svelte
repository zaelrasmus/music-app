<script lang="ts">
    import type { Component } from "svelte";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import MusicIcon from "@lucide/svelte/icons/music";
    import { fullscreen, type CoverSource } from "$lib/fullscreen/fullscreen.svelte";

    /**
     * Song cover or playlist cover: a small frosted pill of two icons, the
     * mode switch's idiom at a smaller size. A radiogroup: Left / Right /
     * Home / End move between the two, the label shows in a tooltip. The
     * stage only draws it while a playlist with its own cover is playing.
     */
    let { playlistName }: { playlistName: string } = $props();

    const SOURCES: readonly CoverSource[] = ["song", "playlist"];

    const ICONS: Record<CoverSource, Component<{ class?: string }>> = {
        song: MusicIcon,
        playlist: ListMusicIcon,
    };

    const labels = $derived<Record<CoverSource, string>>({
        song: "Song cover",
        playlist: `Playlist cover (${playlistName})`,
    });

    const index = $derived(SOURCES.indexOf(fullscreen.cover));
    let radios: HTMLButtonElement[] = $state([]);

    function key(event: KeyboardEvent) {
        let next: number | null = null;
        if (event.key === "ArrowRight" || event.key === "ArrowDown") next = (index + 1) % SOURCES.length;
        else if (event.key === "ArrowLeft" || event.key === "ArrowUp")
            next = (index - 1 + SOURCES.length) % SOURCES.length;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = SOURCES.length - 1;
        if (next === null) return;
        event.preventDefault();
        fullscreen.cover = SOURCES[next];
        radios[next]?.focus();
    }
</script>

<div
    role="radiogroup"
    aria-label="Cover art"
    tabindex="-1"
    class="border-foreground/10 bg-background/45 relative flex rounded-full border p-0.5 shadow-[0_8px_30px_-10px_oklch(0_0_0/0.6)] backdrop-blur-xl"
    onkeydown={key}
>
    <!-- The sliding indicator. -->
    <span
        class="bg-foreground absolute top-0.5 bottom-0.5 left-0.5 w-9 rounded-full shadow-sm transition-transform duration-(--fs-slow) ease-(--fs-ease-emph)"
        style:transform="translateX({index * 100}%)"
        aria-hidden="true"
    ></span>

    {#each SOURCES as source, i (source)}
        {@const Icon = ICONS[source]}
        {@const checked = fullscreen.cover === source}
        <button
            bind:this={radios[i]}
            type="button"
            role="radio"
            aria-checked={checked}
            aria-label={labels[source]}
            tabindex={checked ? 0 : -1}
            class="group/radio focus-visible:ring-ring relative grid h-8 w-9 place-items-center rounded-full transition-colors duration-(--fs-slow) ease-(--fs-ease) focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none {checked
                ? 'text-background'
                : 'text-foreground/70 hover:text-foreground'}"
            onclick={() => (fullscreen.cover = source)}
        >
            <Icon class="size-4" />
            <!-- Tooltip: the label. -->
            <span
                class="bg-popover text-popover-foreground pointer-events-none absolute right-0 bottom-full mb-2 max-w-64 translate-y-1 truncate rounded-lg px-2.5 py-1.5 text-xs font-medium whitespace-nowrap opacity-0 shadow-lg transition-[opacity,translate] duration-(--fs-quick) ease-(--fs-ease) group-hover/radio:translate-y-0 group-hover/radio:opacity-100 group-hover/radio:delay-300 group-focus-visible/radio:translate-y-0 group-focus-visible/radio:opacity-100"
                aria-hidden="true"
            >
                {labels[source]}
            </span>
        </button>
    {/each}
</div>
