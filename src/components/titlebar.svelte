<script lang="ts">
    import WindowControls from "$components/window-controls.svelte";
    import ThemeToggle from "$components/theme-toggle.svelte";
    import ActivityButton from "$components/activity-button.svelte";
    import { sidebar } from "$lib/sidebar.svelte";
    import PanelLeftIcon from "@lucide/svelte/icons/panel-left";
    import PanelLeftCloseIcon from "@lucide/svelte/icons/panel-left-close";
    import PanelLeftDashedIcon from "@lucide/svelte/icons/panel-left-dashed";

    /**
     * The window frame.
     *
     * Almost empty, which is the demo's decision and the right one. The bar
     * used to carry the view's name and the playing track; both were already
     * on screen -- the view name above the list it names, the track in the
     * player bar -- so the titlebar was repeating things rather than saying
     * anything. An empty strip reads as part of the window; a busy one reads
     * as a toolbar you have to check.
     *
     * `data-tauri-drag-region` is what makes an undecorated window movable, and
     * it acts on the element the press lands on -- so it goes on the bar and on
     * the inert middle, never on a control. Tauri also handles double-click to
     * maximise on those same regions, which is the gesture people reach for
     * without being told.
     *
     * Every button on the bar is a 40px square (design/header-layout/
     * 02-one-grid-40.html); the window controls are wider, 44px, so their
     * glyphs get more room between them. The hover shape is a pill inset inside each
     * button; the whole button is the hit area.
     */

    const TOGGLE_LABELS = {
        expanded: "Collapse sidebar to icons",
        icons: "Hide sidebar",
        hidden: "Show sidebar",
    } as const;

    const toggleLabel = $derived(TOGGLE_LABELS[sidebar.mode]);
</script>

<header
    data-tauri-drag-region
    class="bg-titlebar flex h-10 shrink-0 items-stretch pl-1"
>
    <!--
      The one control that has to live here. Hiding the sidebar removes every
      other way to bring it back, so the toggle cannot live inside the thing it
      hides.
    -->
    <button
        type="button"
        class="text-titlebar-foreground hover:text-foreground hover:before:bg-foreground/10 focus-visible:before:bg-foreground/10 relative inline-grid h-full w-10 shrink-0 place-items-center transition-colors before:absolute before:inset-x-[3px] before:inset-y-1.5 before:rounded-md before:transition-colors focus-visible:outline-none [&>svg]:relative"
        aria-label={toggleLabel}
        title="{toggleLabel}  (Ctrl+B)"
        onclick={() => sidebar.cycle()}
    >
        {#if sidebar.mode === "expanded"}
            <PanelLeftCloseIcon class="size-4" />
        {:else if sidebar.mode === "icons"}
            <PanelLeftDashedIcon class="size-4" />
        {:else}
            <PanelLeftIcon class="size-4" />
        {/if}
    </button>

    <div data-tauri-drag-region class="h-full flex-1"></div>

    <div class="flex shrink-0 items-stretch">
        <!-- Only present while there is something to report. -->
        <ActivityButton />
        <ThemeToggle chrome />
    </div>

    <!--
      The app's buttons on one side, the window's on the other. A hairline
      says it with less room than a gap; it is decoration, so hidden from
      assistive tech.
    -->
    <div class="bg-border mx-1 h-6 w-px shrink-0 self-center" aria-hidden="true"></div>

    <WindowControls />
</header>
