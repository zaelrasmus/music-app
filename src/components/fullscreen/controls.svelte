<script lang="ts">
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import PauseIcon from "@lucide/svelte/icons/pause";
    import PlayIcon from "@lucide/svelte/icons/play";
    import RepeatIcon from "@lucide/svelte/icons/repeat";
    import Repeat1Icon from "@lucide/svelte/icons/repeat-1";
    import ShuffleIcon from "@lucide/svelte/icons/shuffle";
    import SkipBackIcon from "@lucide/svelte/icons/skip-back";
    import SkipForwardIcon from "@lucide/svelte/icons/skip-forward";
    import Volume1Icon from "@lucide/svelte/icons/volume-1";
    import Volume2Icon from "@lucide/svelte/icons/volume-2";
    import VolumeXIcon from "@lucide/svelte/icons/volume-x";
    import Slider from "$components/fullscreen/slider.svelte";
    import { asleep } from "$lib/fullscreen/motion.svelte";
    import type { NowPlaying } from "$lib/fullscreen/now-playing.svelte";
    import { player } from "$lib/player.svelte";

    /**
     * Seek with both times, the transport and the volume. Split layout: a
     * column as wide as the cover, volume on its own quiet row. Centred
     * (visualizer): a wider bar near the bottom, volume at the right end of
     * the transport row. `hidden` fades the transport and volume (idle);
     * `hideSeek` also fades the seek row. The pointer resting on any of it
     * keeps the chrome awake (`data-keep-awake`).
     *
     * Seeking follows the player bar: a live handle while dragging
     * (`scrubTo`), one seek on release (`commitScrub`); volume previews while
     * dragging and persists on release.
     */
    interface Props {
        centred: boolean;
        track: NowPlaying | null;
        hidden: boolean;
        hideSeek: boolean;
    }

    let { centred, track, hidden, hideSeek }: Props = $props();

    // Total comes from the scanned tag, as on the player bar.
    const totalSecs = $derived(track?.durationSecs ?? 0);
    const loading = $derived(player.state === "loading");
    const playing = $derived(player.state === "playing");
    const seekable = $derived(totalSecs > 0 && player.state !== "stopped" && !loading);
    const position = $derived(
        Math.min(Math.max(player.scrubbing ? player.scrubSecs : player.positionSecs, 0), Math.max(totalSecs, 1)),
    );
    const volume = $derived(player.muted ? 0 : player.volume);
    const repeatLabel = $derived(
        player.repeat === "one"
            ? "Repeat this track"
            : player.repeat === "all"
              ? "Repeat the playlist"
              : "Repeat off — the playlist stops at the end",
    );

    function formatTime(secs: number) {
        if (!Number.isFinite(secs) || secs < 0) return "0:00";
        const total = Math.floor(secs);
        return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
    }

    const ghost =
        "relative grid size-11 shrink-0 place-items-center rounded-full transition-[background-color,color,scale] duration-(--fs-quick) ease-(--fs-ease) hover:bg-foreground/10 active:scale-90 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
    const off = "text-foreground/65 hover:text-foreground";
</script>

<div class="flex flex-col" data-keep-awake style:width={centred ? "min(36rem, 62cqw)" : "var(--fs-cover)"}>
    <!-- Seek and times. -->
    <div data-flip="size" class="w-full {asleep(hideSeek)}">
        <Slider
            value={position}
            max={Math.max(totalSecs, 1)}
            label="Seek"
            format={(v) => `${formatTime(v)} of ${formatTime(totalSecs)}`}
            disabled={!seekable}
            onScrub={(v) => player.scrubTo(v)}
            onCommit={(v) => player.commitScrub(v)}
        />
        <div class="text-muted-foreground mt-0.5 flex justify-between text-xs font-medium tabular-nums">
            <span>{formatTime(player.displaySecs)}</span>
            <span>{formatTime(totalSecs)}</span>
        </div>
    </div>

    <div
        class="grid items-center {asleep(hidden)} {centred
            ? 'mt-1 grid-cols-[1fr_auto_1fr]'
            : 'mt-2 grid-cols-1 justify-items-center gap-3'}"
    >
        {#if centred}<span></span>{/if}

        <!-- Transport. -->
        <div data-flip class="flex items-center gap-[clamp(0.25rem,1cqw,1rem)]">
            <button
                type="button"
                class="{ghost} {player.shuffle ? 'text-foreground' : off}"
                aria-label="Shuffle"
                aria-pressed={player.shuffle}
                title={player.shuffle ? "Shuffle on" : "Shuffle off"}
                onclick={() => player.toggleShuffle()}
            >
                <ShuffleIcon class="size-[18px]" />
                {#if player.shuffle}<span class="bg-foreground absolute bottom-1 size-1 rounded-full"></span>{/if}
            </button>

            <button
                type="button"
                class="{ghost} {off}"
                aria-label="Previous track"
                title="Previous (P)"
                onclick={() => player.previous()}
            >
                <SkipBackIcon class="size-[22px] fill-current" />
            </button>

            <!-- Disabled on there being no track, not on being unable to name one. -->
            <button
                type="button"
                class="bg-foreground text-background focus-visible:ring-ring grid size-16 shrink-0 place-items-center rounded-full shadow-[0_10px_30px_-8px_oklch(0_0_0/0.6)] transition-[scale] duration-(--fs-quick) ease-(--fs-ease) hover:scale-105 focus-visible:ring-2 focus-visible:ring-offset-4 focus-visible:ring-offset-transparent focus-visible:outline-none active:scale-95 disabled:opacity-50 disabled:hover:scale-100"
                aria-label={loading ? "Loading" : playing ? "Pause" : "Play"}
                title={playing ? "Pause (Space)" : "Play (Space)"}
                disabled={loading || player.trackId === null}
                onclick={() => player.togglePlayPause()}
            >
                {#if loading}
                    <LoaderIcon class="size-7 animate-spin" />
                {:else if playing}
                    <PauseIcon class="size-7 fill-current" />
                {:else}
                    <PlayIcon class="size-7 translate-x-[2px] fill-current" />
                {/if}
            </button>

            <button
                type="button"
                class="{ghost} {off}"
                aria-label="Next track"
                title="Next (N)"
                onclick={() => player.next()}
            >
                <SkipForwardIcon class="size-[22px] fill-current" />
            </button>

            <button
                type="button"
                class="{ghost} {player.repeat !== 'off' ? 'text-foreground' : off}"
                aria-label={repeatLabel}
                title={repeatLabel}
                aria-pressed={player.repeat !== "off"}
                onclick={() => player.cycleRepeat()}
            >
                {#if player.repeat === "one"}
                    <Repeat1Icon class="size-[18px]" />
                {:else}
                    <RepeatIcon class="size-[18px]" />
                {/if}
                {#if player.repeat !== "off"}<span class="bg-foreground absolute bottom-1 size-1 rounded-full"></span>{/if}
            </button>
        </div>

        <!-- Volume. -->
        <div data-flip class="flex items-center gap-1.5 {centred ? 'justify-self-end' : ''}">
            <button
                type="button"
                class="hover:bg-foreground/10 focus-visible:ring-ring grid size-8 shrink-0 place-items-center rounded-full transition-colors duration-(--fs-quick) ease-(--fs-ease) focus-visible:ring-2 focus-visible:outline-none {off}"
                aria-label={player.muted ? "Unmute (M)" : "Mute (M)"}
                title={player.muted ? "Unmute (M)" : "Mute (M)"}
                onclick={() => player.toggleMute()}
            >
                {#if volume === 0}
                    <VolumeXIcon class="size-4" />
                {:else if volume < 0.5}
                    <Volume1Icon class="size-4" />
                {:else}
                    <Volume2Icon class="size-4" />
                {/if}
            </button>
            <Slider
                class="w-24"
                compact
                value={volume}
                max={1}
                label="Volume"
                format={(v) => `${Math.round(v * 100)}%`}
                onScrub={(v) => player.previewVolume(v)}
                onCommit={(v) => player.setVolume(v)}
            />
        </div>
    </div>
</div>
