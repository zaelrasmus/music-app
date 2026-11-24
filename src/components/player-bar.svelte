<script lang="ts">
    import * as library from "$lib/api/library";
    import ScrubBar from "$components/scrub-bar.svelte";
    import EdgeSeek from "$components/player-bar/edge-seek.svelte";
    import PlayerWaveform from "$components/player-bar/player-waveform.svelte";
    import RhythmBackdrop from "$components/player-bar/rhythm-backdrop.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import SourceBadge from "$components/source-badge.svelte";
    import ArtistLink from "$components/artist-link.svelte";
    import { coverSeed } from "$lib/cover";
    import { player } from "$lib/player.svelte";
    import { queueStore } from "$lib/queue.svelte";
    import { rightPanel } from "$lib/right-panel.svelte";
    import { trackStore, type Track } from "$lib/tracks.svelte";
        import { cacheStore } from "$lib/cache.svelte";
    import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
    import { abLoop } from "$lib/ab-loop.svelte";
    import { waveform } from "$lib/waveform.svelte";
    import { extras } from "$lib/extras.svelte";
    import { playerBar, RHYTHM_TEXT_LIFT } from "$lib/player-bar.svelte";
    import { adaptive } from "$lib/adaptive.svelte";
    import { formatCountdown, sleepStore } from "$lib/sleep.svelte";
    import ListMusicIcon from "@lucide/svelte/icons/list-music";
    import Mic2Icon from "@lucide/svelte/icons/mic-2";
    import PlayIcon from "@lucide/svelte/icons/play";
    import PauseIcon from "@lucide/svelte/icons/pause";
    import SkipBackIcon from "@lucide/svelte/icons/skip-back";
    import SkipForwardIcon from "@lucide/svelte/icons/skip-forward";
    import ShuffleIcon from "@lucide/svelte/icons/shuffle";
    import RepeatIcon from "@lucide/svelte/icons/repeat";
    import Repeat1Icon from "@lucide/svelte/icons/repeat-1";
    import Volume2Icon from "@lucide/svelte/icons/volume-2";
    import Volume1Icon from "@lucide/svelte/icons/volume-1";
    import VolumeXIcon from "@lucide/svelte/icons/volume-x";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import WifiOffIcon from "@lucide/svelte/icons/wifi-off";
    import Maximize2Icon from "@lucide/svelte/icons/maximize-2";
    import MoonIcon from "@lucide/svelte/icons/moon";

    /**
     * The player bar: what is playing, the transport and seek, the panels and
     * volume. It sits on the window background with one hairline above it,
     * not on a raised card.
     *
     * Four layouts and three sizes (`$lib/player-bar.svelte`), chosen in
     * Settings → Appearance. The pieces are snippets shared by every layout,
     * so a label or a disabled rule lives once; each layout only arranges
     * them. The size is one scale passed down as custom properties on the
     * footer, never per-control conditionals.
     *
     * The controls are drawn one way in every layout: one outline icon size
     * and stroke, gaps by purpose (`--pb-gap-in` inside a group,
     * `--pb-gap-out` between transport, time, now playing and the right-hand
     * groups), a dot under shuffle and repeat when on, the seek handle visible
     * at rest, and no n/m counter. Play stays the one solid control. Where
     * the transport is anchored at the left edge (Inline, Edge) play comes
     * first; centred transports keep previous, play, next. The right-hand
     * side is the same in every layout, so muscle memory survives a layout
     * change: the A-B loop when switched on in Extras, the panels (lyrics,
     * queue), the volume, then fullscreen in the corner.
     *
     * While a sleep timer is set, a moon with the time left sits just before
     * the panels (refresh S27d): a status, so it never toggles; a click opens
     * the Queue tab on its sleep timer footer. Compact Inline and Edge are
     * the tight rows, so there the moon goes without its time. It joins the
     * right-hand side on its left, which every layout pins to the right, so
     * no control moves when it comes; in Inline the seek gives up the room.
     *
     * Adaptive colour (`$lib/adaptive.svelte`): with Accents the seek's
     * played part (Line, Edge, Waveform) and the volume fill take the playing
     * cover's colour; Accents + Ambient adds a soft wash behind the bar
     * centred on the cover, `--adaptive-bar-wash` of the colour there fading
     * out over `WASH_REACH` px. Its centre is measured, so it follows the
     * cover in every layout and size. Play stays black and white (refresh
     * S45d).
     */

    /**
     * What is playing, described by whichever list can describe it.
     *
     * `player.trackId` is the identity and nothing else gets a vote. The two
     * sources arrive as separate events — `player-state` carries the id,
     * `player-queue` carries the details — so between them the queue still
     * describes the *previous* track. Reading it unconditionally is what put
     * the last song's title and artwork over the new song's audio.
     *
     * The queue payload is preferred where it agrees, because the backend
     * hydrates it directly and so knows about a YouTube result saved seconds
     * ago that the library list has not reloaded yet. The library list is
     * second, and a direct fetch by id is the floor under both — so this
     * returning `null` now means the track is genuinely not in the database,
     * not merely that an event has yet to arrive.
     */
    const nowPlaying = $derived.by(() => {
        const id = player.trackId;
        if (id === null) return null;

        const queued = queueStore.current;
        if (queued?.trackId === id) return queued;

        const known = trackStore.tracks.find((t) => t.id === id);
        if (known) return known;

        // Asked for by id when neither list could answer. See `fetched`.
        return fetched?.id === id ? fetched.track : null;
    });

    /**
     * Something is playing that the bar cannot name.
     *
     * Now a genuinely transient state: it lasts as long as the fetch below,
     * rather than as long as whatever event went missing. It is still worth a
     * branch of its own, because the alternatives are a flat lie ("Nothing
     * playing", with audio coming out of the speakers) or the previous track's
     * title sitting over the new one's music.
     */
    const undescribed = $derived(player.trackId !== null && nowPlaying === null);

    /**
     * Ask for the track by id, rather than waiting to be told about it.
     *
     * Both earlier attempts at this bug patched the *push*: make the queue
     * payload arrive, then make the bar re-ask for it. Neither removed the
     * dependency, so the bar could still be left holding an id it had no way
     * to describe, and for a streamed audition — `in_library = 0`, so no
     * library row to fall back on — that reads as "Loading track details…"
     * over audible music.
     *
     * A fetch by id cannot come back describing somebody else, which is what
     * makes one attempt per track correct here. The re-ask it replaces was
     * bounded on the *identity* of the last payload seen, and every payload is
     * freshly deserialised — so a bar that stayed undescribed re-armed on each
     * reply and spun a request round trip per event, forever.
     */
    // Deliberately not `$state`: the effect reads it as a latch, and making it
    // reactive would have the effect depend on its own write.
    let asked: number | null = null;
    let fetched = $state<{ id: number; track: Track } | null>(null);

    $effect(() => {
        const id = player.trackId;
        if (id === null || !undescribed || asked === id) return;

        asked = id;
        void library.trackDetails(id)
            .then((track) => {
                if (track) fetched = { id, track };
            })
            // Re-arm, so a transient failure is not permanent. The latch is
            // what keeps this from becoming a retry loop: it only clears for
            // the track that actually failed.
            .catch(() => {
                if (asked === id) asked = null;
            });
    });

    // Total comes from the scanned tag, not from rodio, whose total_duration
    // is None for several formats.
    /**
     * The playing track's artwork.
     *
     * `nowPlaying` is a queue entry or a library row depending on which
     * arrived first, and only the queue entry carries a cover key -- so this
     * reads it defensively rather than assuming a shape.
     */
    const coverKey = $derived(
        (nowPlaying as { coverKey?: string | null } | null)?.coverKey ?? null,
    );

    /** Same shape question as the cover key: both list types carry it. */
    const remoteThumbnail = $derived(
        (nowPlaying as { remoteThumbnailUrl?: string | null } | null)
            ?.remoteThumbnailUrl ?? null,
    );

    const totalSecs = $derived(nowPlaying?.durationSecs ?? 0);
    const loading = $derived(player.state === "loading");
    /**
     * Nothing is arriving. Deliberately not shown as an error: the buffer
     * absorbs short drops, so by the time this appears it is worth saying, and
     * it usually recovers on its own.
     */
    const stalled = $derived(player.stalled);
    // Nothing to seek within until audio is actually flowing.
    const seekable = $derived(
        totalSecs > 0 && player.state !== "stopped" && !loading,
    );

    // Kept within [0, max] so the bar never has to snap a value back at us.
    // On VBR files the real position can drift past the tag-reported duration.
    const sliderMax = $derived(Math.max(totalSecs, 1));
    const sliderValue = $derived(
        Math.min(Math.max(player.displaySecs, 0), sliderMax),
    );

    /**
     * Named by what it acts on, not just by its mode.
     *
     * "Repeat all" and the queue panel's loop button were both a circular arrow
     * saying "again", and the difference between them — playlist versus the
     * handful of tracks queued by hand — was invisible until you had been
     * caught by it. Saying which list each one means is the cheapest fix.
     */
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
        const m = Math.floor(total / 60);
        const s = total % 60;
        return `${m}:${String(s).padStart(2, "0")}`;
    }

    const scale = $derived(playerBar.scale);
    const layout = $derived(playerBar.layout);
    /** Inline and Edge anchor the transport at the left edge: play first. */
    const playFirst = $derived(layout === "inline" || layout === "edge");
    const volume = $derived(player.muted ? 0 : player.volume);
    /** Edge's seek is the bar's top edge, with no height to give a waveform. */
    const showWave = $derived(extras.waveform && layout !== "edge");
    /** Classic stacks the seek under the transport; Inline and Split give it the row's height. */
    const waveHeight = $derived(layout === "classic" ? scale.wave : scale.waveRow);
    /** The seek's played part and the volume fill: the adaptive colour, or the default greys. */
    const fill = $derived(adaptive.accents ? "var(--adaptive)" : undefined);

    /** How far the wash reaches sideways from the cover's centre, px. */
    const WASH_REACH = 420;
    let footer = $state<HTMLElement | null>(null);
    let coverButton = $state<HTMLElement | null>(null);
    /** The cover's centre in the bar, px from its left edge; null before it is measured. */
    let washX = $state<number | null>(null);
    const wash = $derived(adaptive.ambient && nowPlaying !== null);

    function measureWash() {
        if (!footer || !coverButton) {
            washX = null;
            return;
        }
        const bar = footer.getBoundingClientRect();
        const cover = coverButton.getBoundingClientRect();
        washX = cover.left + cover.width / 2 - bar.left;
    }

    // The cover moves with the layout, the size, the window's width and, in
    // the centred layouts, the title's length.
    $effect(() => {
        if (!wash || !footer) return;
        void playerBar.layout;
        void playerBar.size;
        void nowPlaying?.title;
        void sleepStore.armed;
        void coverButton;
        const observer = new ResizeObserver(measureWash);
        observer.observe(footer);
        const frame = requestAnimationFrame(measureWash);
        return () => {
            observer.disconnect();
            cancelAnimationFrame(frame);
        };
    });
    /**
     * Reduced motion turns the backdrop off whatever is stored: a pulsing bar
     * is the motion opted out of. So does Show rhythm in → Song row, leaving
     * the bar exactly as with Rhythm off.
     */
    const rhythm = $derived(playerBar.barRhythm);
    /** Over the rhythm columns, the seek and volume tracks' empty part: a translucent foreground line instead of `bg-muted`. */
    const track = $derived(rhythm !== "off" ? "color-mix(in oklch, var(--foreground) 28%, transparent)" : undefined);

    /** Ghost buttons in the transport row; the play button is separate. */
    const ghost =
        "grid size-(--pb-ghost) shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-accent focus-visible:outline-none focus-visible:bg-accent disabled:opacity-40 disabled:hover:bg-transparent";
    const on = "text-foreground";
    const off = "text-muted-foreground hover:text-foreground";
    const icon = "size-(--pb-icon)";
    /** The on state, besides the brighter colour: brightness alone is easy to miss in black and white. */
    const dot =
        "pointer-events-none absolute bottom-0.5 left-1/2 size-(--pb-dot) -translate-x-1/2 rounded-full bg-foreground";
    const time = "w-(--pb-time-box) shrink-0 text-(length:--pb-time) text-muted-foreground tabular-nums";

    /** What the sleep status says, for its label and tooltip. */
    const sleepLabel = $derived(
        sleepStore.endOfTrack
            ? "Sleep timer: stops at the end of this track"
            : sleepStore.endOfQueue
              ? "Sleep timer: stops at the end of the queue"
              : `Sleep timer: ${sleepStore.fading ? "fading out, " : ""}stops in ${formatCountdown(sleepStore.remaining ?? 0)}`,
    );
    const sleepTimeShown = $derived(!(playerBar.size === "compact" && playFirst));
</script>

{#snippet trackInfo()}
    {#if nowPlaying}
        <!--
          The cover and the title open the track's details in the right
          panel, a toggle like the queue and lyrics buttons (as the lab);
          fullscreen is the button in the corner and F.
        -->
        <button
            bind:this={coverButton}
            type="button"
            id="right-panel-details-button"
            class="focus-visible:ring-ring shrink-0 rounded-lg transition-opacity duration-quick ease-standard hover:opacity-85 focus-visible:ring-2 focus-visible:outline-none"
            aria-label="Track details"
            title="Track details"
            aria-pressed={rightPanel.showing("details")}
            aria-controls="right-panel"
            onclick={() => rightPanel.toggle("details")}
        >
            <CoverArt
                seed={coverSeed(nowPlaying)}
                coverKey={coverKey}
                src={remoteThumbnail}
                class="size-(--pb-cover) rounded-lg"
            />
        </button>
        <div class="flex min-w-0 flex-col items-start gap-0.5">
            <button
                type="button"
                class="max-w-full truncate rounded-sm text-left text-(length:--pb-title) leading-tight font-medium underline-offset-2 hover:underline focus-visible:underline focus-visible:outline-none"
                title="Track details"
                aria-pressed={rightPanel.showing("details")}
                aria-controls="right-panel"
                onclick={() => rightPanel.toggle("details")}
            >
                {nowPlaying.title}
            </button>
            <span class="text-muted-foreground flex max-w-full min-w-0 items-center gap-1.5 text-(length:--pb-artist) leading-tight">
                {#if stalled}
                    <span class="text-foreground/80 flex items-center gap-1">
                        <WifiOffIcon class="size-3" />
                        Reconnecting…
                    </span>
                {:else if loading}
                    <span>Loading…</span>
                {:else}
                    <!-- `player.trackId`, not `nowPlaying.id`: this can
                         be a queue entry, which carries `trackId`, or a
                         library row, which carries `id`. The player knows
                         it unambiguously, and it is what is playing. -->
                    {#if player.trackId !== null}
                        <ArtistLink
                            trackId={player.trackId}
                            artist={nowPlaying.artist}
                            source={nowPlaying.source}
                            class="selectable"
                        />
                    {/if}
                    <SourceBadge
                        source={nowPlaying.source}
                        state={nowPlaying.state}
                        durationSecs={nowPlaying.durationSecs}
                        cached={player.trackId !== null &&
                            cacheStore.isCached(player.trackId)}
                        compact
                    />
                {/if}
            </span>
        </div>
    {:else if undescribed}
        <!--
          Playing, but not yet describable. "Nothing playing" would be a
          flat lie with audio coming out of the speakers, and showing the
          last song's title instead is the lie this branch exists to
          replace. So: the shape of a track, and an honest label.
        -->
        <div class="bg-muted grid size-(--pb-cover) shrink-0 place-items-center rounded-lg">
            <ListMusicIcon class="text-muted-foreground size-(--pb-glyph)" />
        </div>
        <div class="flex min-w-0 flex-col gap-0.5">
            <span class="text-muted-foreground truncate text-(length:--pb-title) leading-tight">
                Loading track details…
            </span>
        </div>
    {:else}
        <div class="bg-muted grid size-(--pb-cover) shrink-0 place-items-center rounded-lg">
            <ListMusicIcon class="text-muted-foreground size-(--pb-glyph)" />
        </div>
        <span class="text-muted-foreground truncate text-(length:--pb-title)">Nothing playing</span>
    {/if}
{/snippet}

{#snippet playButton()}
    <!-- The one solid control. Everything else on this bar is a modifier;
         this is the verb.

         Disabled on there being no track, not on being unable to name one:
         a bar that cannot show the title must still pause. -->
    <button
        type="button"
        class="bg-foreground text-background grid size-(--pb-play) shrink-0 place-items-center rounded-full transition-transform duration-quick ease-standard hover:scale-105 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background active:scale-95 disabled:opacity-50 disabled:hover:scale-100"
        aria-label={loading
            ? "Loading"
            : player.state === "playing"
              ? "Pause"
              : "Play"}
        disabled={loading || player.trackId === null}
        onclick={() => player.togglePlayPause()}
    >
        {#if loading}
            <LoaderIcon class="{icon} animate-spin" />
        {:else if player.state === "playing"}
            <PauseIcon class="{icon} fill-current" />
        {:else}
            <PlayIcon class="{icon} translate-x-[1px] fill-current" />
        {/if}
    </button>
{/snippet}

{#snippet previousButton()}
    <button
        type="button"
        class="{ghost} {off}"
        aria-label="Previous track"
        title="Previous"
        onclick={() => player.previous()}
    >
        <SkipBackIcon class={icon} />
    </button>
{/snippet}

{#snippet nextButton()}
    <button
        type="button"
        class="{ghost} {off}"
        aria-label="Next track"
        title="Next"
        onclick={() => player.next()}
    >
        <SkipForwardIcon class={icon} />
    </button>
{/snippet}

{#snippet transport()}
    <div class="flex shrink-0 items-center gap-(--pb-gap-in)">
        {#if playFirst}
            {@render playButton()}
            {@render previousButton()}
            {@render nextButton()}
        {/if}

        <button
            type="button"
            class="{ghost} relative {player.shuffle ? on : off}"
            aria-label="Shuffle"
            title={player.shuffle ? "Shuffle on" : "Shuffle off"}
            aria-pressed={player.shuffle}
            onclick={() => player.toggleShuffle()}
        >
            <ShuffleIcon class={icon} />
            {#if player.shuffle}
                <span class={dot} aria-hidden="true"></span>
            {/if}
        </button>

        {#if !playFirst}
            {@render previousButton()}
            {@render playButton()}
            {@render nextButton()}
        {/if}

        <button
            type="button"
            class="{ghost} relative {player.repeat !== 'off' ? on : off}"
            aria-label={repeatLabel}
            title={repeatLabel}
            aria-pressed={player.repeat !== "off"}
            onclick={() => player.cycleRepeat()}
        >
            {#if player.repeat === "one"}
                <Repeat1Icon class={icon} />
            {:else}
                <RepeatIcon class={icon} />
            {/if}
            {#if player.repeat !== "off"}
                <span class={dot} aria-hidden="true"></span>
            {/if}
        </button>
    </div>
{/snippet}

<!--
  Elapsed, the seek bar, total: the caller's row decides how wide the bar is.
  The waveform takes Studio's times: the total with "−remaining" under it.
  Elapsed carries an invisible second line of the same size, so it sits level
  with the total rather than on the column's centre.
-->
{#snippet seekRow()}
    {#if showWave}
        <span class="{time} flex flex-col items-end leading-none">
            <span>{formatTime(player.displaySecs)}</span>
            <span class="invisible mt-0.5 text-(length:--pb-remain)" aria-hidden="true">−0:00</span>
        </span>

        <PlayerWaveform
            value={sliderValue}
            max={sliderMax}
            position={player.positionSecs}
            playing={player.state === "playing"}
            height={waveHeight}
            peaks={waveform.peaks}
            disabled={!seekable}
            valueText="{formatTime(player.displaySecs)} of {formatTime(totalSecs)}"
            format={formatTime}
            loop={extras.abLoop ? abLoop.points : null}
            loopPending={extras.abLoop ? abLoop.pending : null}
            accent={adaptive.accents}
            onScrub={(v) => player.scrubTo(v)}
            onCommit={(v) => player.commitScrub(v)}
        />

        <span class="{time} flex flex-col items-start leading-none">
            <span>{formatTime(totalSecs)}</span>
            <span class="text-muted-foreground/70 mt-0.5 text-(length:--pb-remain) whitespace-nowrap">
                <span class="sr-only">Remaining </span>−{formatTime(Math.max(totalSecs - player.displaySecs, 0))}
            </span>
        </span>
    {:else}
        {@render seekLine()}
    {/if}
{/snippet}

{#snippet seekLine()}
    <span class="{time} text-right">
        {formatTime(player.displaySecs)}
    </span>

    <ScrubBar
        value={sliderValue}
        max={sliderMax}
        step={5}
        disabled={!seekable}
        label="Seek"
        valueText="{formatTime(player.displaySecs)} of {formatTime(totalSecs)}"
        handleAtRest
        loop={extras.abLoop ? abLoop.points : null}
        loopPending={extras.abLoop ? abLoop.pending : null}
        {fill}
        {track}
        onScrub={(v) => player.scrubTo(v)}
        onCommit={(v) => player.commitScrub(v)}
    />

    <span class={time}>
        {formatTime(totalSecs)}
    </span>
{/snippet}

<!-- The A-B loop, only when switched on in Extras. -->
{#snippet extraButtons()}
    {#if extras.abLoop}
        <!--
          One button, three states: mark A, mark B, clear.

          Sequential rather than three controls, because someone setting a loop
          is listening rather than looking — the gesture is a press at the start
          of the phrase and another at the end.
        -->
        <button
            type="button"
            class="{ghost} relative {abLoop.active || abLoop.pending !== null ? on : off}"
            aria-label={abLoop.active
                ? "Clear the loop"
                : abLoop.pending !== null
                  ? "Set the end of the loop"
                  : "Set the start of a loop"}
            title={abLoop.active
                ? `Looping ${formatTime(abLoop.points![0])}–${formatTime(abLoop.points![1])} — click to clear`
                : abLoop.pending !== null
                  ? `A set at ${formatTime(abLoop.pending)} — click again to set B`
                  : "Loop a section (A-B)"}
            aria-pressed={abLoop.active}
            disabled={!seekable}
            onclick={() => abLoop.mark()}
        >
            <RepeatIcon class={icon} />
            {#if abLoop.pending !== null && !abLoop.active}
                <span class="absolute mt-4 text-[8px] leading-none font-bold">A</span>
            {:else if abLoop.active}
                <span class={dot} aria-hidden="true"></span>
            {/if}
        </button>
    {/if}
{/snippet}

<!-- Only while a timer is set; the time in the bar's tabular time text. -->
{#snippet sleepStatus()}
    {#if sleepStore.armed}
        <button
            type="button"
            class="text-foreground hover:bg-accent focus-visible:bg-accent flex h-(--pb-ghost) shrink-0 items-center gap-1 rounded-md px-1.5 transition-colors duration-quick ease-standard focus-visible:outline-none"
            aria-label={sleepLabel}
            title={sleepLabel}
            onclick={() => rightPanel.focusSleepTimer()}
        >
            <MoonIcon class="size-3.5" />
            {#if sleepTimeShown}
                <span class="text-(length:--pb-time) whitespace-nowrap tabular-nums" aria-hidden="true">
                    {sleepStore.endOfTrack
                        ? "end of track"
                        : sleepStore.endOfQueue
                          ? "end of queue"
                          : formatCountdown(sleepStore.remaining ?? 0)}
                </span>
            {/if}
        </button>
    {/if}
{/snippet}

{#snippet panelButtons()}
    <button
        type="button"
        id="right-panel-lyrics-button"
        class="{ghost} {rightPanel.showing('lyrics') ? on : off}"
        aria-label="Lyrics"
        title="Lyrics  (Ctrl+L)"
        aria-pressed={rightPanel.showing("lyrics")}
        aria-controls="right-panel"
        disabled={player.trackId === null && !rightPanel.showing("lyrics")}
        onclick={() => rightPanel.toggle("lyrics")}
    >
        <Mic2Icon class={icon} />
    </button>

    <button
        type="button"
        id="right-panel-queue-button"
        class="{ghost} relative {rightPanel.showing('queue') ? on : off}"
        aria-label="Queue"
        title="Queue  (Ctrl+Q)"
        aria-pressed={rightPanel.showing("queue")}
        aria-controls="right-panel"
        onclick={() => rightPanel.toggle("queue")}
    >
        <ListMusicIcon class={icon} />
        {#if player.manualLength > 0}
            <!-- The queue is the thing worth a badge; the context position
                 is not, and would read as a total. On the button's corner,
                 so its arrival never moves the buttons beside it. -->
            <span
                class="bg-primary text-primary-foreground absolute -top-0.5 -right-1 min-w-4 rounded-full px-1 text-center text-[10px] leading-4 font-medium tabular-nums"
            >
                {player.manualLength}
            </span>
        {/if}
    </button>
{/snippet}

{#snippet volumeGroup()}
    <button
        type="button"
        class="{ghost} {off}"
        aria-label={player.muted ? "Unmute" : "Mute"}
        title={player.muted ? "Unmute" : "Mute"}
        onclick={() => player.toggleMute()}
    >
        {#if volume === 0}
            <VolumeXIcon class={icon} />
        {:else if volume < 0.5}
            <Volume1Icon class={icon} />
        {:else}
            <Volume2Icon class={icon} />
        {/if}
    </button>

    <!--
      102px at Standard: ten percent wider than Spotify's, which is 93px.

      That figure is measured rather than eyeballed. Spotify gives the whole
      volume control `flex: 0 1 125px` and puts a `.control-button` inside
      it at a fixed 32px, leaving 93px of slider. Our mute button is 32px
      too, so the two sit in directly comparable space.

      Still lighter than the seek bar — see `compact`. Width is what makes
      it a volume control; weight is what keeps it from reading as a second
      progress bar.
    -->
    <ScrubBar
        class="w-(--pb-volume) shrink-0"
        compact
        value={volume}
        max={1}
        step={0.05}
        label="Volume"
        valueText="{Math.round(volume * 100)}%"
        {fill}
        {track}
        onScrub={(v) => player.previewVolume(v)}
        onCommit={(v) => player.setVolume(v)}
    />
{/snippet}

<!-- The right-hand side, the same in every layout. -->
{#snippet controls()}
    <div class="flex shrink-0 items-center gap-(--pb-gap-out)">
        {#if extras.abLoop}
            <div class="flex shrink-0 items-center gap-(--pb-gap-in)">
                {@render extraButtons()}
            </div>
        {/if}
        <!-- The sleep status leans on the panels group (the queue it opens) with the inner gap. -->
        <div class="flex shrink-0 items-center gap-(--pb-gap-in)">
            {@render sleepStatus()}
            {@render panelButtons()}
        </div>
        <div class="flex shrink-0 items-center gap-(--pb-gap-in)">
            {@render volumeGroup()}
        </div>
        <button
            type="button"
            class="{ghost} {off}"
            aria-label="Fullscreen"
            title="Fullscreen  (F)"
            disabled={player.trackId === null}
            onclick={() => fullscreen.enter()}
        >
            <Maximize2Icon class={icon} />
        </button>
    </div>
{/snippet}

<!--
  The player bar sits on the background, not on a raised card. The demo draws
  it as part of the window rather than as a panel stuck to the bottom, and a
  single hairline is enough to separate it from the list above. Edge puts its
  seek line in the hairline's place.
-->
<!--
  `z-30` makes the bar its own stacking context: the rhythm backdrop's -z-10
  stays under the controls and over the window, and the waveform's tooltip
  rises over the view above, the lyrics overlay (z-20) included. The
  fullscreen player (z-40) still covers it.

  While the rhythm columns show, they sit behind the text, so the bar's muted
  text (artist, times, idle icons) is lifted to stay AA over a column
  (`RHYTHM_TEXT_LIFT`, shared with the playing song row).
-->
<footer
    bind:this={footer}
    class="relative z-30 flex h-(--pb-bar) shrink-0 items-center gap-(--pb-gap-out) px-4 {layout === 'edge'
        ? ''
        : 'border-border/60 border-t'} {rhythm !== 'off' ? RHYTHM_TEXT_LIFT : ''}"
    style:--pb-bar="{scale.bar}px"
    style:--pb-cover="{scale.cover}px"
    style:--pb-ghost="{scale.ghost}px"
    style:--pb-icon="{scale.icon}px"
    style:--pb-glyph="{scale.glyph}px"
    style:--pb-play="{scale.play}px"
    style:--pb-title="{scale.title}px"
    style:--pb-artist="{scale.artist}px"
    style:--pb-time="{scale.time}px"
    style:--pb-time-box="{scale.timeBox}px"
    style:--pb-volume="{scale.volume}px"
    style:--pb-info="{scale.info}px"
    style:--pb-gap-in="{scale.gapIn}px"
    style:--pb-gap-out="{scale.gapOut}px"
    style:--pb-gap-text="{scale.gapText}px"
    style:--pb-dot="{scale.dot}px"
    style:--pb-split="{scale.split}px"
    style:--pb-remain="{scale.remain}px"
>
    <!-- Ambient: the cover's colour as a faint light from the cover, behind everything, the rhythm columns included. -->
    {#if wash && washX !== null}
        <div
            class="pointer-events-none absolute inset-0 -z-10"
            style:background-image="radial-gradient(ellipse {WASH_REACH}px 180% at {washX}px 50%, color-mix(in oklab, var(--adaptive-glow) var(--adaptive-bar-wash), transparent), transparent)"
            aria-hidden="true"
        ></div>
    {/if}

    <!-- Before the controls, so it sits behind them (over the wash): square columns, a dim fill and a lit cap. -->
    {#if rhythm !== "off"}
        <RhythmBackdrop look={playerBar.look} />
    {/if}

    {#if layout === "inline"}
        <!-- Transport first, so a long or short title never moves it. -->
        {@render transport()}
        <div class="flex max-w-(--pb-info) min-w-0 items-center gap-(--pb-gap-text)">
            {@render trackInfo()}
        </div>
        <!-- The seek takes whatever is left; min-w-56 (a bar of about 130px) so the track info truncates first. -->
        <div class="flex min-w-56 flex-1 items-center gap-(--pb-gap-text)">
            {@render seekRow()}
        </div>
        {@render controls()}
    {:else if layout === "edge"}
        <!-- The seek is the top edge itself, in place of the hairline. -->
        <EdgeSeek
            value={sliderValue}
            max={sliderMax}
            step={5}
            disabled={!seekable}
            label="Seek"
            valueText="{formatTime(player.displaySecs)} of {formatTime(totalSecs)}"
            loop={extras.abLoop ? abLoop.points : null}
            loopPending={extras.abLoop ? abLoop.pending : null}
            {fill}
            onScrub={(v) => player.scrubTo(v)}
            onCommit={(v) => player.commitScrub(v)}
        />

        <!-- Equal flexible sides keep the track info on the window's centre line. Transport and times are two groups. -->
        <div class="flex min-w-0 flex-1 items-center gap-(--pb-gap-out)">
            {@render transport()}
            <!-- The line carries no times of its own; they sit by the transport, small. -->
            <span
                class="text-muted-foreground shrink-0 text-(length:--pb-time) whitespace-nowrap tabular-nums"
            >
                {formatTime(player.displaySecs)} / {formatTime(totalSecs)}
            </span>
        </div>
        <div class="flex max-w-(--pb-info) min-w-0 items-center gap-(--pb-gap-text)">
            {@render trackInfo()}
        </div>
        <div class="flex min-w-0 flex-1 items-center justify-end">
            {@render controls()}
        </div>
    {:else if layout === "split"}
        <!--
          Left: a fixed column, so the title's length never moves the transport.
          It is the one part that gives way when the window is narrow (down to
          the cover); the seek keeps its minimum.
        -->
        <div class="flex min-w-(--pb-cover) shrink basis-(--pb-split) items-center gap-(--pb-gap-text)">
            {@render trackInfo()}
        </div>

        <!--
          Centre: transport then the seek between its times, one cluster. No
          min-w-0, so its minimum (with the seek's) pushes on the side columns
          instead of squeezing the bar. The cap keeps the bar from running the
          whole width of a wide window; the cluster then centres.
        -->
        <div class="flex flex-1 items-center justify-center gap-(--pb-gap-out)">
            {@render transport()}
            <!-- 10rem: the narrowest the bar itself may get, on top of both times. -->
            <div
                class="flex max-w-[44rem] min-w-[calc(10rem+2*var(--pb-time-box)+2*var(--pb-gap-text))] flex-1 items-center gap-(--pb-gap-text)"
            >
                {@render seekRow()}
            </div>
        </div>

        <!-- Right: as wide as the left column, so the cluster sits on the window's centre line. -->
        <div class="flex shrink basis-(--pb-split) items-center justify-end">
            {@render controls()}
        </div>
    {:else}
        <!--
          Left: what is playing.
          Wider than the demo's, which truncated the title while leaving a large
          empty gap before the transport. The centre column is fixed, so this can
          take whatever the window has spare.
        -->
        <div class="flex min-w-0 flex-1 items-center gap-(--pb-gap-text)">
            {@render trackInfo()}
        </div>

        <!-- Centre: transport over the seek bar. Fixed width, so the controls stay
             put as the title beside them changes length. -->
        <div class="flex w-[34rem] max-w-[45%] shrink-0 flex-col items-center gap-1">
            {@render transport()}
            <div class="flex w-full items-center gap-(--pb-gap-text)">
                {@render seekRow()}
            </div>
        </div>

        <!-- Right: the panels and volume. -->
        <div class="flex min-w-0 flex-1 items-center justify-end">
            {@render controls()}
        </div>
    {/if}
</footer>
