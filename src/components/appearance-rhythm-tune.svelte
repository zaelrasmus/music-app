<script lang="ts">
    import { Slider } from "$components/ui/slider";
    import { playerBar, RHYTHM_RANGES, type RhythmLook } from "$lib/player-bar.svelte";

    /**
     * Settings → Appearance → Player bar → Rhythm's Fine-tune: the six numbers
     * of the columns' look, collapsed under the Rhythm row as the title bar's
     * height is. Subtle and Strong set all six; any slider then reads Custom.
     * The caller shows it only while Rhythm is on and the player bar shows it.
     * The player bar's alone: the playing song row is always a fixed Subtle
     * design (`track-row.svelte`).
     *
     * Fill and the top line's strength show the stored values, the adaptive
     * colour's Accents at full intensity; the foreground draws at half of them.
     */
    const SLIDERS: { key: keyof RhythmLook; label: string; format: (value: number) => string }[] = [
        { key: "pitch", label: "Column spacing", format: px },
        { key: "gap", label: "Gap", format: px },
        { key: "height", label: "Height", format: percent },
        { key: "fill", label: "Fill", format: percent },
        { key: "cap", label: "Top line", format: px },
        { key: "capAlpha", label: "Top line strength", format: percent },
    ];

    const LABELS = { subtle: "Subtle", strong: "Strong" } as const;

    function px(value: number) {
        return `${value} px`;
    }

    function percent(value: number) {
        return `${Math.round(value * 100)}%`;
    }
</script>

<details>
    <summary
        class="text-muted-foreground hover:text-foreground w-fit cursor-pointer text-xs transition-colors select-none"
    >
        Fine-tune
    </summary>
    <div class="flex flex-col gap-3 pt-3">
        <p class="text-muted-foreground text-xs">The player bar only; the playing song's row is always subtle.</p>
        {#each SLIDERS as slider (slider.key)}
            {@const range = RHYTHM_RANGES[slider.key]}
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-32 shrink-0 text-xs">{slider.label}</span>
                <Slider
                    type="single"
                    class="max-w-xs"
                    min={range.min}
                    max={range.max}
                    step={range.step}
                    value={playerBar.look[slider.key]}
                    onValueChange={(v) => playerBar.previewLook(slider.key, v)}
                    onValueCommit={(v) => {
                        playerBar.previewLook(slider.key, v);
                        playerBar.commitLook(playerBar.look);
                    }}
                    thumbLabel={`Rhythm ${slider.label.toLowerCase()}`}
                    valueText={slider.format}
                />
                <span class="text-muted-foreground w-12 shrink-0 text-xs tabular-nums">
                    {slider.format(playerBar.look[slider.key])}
                </span>
            </div>
        {/each}
        <div class="flex items-center gap-3">
            <button
                type="button"
                class="text-muted-foreground hover:bg-accent hover:text-foreground w-fit rounded-md border px-2.5 py-1 text-xs transition-colors
                       disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent"
                disabled={playerBar.rhythmPreset === playerBar.presetToReset}
                onclick={() => playerBar.resetLook()}
            >
                Reset
            </button>
            <span class="text-muted-foreground text-xs">Back to {LABELS[playerBar.presetToReset]}.</span>
        </div>
    </div>
</details>
