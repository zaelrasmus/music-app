<script lang="ts">
    import { Slider } from "$components/ui/slider";
    import {
        playlistLook,
        PLAYLIST_LOOK_RANGES,
        type PlaylistLookNumber,
        type PlaylistLookSwitch,
    } from "$lib/playlist-look.svelte";

    /**
     * Settings → Appearance → Playlist page: the page's look, collapsed under
     * Fine-tune as the player bar's rhythm is: the hybrid artboard's tuning
     * controls (design/playlist-header/04-hybrid.html) and the space between
     * the title and the toolbar (`$lib/playlist-look.svelte.ts`). It starts
     * at the look the page was built at; Reset returns there. A playlist or
     * artist opened from Search has the same page, so it follows too.
     *
     * Header shade keeps the header's text AA at 88; above it a bright cover
     * can fall short. As with the rhythm's fill, the user's choice, which
     * Fine-tune allows and says.
     */
    const SLIDERS: { key: PlaylistLookNumber; label: string; format: (value: number) => string; hint?: string }[] = [
        {
            key: "gap",
            label: "Space above toolbar",
            format: px,
            hint: "The toolbar keeps a little room of its own above it, so the smallest values can look alike.",
        },
        { key: "blur", label: "Blur", format: px },
        {
            key: "headShade",
            label: "Header shade",
            format: grey,
            hint: "Below about 88 the header's text is easier to read; above it, over bright covers it may be harder.",
        },
        { key: "sheet", label: "Sheet darkness", format: percent },
        { key: "frost", label: "Sheet frost", format: px },
        { key: "reach", label: "Fade end", format: px },
    ];

    const SWITCHES: { key: PlaylistLookSwitch; label: string }[] = [
        { key: "hairline", label: "Hairline" },
        { key: "evenLight", label: "Even light" },
    ];

    function px(value: number) {
        return `${value} px`;
    }

    function percent(value: number) {
        return `${value}%`;
    }

    function grey(value: number) {
        return `grey ${value}`;
    }
</script>

<div class="flex flex-col gap-4">
    <p class="text-[13px] font-medium">Playlist page</p>

    <details>
        <summary
            class="text-muted-foreground hover:text-foreground w-fit cursor-pointer text-xs transition-colors select-none"
        >
            Fine-tune
        </summary>
        <div class="flex flex-col gap-3 pt-3">
            <p class="text-muted-foreground text-xs">
                Applies to your playlists and to playlists and artists opened from Search.
            </p>
            {#each SLIDERS as slider (slider.key)}
                {@const range = PLAYLIST_LOOK_RANGES[slider.key]}
                <div class="flex flex-col gap-1">
                    <div class="flex items-center gap-3">
                        <span class="text-muted-foreground w-32 shrink-0 text-xs">{slider.label}</span>
                        <Slider
                            type="single"
                            class="max-w-xs"
                            min={range.min}
                            max={range.max}
                            step={range.step}
                            value={playlistLook.look[slider.key]}
                            onValueChange={(v) => playlistLook.preview(slider.key, v)}
                            onValueCommit={(v) => {
                                playlistLook.preview(slider.key, v);
                                playlistLook.commit();
                            }}
                            thumbLabel={`Playlist page ${slider.label.toLowerCase()}`}
                            valueText={slider.format}
                        />
                        <span class="text-muted-foreground w-14 shrink-0 text-xs tabular-nums">
                            {slider.format(playlistLook.look[slider.key])}
                        </span>
                    </div>
                    {#if slider.hint}
                        <p class="text-muted-foreground pl-35 text-xs">{slider.hint}</p>
                    {/if}
                </div>
            {/each}
            {#each SWITCHES as toggle (toggle.key)}
                {@const on = playlistLook.look[toggle.key]}
                <div class="flex items-center gap-3">
                    <span class="text-muted-foreground w-32 shrink-0 text-xs">{toggle.label}</span>
                    <!-- The settings' switch (`gapless-settings.svelte`), so it reads as the same kind of control. -->
                    <button
                        type="button"
                        role="switch"
                        aria-checked={on}
                        aria-label={`Playlist page ${toggle.label.toLowerCase()}`}
                        class="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full transition-colors {on
                            ? 'bg-primary'
                            : 'bg-muted-foreground/30'}"
                        onclick={() => playlistLook.setSwitch(toggle.key, !on)}
                    >
                        <span
                            class="bg-background inline-block size-5 rounded-full shadow-sm transition-transform {on
                                ? 'translate-x-[22px]'
                                : 'translate-x-0.5'}"
                        ></span>
                    </button>
                </div>
            {/each}
            <div class="flex items-center gap-3">
                <button
                    type="button"
                    class="text-muted-foreground hover:bg-accent hover:text-foreground w-fit rounded-md border px-2.5 py-1 text-xs transition-colors
                           disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:bg-transparent"
                    disabled={playlistLook.isDefault}
                    onclick={() => playlistLook.reset()}
                >
                    Reset to defaults
                </button>
                <span class="text-muted-foreground text-xs">Back to the page as built.</span>
            </div>
        </div>
    </details>
</div>
