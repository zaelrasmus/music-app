<script lang="ts">
    import { chrome } from "$lib/chrome.svelte";

    /**
     * Minimise, maximise and close.
     *
     * The glyphs are drawn for this bar (design/window-controls/03-soft.html)
     * rather than taken from Windows or from Lucide: a square with soft
     * corners, and a minus and an X shorter than the box they sit in, all with
     * round caps. Round caps keep them in the same family as the app's Lucide
     * icons; the shorter strokes keep them quieter than Lucide's, which at this
     * size read heavier than the window controls people are used to.
     *
     * Drawn on a 12px grid and shown at 12px, so the 1.25 stroke is 1.25
     * screen pixels; at 10px they read too small next to the titlebar icons.
     *
     * 44px wide: wider than the 40px titlebar buttons
     * (design/header-layout/02-one-grid-40.html) so the three glyphs get more
     * room between them, a little under Windows' own 46px. The width is fixed
     * in pixels -- these have to line up with the physical corner of the
     * screen when maximised, and a rem-based size would drift with the font
     * scale.
     *
     * As tall as the bar, whatever height the user gave it.
     *
     * The hover fills the whole button, edge to edge, as window controls do.
     * An inset pill like the other titlebar buttons was tried and read wrong
     * here: these belong to the window, not to the app.
     */

    const base =
        "inline-grid h-full w-[44px] place-items-center text-titlebar-foreground transition-colors duration-75 hover:bg-foreground/10 hover:text-foreground active:bg-foreground/[0.16] focus-visible:outline-none focus-visible:bg-foreground/10";

    /**
     * Close is the only control with a colour: its glyph turns red on hover
     * rather than the whole button, which is calmer than Windows' red block
     * and still says "this one is different".
     */
    const close = `${base} hover:!text-destructive focus-visible:!text-destructive`;
</script>

{#snippet glyph(shape: "minimise" | "maximise" | "restore" | "close")}
    <svg
        width="12"
        height="12"
        viewBox="0 0 12 12"
        fill="none"
        stroke="currentColor"
        stroke-width="1.25"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
    >
        {#if shape === "minimise"}
            <path d="M2.5 6h7" />
        {:else if shape === "maximise"}
            <rect x="2" y="2" width="8" height="8" rx="2.5" />
        {:else if shape === "restore"}
            <!-- The standard "restore down": front square bottom-left, the one behind peeking out top-right. -->
            <rect x="1.75" y="3.75" width="6.5" height="6.5" rx="2" />
            <path d="M4 1.75h4.25a2 2 0 0 1 2 2V8" />
        {:else}
            <path d="M3 3l6 6M9 3L3 9" />
        {/if}
    </svg>
{/snippet}

<!--
  No drag region here: a drag started on a button would move the window instead
  of pressing it. The gap is why the titlebar marks its regions individually
  rather than wrapping everything.
-->
<div class="flex shrink-0 items-stretch">
    <button
        type="button"
        class={base}
        aria-label="Minimise"
        title="Minimise"
        onclick={() => chrome.minimize()}
    >
        {@render glyph("minimise")}
    </button>
    <button
        type="button"
        class={base}
        aria-label={chrome.maximized ? "Restore" : "Maximise"}
        title={chrome.maximized ? "Restore" : "Maximise"}
        onclick={() => chrome.toggleMaximize()}
    >
        {@render glyph(chrome.maximized ? "restore" : "maximise")}
    </button>
    <button
        type="button"
        class={close}
        aria-label="Close"
        title="Close"
        onclick={() => chrome.close()}
    >
        {@render glyph("close")}
    </button>
</div>
