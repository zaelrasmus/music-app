<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { Slider } from "$components/ui/slider";
    import { adaptive, INTENSITY_RANGE, type AdaptiveLevel } from "$lib/adaptive.svelte";

    /**
     * Settings → Appearance → Adaptive colour (port S13, refresh S45f).
     *
     * Level names the layers; Fine-tune, collapsed, sets the Intensity. A
     * grey cover gives no colour at any level.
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
    </details>
</div>
