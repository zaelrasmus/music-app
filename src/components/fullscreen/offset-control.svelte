<script lang="ts">
    import MinusIcon from "@lucide/svelte/icons/minus";
    import PlusIcon from "@lucide/svelte/icons/plus";
    import { lyricsStore } from "$lib/lyrics.svelte";

    /**
     * The lyric offset for the playing track, a quiet pill: "−", the value
     * ("+0.2 s", click to reset to zero), "+". The lyrics store's own offset,
     * so the panel, this and the stored per-track value are one number. Steps
     * of 0.1 s with the LRC sign: "+" shows the lyrics earlier (they ran
     * late), "−" later. Only for synced lyrics. The value stays enabled at
     * zero, so a keyboard reset keeps its focus.
     */
    const offsetMs = $derived(lyricsStore.offsetMs);

    /** "+0.2 s", "0.0 s", "−0.3 s" (a real minus sign). */
    function formatOffset(ms: number): string {
        if (ms === 0) return "0.0 s";
        return `${ms > 0 ? "+" : "\u2212"}${(Math.abs(ms) / 1000).toFixed(1)} s`;
    }

    const step =
        "grid h-full w-8 place-items-center rounded-full text-foreground/70 transition-colors duration-(--fs-quick) ease-(--fs-ease) hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
</script>

<div
    class="border-foreground/10 bg-foreground/6 flex h-9 items-center rounded-full border p-0.5 text-xs font-medium"
    role="group"
    aria-label="Lyrics timing"
>
    <span class="text-muted-foreground pr-1 pl-2.5" aria-hidden="true">Timing</span>
    <button
        type="button"
        class={step}
        aria-label="Show the lyrics 0.1 s later"
        title="Lyrics early? Show them 0.1 s later  ( ] )"
        onclick={() => lyricsStore.nudge(-1)}
    >
        <MinusIcon class="size-3.5" />
    </button>
    <button
        type="button"
        class="hover:bg-foreground/10 focus-visible:ring-ring h-full min-w-14 rounded-full px-1.5 text-center tabular-nums transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none {offsetMs ===
        0
            ? 'text-muted-foreground'
            : 'text-foreground'}"
        aria-label="Lyrics offset {formatOffset(offsetMs)}. Reset to zero"
        title={offsetMs === 0 ? "Lyrics offset" : "Reset the offset"}
        onclick={() => lyricsStore.setOffset(0)}
    >
        {formatOffset(offsetMs)}
    </button>
    <button
        type="button"
        class={step}
        aria-label="Show the lyrics 0.1 s earlier"
        title="Lyrics late? Show them 0.1 s earlier  ( [ )"
        onclick={() => lyricsStore.nudge(1)}
    >
        <PlusIcon class="size-3.5" />
    </button>
</div>
