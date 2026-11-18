<script lang="ts">
    import WindowControls from "$components/window-controls.svelte";
    import ActivityButton from "$components/activity-button.svelte";
    import { titlebar } from "$lib/titlebar.svelte";
    import { rightPanel } from "$lib/right-panel.svelte";
    import { ICON_WIDTH } from "$lib/sidebar.svelte";
    import { backForward } from "$lib/back-forward.svelte";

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
     * glyphs get more room between them. The hover shape is a pill inset inside
     * a button, or its whole height for the window controls; the whole button
     * is the hit area. Back and forward are the exception: bare arrows with
     * no hover shape, two 24x28px halves of one 48px control, so it fits over
     * the sidebar's rail.
     *
     * Its height is the user's (Settings → Appearance → Title bar), grown to
     * fit a toolbar docked in it (`titlebar.height`, refresh S41a). Every page
     * reaches up under it and draws the bar's backdrop itself, at rest or once
     * its toolbar sticks (`page/page-header.svelte`), so the strip draws
     * nothing and lets the pointer through to the page between the sidebar
     * and the right panel: a toolbar docked there stays usable, and the page's
     * own drag regions move the window. Over the sidebar and a right panel
     * below the bar, where no page lies under it, the strip drags the window
     * itself. A right panel with its tabs in the bar lies under the strip
     * there (refresh S41d): the strip lets the pointer through to its tabs,
     * and the panel's empty header drags the window instead.
     */


    /** The activity button's width, held for it while it is absent. */
    const ACTIVITY_SLOT = 40;
</script>

<!--
  Back and forward: thin, wide arrows drawn here rather than Lucide's square
  ones (in the spirit of Discord's), bare like the bar's other glyphs. Hovered,
  an arrow nudges 2px the way it points; reduced motion keeps it still. Faded
  and inert with nowhere to go, but kept in place.
-->
{#snippet arrow(label: string, enabled: boolean, onclick: () => void, direction: "back" | "forward")}
    <button
        type="button"
        class="group/arrow text-foreground/60 enabled:hover:text-foreground focus-visible:ring-ring/50 disabled:text-foreground/20 grid h-full w-6 place-items-center rounded-md transition-colors focus-visible:ring-1 focus-visible:outline-none"
        aria-label={label}
        title={label}
        disabled={!enabled}
        {onclick}
    >
        <svg
            width="18"
            height="12"
            viewBox="0 0 18 12"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class="duration-quick ease-standard transition-transform {enabled
                ? direction === 'back'
                    ? 'motion-safe:group-hover/arrow:-translate-x-0.5'
                    : 'motion-safe:group-hover/arrow:translate-x-0.5'
                : ''}"
        >
            {#if direction === "back"}
                <path d="M16.25 6H1.75M6.25 1.5 1.75 6l4.5 4.5" />
            {:else}
                <path d="M1.75 6h14.5M11.75 1.5 16.25 6l-4.5 4.5" />
            {/if}
        </svg>
    </button>
{/snippet}

<header
    class="pointer-events-none relative z-20 flex shrink-0 items-stretch pl-1"
    style:height="{titlebar.height}px"
>
    <!-- Over the sidebar and the right panel: no page under the strip there. -->
    <div
        data-tauri-drag-region
        class="pointer-events-auto absolute inset-y-0 left-0"
        style:width="{titlebar.pageLeft}px"
    ></div>
    <div
        data-tauri-drag-region
        class="pointer-events-auto absolute inset-y-0 right-0"
        style:width="{rightPanel.raisedNow ? 0 : titlebar.pageRight}px"
    ></div>

    <!--
      Back and forward, over the sidebar and never over the page (S3): a
      48px control centred over the rail's icon column, which is where the
      expanded sidebar's icons sit too, so a mode change never moves them.
      The wrapper spans the rail from the window's edge, back out of the
      bar's `pl-1`. Positioned, so it lies over the drag region under it.
    -->
    <div class="relative -ml-1 flex shrink-0 items-center justify-center" style:width="{ICON_WIDTH}px">
        <div class="pointer-events-auto flex h-7 w-12 items-stretch">
            {@render arrow("Back (Alt+←)", backForward.canBack, () => backForward.back(), "back")}
            {@render arrow("Forward (Alt+→)", backForward.canForward, () => backForward.forward(), "forward")}
        </div>
    </div>

    <div class="h-full flex-1"></div>

    <div class="pointer-events-auto relative flex shrink-0 items-stretch">
        <!-- Only present while there is something to report. -->
        <ActivityButton />
    </div>

    <!--
      Measured for what a docked toolbar keeps clear (`titlebar.buttonsEnd`),
      plus the activity button's slot whether it shows or not, so a download
      starting never moves the toolbar.

      Only the window's buttons: the theme lives in Settings → Appearance,
      which gives the right panel's tabs room in this row (port L15).
    -->
    <div
        class="pointer-events-auto relative flex shrink-0 items-stretch"
        bind:clientWidth={null, (width) => (titlebar.buttonsEnd = (width ?? 0) + ACTIVITY_SLOT)}
    >
        <WindowControls />
    </div>
</header>
