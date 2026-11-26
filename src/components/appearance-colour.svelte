<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { Slider } from "$components/ui/slider";
    import { adaptive, INTENSITY_RANGE, type AdaptiveLevel } from "$lib/adaptive.svelte";
    import type { ImmersionPart } from "$lib/adaptive-theme";

    /**
     * Settings → Appearance → Adaptive colour (port S13, refresh S45f).
     *
     * Level names the layers; Fine-tune, collapsed, sets the Intensity and,
     * under Immersive, switches each part of it on or off (adaptive immersion
     * S6). A grey cover gives no colour at any level.
     */
    const LEVELS: { id: AdaptiveLevel; label: string; description: string }[] = [
        {
            id: "off",
            label: "Off",
            description: "Black and white everywhere.",
        },
        {
            id: "accents",
            label: "Accents",
            description: "The seek bar, volume, playing bars, lyrics and Sound take the playing cover's colour.",
        },
        {
            id: "ambient",
            label: "Accents + Ambient",
            description: "Also a faint glow of it behind the player bar and over the side panel.",
        },
        {
            id: "immersive",
            label: "Immersive",
            description: "Also leans the whole window, text and hover included, toward the cover's colour, keeping text readable.",
        },
    ];

    const PARTS: { key: ImmersionPart; label: string }[] = [
        { key: "surfaces", label: "Surfaces" },
        { key: "primary", label: "Primary text" },
        { key: "muted", label: "Muted text and icons" },
        { key: "borders", label: "Borders and hairlines" },
        { key: "fills", label: "Hover and selected fills" },
    ];
</script>

<div class="flex flex-col gap-2">
    <SettingsChoice
        label="Adaptive colour"
        choices={LEVELS}
        value={adaptive.level}
        onchoose={(id) => adaptive.setLevel(id)}
    />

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
                min={INTENSITY_RANGE.min}
                max={INTENSITY_RANGE.max}
                step={1}
                value={adaptive.intensity}
                onValueChange={(v) => adaptive.previewIntensity(v)}
                onValueCommit={(v) => adaptive.commitIntensity(v)}
                aria-label="Adaptive colour intensity"
            />
            <span class="text-muted-foreground w-12 shrink-0 text-xs tabular-nums">
                {adaptive.intensity} %
            </span>
        </div>
        <p class="text-muted-foreground pt-1 text-xs">Intensity: 100 is the cover's colour; lower mixes it towards the text colour.</p>
        {#if adaptive.level === "immersive"}
            <div class="flex flex-col gap-3 pt-3">
                <p class="text-muted-foreground text-xs">
                    What Immersive tints. Surfaces are the background, sidebar, panels and popovers.
                </p>
                {#each PARTS as part (part.key)}
                    {@const on = adaptive.parts[part.key]}
                    <div class="flex items-center gap-3">
                        <span class="text-muted-foreground w-40 shrink-0 text-xs">{part.label}</span>
                        <!-- The settings' switch (`gapless-settings.svelte`), so it reads as the same kind of control. -->
                        <button
                            type="button"
                            role="switch"
                            aria-checked={on}
                            aria-label={`Immersive ${part.label.toLowerCase()}`}
                            class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors {on
                                ? 'bg-primary'
                                : 'bg-muted-foreground/30'}"
                            onclick={() => adaptive.setPart(part.key, !on)}
                        >
                            <span
                                class="bg-background inline-block size-5 rounded-full shadow-sm transition-transform {on
                                    ? 'translate-x-[22px]'
                                    : 'translate-x-0.5'}"
                            ></span>
                        </button>
                    </div>
                {/each}
            </div>
        {/if}
    </details>
</div>
