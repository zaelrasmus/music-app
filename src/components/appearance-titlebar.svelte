<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { Slider } from "$components/ui/slider";
    import {
        titlebar,
        TITLEBAR_RANGE,
        TITLEBAR_SIZES,
        type BarPresence,
        type TitlebarSize,
        type WhenScrolling,
    } from "$lib/titlebar.svelte";

    /**
     * Settings → Appearance → Title bar.
     *
     * Size names three heights; Fine-tune, collapsed, sets the same stored
     * number to the pixel, so a height between the names selects no chip.
     * Presence and When scrolling combine freely (refresh S41c).
     */
    const SIZES: { id: TitlebarSize; label: string }[] = [
        { id: "standard", label: "Standard" },
        { id: "large", label: "Large" },
        { id: "extraLarge", label: "Extra large" },
    ];

    const PRESENCES: { id: BarPresence; label: string; description: string }[] = [
        {
            id: "always",
            label: "Always visible",
            description: "The bar is drawn over every page, and the page starts below it.",
        },
        {
            id: "dynamic",
            label: "Blends with the page",
            description: "No bar while the page is at rest; it appears once the toolbar reaches the top.",
        },
    ];

    const WHEN_SCROLLING: { id: WhenScrolling; label: string; description: string }[] = [
        {
            id: "bar",
            label: "Toolbar in the bar",
            description: "The page's toolbar docks into the title bar as you scroll.",
        },
        {
            id: "below",
            label: "Toolbar under the bar",
            description: "The page's toolbar stays pinned just below the title bar as you scroll.",
        },
    ];

    const sizeChoices = $derived(
        SIZES.map((size) => ({
            ...size,
            detail: `${TITLEBAR_SIZES[size.id]} px`,
            description: describeHeight(),
        })),
    );

    /** What the bar is right now, and why when it is not the chosen height. */
    function describeHeight() {
        return titlebar.grown
            ? `Drawn at ${titlebar.height} px so the docked toolbar fits.`
            : `The bar is ${titlebar.height} px tall.`;
    }
</script>

<div class="flex flex-col gap-2">
    <SettingsChoice
        label="Title bar size"
        choices={sizeChoices}
        value={titlebar.size}
        onchoose={(id) => titlebar.setSize(id)}
    />
    {#if titlebar.size === null}
        <p class="text-muted-foreground text-xs">
            Custom: {titlebar.userHeight} px. {describeHeight()}
        </p>
    {/if}

    <details>
        <summary
            class="text-muted-foreground hover:text-foreground w-fit cursor-pointer text-xs transition-colors select-none"
        >
            Fine-tune
        </summary>
        <div class="flex items-center gap-3 pt-3">
            <Slider
                type="single"
                class="max-w-xs"
                min={TITLEBAR_RANGE.min}
                max={TITLEBAR_RANGE.max}
                step={1}
                value={titlebar.userHeight}
                onValueChange={(v) => titlebar.previewHeight(v)}
                onValueCommit={(v) => titlebar.commitHeight(v)}
                aria-label="Title bar height"
            />
            <span class="text-muted-foreground w-12 shrink-0 text-xs tabular-nums">
                {titlebar.userHeight} px
            </span>
        </div>
    </details>
</div>

<SettingsChoice
    label="Title bar presence"
    choices={PRESENCES}
    value={titlebar.presence}
    onchoose={(id) => titlebar.setPresence(id)}
/>

<SettingsChoice
    label="When scrolling"
    choices={WHEN_SCROLLING}
    value={titlebar.whenScrolling}
    onchoose={(id) => titlebar.setWhenScrolling(id)}
/>
