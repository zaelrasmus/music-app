<script module lang="ts">
    import { RHYTHM_PRESETS, type RhythmLook } from "$lib/player-bar.svelte";

    /**
     * The one row drawing the rhythm columns, across every list in the window.
     * A track can be listed twice (history logs every play), and each row
     * holding a backdrop would be a canvas and a frame loop apiece; the first
     * row of the playing track to claim it draws, the others wait for it to go.
     */
    const rhythmRow = $state<{ holder: symbol | null }>({ holder: null });

    /**
     * The row's own fixed design, quieter than the bar's: user, "i kinda wan
     * the bars in the song row more quiter ... The height very similar in
     * how's the bar its in the lab", then "just the fine-tuning config
     * affects to the bar in the player bar. In the song row using a constant
     * design", then "make the rythm bars in song row always subtle". So
     * neither Fine-tune nor Subtle/Strong reaches the row: it is always the
     * Subtle design below, and only Off (or Show rhythm in) turns it off.
     *
     * The design lab's row drew at most 60% of the row at 6% (Subtle) without
     * adaptive colour. The backdrop draws a look's fill at half without
     * adaptive colour, so the row takes 0.8 of the preset's fill (Subtle
     * 0.15 -> 6%), the lit top the lab never had at 0.6 of the preset's, and
     * the lab's height; pitch, gap and the top line's thickness are the
     * preset's.
     */
    function rowOf(look: RhythmLook): RhythmLook {
        return { ...look, height: 0.6, fill: look.fill * 0.8, capAlpha: look.capAlpha * 0.6 };
    }
    const ROW_LOOK: RhythmLook = rowOf(RHYTHM_PRESETS.subtle);
</script>

<script lang="ts">
    import { Input } from "$components/ui/input";
    import { autoScrollTowards, stopAutoScroll } from "$lib/autoscroll.svelte";
    import { scrollContainer } from "$lib/scroll-container.svelte";
    import { selection } from "$lib/selection.svelte";
    import TrackMenu from "$components/track-menu.svelte";
    import SourceBadge from "$components/source-badge.svelte";
    import ArtistLink from "$components/artist-link.svelte";
    import TagChip from "$components/tag-chip.svelte";
    import CoverArt from "$components/cover-art.svelte";
    import PlayingBars from "$components/playing-bars.svelte";
    import RhythmBackdrop from "$components/player-bar/rhythm-backdrop.svelte";
    import { playerBar, RHYTHM_TEXT_LIFT } from "$lib/player-bar.svelte";
    import { coverSeed } from "$lib/cover";
    import { adaptive } from "$lib/adaptive.svelte";
    import { cacheStore } from "$lib/cache.svelte";
    import { loudnessStore } from "$lib/loudness.svelte";
    import LoaderIcon from "@lucide/svelte/icons/loader-circle";
    import { player } from "$lib/player.svelte";
    import type { Track } from "$lib/tracks.svelte";
    import type { PlaySource } from "$lib/bindings/PlaySource";
    import { metadataEditor } from "$lib/metadata.svelte";
    import { tagStore } from "$lib/tags.svelte";
    import { libraryView } from "$lib/library-view.svelte";
    import { historyStore } from "$lib/history.svelte";
    import PlayIcon from "@lucide/svelte/icons/play";
    import PauseIcon from "@lucide/svelte/icons/pause";
    import CheckIcon from "@lucide/svelte/icons/check";
    import GripVerticalIcon from "@lucide/svelte/icons/grip-vertical";
    import type { Snippet } from "svelte";

    /**
     * One track.
     *
     * The anatomy is the demo's -- artwork, title, duration -- with four
     * changes, all of which came out of reviewing it:
     *
     *  - No clock icon before the duration. Fifty-six identical glyphs saying
     *    what the `m:ss` format already says.
     *  - Every row has two lines, always. The demo showed an artist line only
     *    on rows that had one, so titles did not share a baseline down the list
     *    and the eye had to re-find the text on every row.
     *  - The artwork is the play control. It was decorative in the demo, taking
     *    width and row height and returning nothing; putting the control where
     *    the eye already is means the row needs no separate play column.
     *  - The playing row is marked. The demo had a track playing, in the list,
     *    unmarked -- the one piece of state a list like this has to show.
     */

    /** How a row participates in drag-to-reorder, when its list supports it. */
    export type Reorder = {
        /** False while filtered, when a display index is not a stored one. */
        enabled: boolean;
        over: boolean;
        onStart: () => void;
        onOver: () => void;
        onLeave: () => void;
        onDrop: () => void;
        onEnd: () => void;
    };

    interface Props {
        track: Track;
        /** Ids forming the context when this row is played, in display order. */
        queueIds?: number[];
        index: number;
        /** Shown as "Next from …" in the queue panel. */
        contextName?: string;
        /** What the history logs the play as played from; left out, the core logs it as unknown. */
        source?: PlaySource;
        /** Overrides the default "play this list from here". */
        onPlay?: () => void;
        reorder?: Reorder;
        /** Extra menu items for this list, e.g. "Remove from playlist". */
        extra?: Snippet;
        /**
         * The list as displayed, which turns on multi-select for this row.
         *
         * Passed rather than read from a store because a range means what the
         * eye sees -- the rows between these two -- and only the list knows
         * what order it is currently showing.
         */
        selectable?: number[];
        /** The song's tags as chips; the library's View menu can hide them (refresh S30c). */
        showTags?: boolean;
        /**
         * Its place in the playlist, 1-based (refresh S35c, Custom order): the
         * number at rest, the drag handle under the pointer, in one slot.
         */
        number?: number;
        /** The sorted value when it is not on the row already (refresh S29g). */
        detail?: { text: string; title: string } | null;
    }

    let {
        track,
        queueIds = [],
        index,
        contextName = "your library",
        source,
        onPlay,
        reorder,
        extra,
        selectable,
        showTags = true,
        number,
        detail = null,
    }: Props = $props();

    const selected = $derived(!!selectable && selection.has(track.id));

    /**
     * Picking without ever taking a click away from playing.
     *
     * A plain click plays, as it always has -- changing that to "select", the
     * way Spotify does, would break the one gesture everyone already knows.
     * Selection lives on the checkbox and on the modifiers, which is how a
     * mail client does it and costs nothing to anyone not using it.
     */
    function pick(event: MouseEvent) {
        if (!selectable) return false;

        if (event.shiftKey) {
            event.preventDefault();
            selection.extendTo(track.id, selectable);
            return true;
        }

        if (event.ctrlKey || event.metaKey) {
            event.preventDefault();
            selection.toggle(track.id);
            return true;
        }

        return false;
    }

    const isCurrent = $derived(player.isCurrent(track.id));
    const isPlaying = $derived(isCurrent && player.state === "playing");

    /**
     * The player bar's rhythm columns behind this row while its track plays
     * or is paused (paused, they settle flat), quieter than the bar's and
     * fixed (`ROW_LOOK`): Rhythm on and Show rhythm in including the song row
     * (`rowRhythmOn`) turn them on; Subtle/Strong and Fine-tune do not reach
     * them. Read from the track, not the element, so a virtualised list
     * that hands this row another track moves them.
     */
    const wantsRhythm = $derived(
        isCurrent && player.state !== "stopped" && playerBar.rowRhythmOn,
    );
    const rhythmKey = Symbol("rhythm row");
    const showsRhythm = $derived(wantsRhythm && rhythmRow.holder === rhythmKey);

    // Claims the columns when they are free; tracks `holder` so a waiting row
    // takes them over once the holder lets go.
    $effect(() => {
        if (wantsRhythm && rhythmRow.holder === null) rhythmRow.holder = rhythmKey;
    });

    // Lets go when this row stops wanting them, or unmounts.
    $effect(() => {
        if (!wantsRhythm) return;
        return () => {
            if (rhythmRow.holder === rhythmKey) rhythmRow.holder = null;
        };
    });
    const tags = $derived(tagStore.forTrack(track.id));
    const missing = $derived(track.state === "missing");

    /**
     * Two fit before the duration column starts losing to them. Drawn as Dot
     * chips (refresh S29f): a neutral chip with a colour dot, so a list of
     * tagged rows stays black and white.
     */
    const shownTags = $derived(tags.slice(0, 2));
    const hiddenTags = $derived(tags.slice(2));

    /** The row element, used as the drag preview when the handle is grabbed. */
    let rowElement = $state<HTMLDivElement | null>(null);

    /** The list this row scrolls inside, for auto-scrolling during a drag. */
    const scroller = scrollContainer();

    /** This row's menu, so a right-click anywhere on it can raise it. */
    let menuOpen = $state(false);

    let tagging = $state(false);
    let newTag = $state("");
    let tagInput = $state<HTMLInputElement | null>(null);

    function play() {
        if (isCurrent) {
            void player.togglePlayPause();
        } else if (onPlay) {
            onPlay();
        } else {
            void player.playQueue(queueIds, index, contextName, source);
        }
    }

    function startEdit() {
        void metadataEditor.edit(track);
    }

    function startTagging() {
        tagging = true;
        // The menu that opened this is still closing and will pull focus back
        // to its trigger; the next frame is after that.
        requestAnimationFrame(() => tagInput?.focus());
    }

    async function commitTag() {
        if (newTag.trim() === "") {
            tagging = false;
            return;
        }
        await tagStore.assign(track.id, newTag);
        newTag = "";
        tagging = false;
    }

    /**
     * Reloads the two lists that library membership changes the contents of.
     *
     * Done here rather than pushed onto every call site: a row appears in four
     * different lists and all of them would need the same three lines. History
     * is included because the menu's verb ("Add" vs "Remove") is read from the
     * row, so a stale row would offer to add something twice.
     */
    function refreshLists() {
        void libraryView.refresh();
        void historyStore.load();
    }

    function formatDuration(secs: number | null) {
        if (secs === null) return "—";
        const m = Math.floor(secs / 60);
        const s = secs % 60;
        return `${m}:${String(s).padStart(2, "0")}`;
    }
</script>

<!--
  A plain element, not an `<li>`.

  The list belongs to whatever is listing: a virtualised list has to own the
  positioned wrapper itself, and an `<li>` inside an `<li>` is not valid HTML.
  Every caller supplies the list element and its item, which is where that
  decision belongs anyway — this component knows what a track looks like, not
  what it is one of.
-->
<div
    bind:this={rowElement}
    class="group/row has-[:focus-visible]:ring-ring relative rounded-lg transition-colors has-[:focus-visible]:ring-2
           {reorder?.over ? 'bg-accent ring-foreground/25 ring-1' : ''}
           {selected ? 'bg-primary/10 ring-primary/30 ring-1' : ''}
           {isCurrent ? 'bg-foreground/[0.055]' : 'hover:bg-foreground/[0.04]'}
           {showsRhythm ? `isolate overflow-hidden ${RHYTHM_TEXT_LIFT}` : ''}"
    class:opacity-50={missing}
    draggable={reorder?.enabled ? "true" : "false"}
    ondragstart={(e) => {
        if (!reorder?.enabled) return;
        // The three lines that make a drag a *move*.
        //
        // Without a payload the drag carries nothing, and a drag carrying
        // nothing is refused by every drop target -- which is the prohibited
        // cursor, with no `drop` event ever firing. The value is unused; that
        // there *is* one is the whole point. `effectAllowed` then has to agree
        // with the `dropEffect` set below, or the browser refuses on the
        // mismatch instead.
        e.dataTransfer?.setData("text/plain", "row");
        if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
        reorder.onStart();
    }}
    ondragover={(e) => {
        if (!reorder) return;
        // Unconditionally, and *before* any other test. Not calling this is
        // how a target says "no", so a guarded version made a row that was
        // merely not reorderable look broken instead of inert.
        e.preventDefault();
        if (!reorder.enabled) return;
        if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
        // The only reliable pointer position during a drag: `dragover` is the
        // one event that carries one.
        autoScrollTowards(scroller?.element ?? null, e.clientY);
        reorder.onOver();
    }}
    ondragleave={() => reorder?.onLeave()}
    ondrop={(e) => {
        if (!reorder) return;
        e.preventDefault();
        stopAutoScroll();
        if (reorder.enabled) reorder.onDrop();
    }}
    ondragend={() => {
        stopAutoScroll();
        reorder?.onEnd();
    }}
    oncontextmenu={(e) => {
        // The row is the target. Reaching for a small button at its end to do
        // what right-click does everywhere else was the thing worth removing.
        e.preventDefault();
        menuOpen = true;
    }}
>
    <!--
      The rhythm columns, first so they sit behind everything. While they show
      the row is its own stacking context, clipped to its rounded box, and its
      muted text is lifted as the bar's is. The focus ring is a box-shadow, so
      the clip leaves it whole.
    -->
    {#if showsRhythm}
        <RhythmBackdrop look={ROW_LOOK} />
    {/if}

    <div class="flex items-center gap-3 pr-4 pl-3">
        {#if selectable && selection.active}
            <!--
              Only once a selection exists.

              A checkbox waiting on every row is a mail client pretending to be
              a player, and revealing one on hover puts a second control in the
              same corner as the drag handle. So the resting list is exactly as
              it was, and the way in is the ⋯ menu -- or ctrl-click, for anyone
              who already reaches for it. Selecting *is* entering; there is no
              mode to remember to leave, only a selection to clear.

              Hand-built rather than an `<input>`: a native checkbox is the one
              control the platform draws its own way, and it looks like it
              wandered in from a settings dialog.
            -->
            <button
                type="button"
                role="checkbox"
                aria-checked={selected}
                aria-label="Select {track.title}"
                class="grid size-4 shrink-0 place-items-center rounded-[5px] border transition-colors {selected
                    ? 'bg-primary border-primary text-primary-foreground'
                    : 'border-border hover:border-foreground/40'}"
                onclick={(e) => {
                    e.stopPropagation();
                    if (e.shiftKey) selection.extendTo(track.id, selectable);
                    else selection.toggle(track.id);
                }}
            >
                {#if selected}
                    <CheckIcon class="size-3" />
                {/if}
            </button>
        {/if}

        {#if reorder?.enabled}
            <!--
              Only while the list can be reordered: under another sort or a
              filter the handle and the number go (refresh S35c), since a
              row's place on screen is not its place in the playlist.

              A note that belongs nowhere else: this list can be reordered at
              all only because `dragDropEnabled` is false in `tauri.conf.json`.

              With it at its default, Tauri puts an OS-level drop target on the
              window to offer file-drop events, and on WebView2 that target
              swallows the webview's own drag events. Measured: `dragstart`
              fires and then `dragenter`, `dragover` and `drop` never do -- not
              on the row, not on `window` -- and the drag ends refused. Nothing
              in JavaScript can fix that, and no drag-and-drop library can
              either, because they all ride the same events. The app does not
              use file-drop, so the trade costs nothing.
            -->
            <!--
              The drag starts here, not on the row.

              Most of a row is a `<button>` -- the whole title block is the play
              control -- and a drag gesture beginning inside a form control does
              not start the draggable ancestor's drag. It is refused instead,
              which is the prohibited cursor with no `drop` ever firing. Since
              that is exactly where anyone would grab a song, dragging the row
              looked broken while nothing was wrong with the handlers.

              A dedicated handle is the conventional answer and the robust one:
              it is never inside a control, and it says where to grab.
            -->
            <span class="-ml-1.5 grid w-6 shrink-0 place-items-center">
                {#if number !== undefined}
                    <span
                        class="text-muted-foreground pointer-events-none col-start-1 row-start-1 text-xs tabular-nums transition-opacity group-hover/row:opacity-0 group-has-[:focus-visible]/row:opacity-0"
                        aria-hidden="true"
                    >
                        {number}
                    </span>
                {/if}
                <span
                    role="application"
                    aria-label="Reorder {track.title}"
                    title="Drag to reorder (Alt+Up, Alt+Down)"
                    draggable="true"
                    class="col-start-1 row-start-1 grid h-8 w-6 cursor-grab place-items-center transition-opacity {number ===
                    undefined
                        ? 'opacity-40 group-hover/row:opacity-80'
                        : 'opacity-0 group-hover/row:opacity-100 group-has-[:focus-visible]/row:opacity-100'}"
                    ondragstart={(e) => {
                        if (!reorder?.enabled) return;
                        e.dataTransfer?.setData("text/plain", "row");
                        if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
                        // The whole row as the preview, rather than a lone grip.
                        if (e.dataTransfer && rowElement) {
                            e.dataTransfer.setDragImage(rowElement, 24, 20);
                        }
                        reorder.onStart();
                    }}
                    ondragend={() => {
                        stopAutoScroll();
                        reorder?.onEnd();
                    }}
                >
                    <GripVerticalIcon class="text-muted-foreground size-4" />
                </span>
            </span>
        {/if}

        <!--
              The whole title block is the play control. A real button, so it
              is reachable by keyboard and announces itself, rather than a
              click handler on the row that a screen reader never finds.
            -->
            <button
                type="button"
                class="flex min-w-0 flex-1 items-center gap-3 py-3 text-left focus-visible:outline-none"
                aria-label={isPlaying ? `Pause ${track.title}` : `Play ${track.title}`}
                onclick={(e) => {
                    // Modifiers select; a plain click still plays.
                    if (!pick(e)) play();
                }}
            >
                <span class="relative shrink-0">
                    <CoverArt
                        seed={coverSeed(track)}
                        coverKey={track.coverKey}
                        src={track.remoteThumbnailUrl}
                        class="size-10"
                        glyph={false}
                    />

                    {#if isCurrent}
                        <span
                            class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white"
                            aria-hidden="true"
                        >
                            <PlayingBars animate={isPlaying} accent={adaptive.accents} />
                        </span>
                    {:else}
                        <span
                            class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white opacity-0 transition-opacity group-hover/row:opacity-100 group-has-[:focus-visible]/row:opacity-100"
                            aria-hidden="true"
                        >
                            <PlayIcon class="size-4 fill-current" />
                        </span>
                    {/if}
                </span>

                <span class="flex min-w-0 flex-1 flex-col gap-[3px]">
                    <span
                        class="truncate text-[13px] leading-tight {isCurrent
                            ? 'font-medium'
                            : ''}"
                        title={track.title}
                    >
                        {track.title}
                    </span>
                    <!-- Always present, even when there is no artist. A row
                         that sometimes has one line and sometimes two makes
                         the titles above them stop lining up. -->
                    <span
                        class="text-muted-foreground flex items-center gap-1.5 text-[11px] leading-tight"
                    >
                        <ArtistLink
                            trackId={track.id}
                            artist={track.artist}
                            source={track.source}
                        />
                        <SourceBadge
                            source={track.source}
                            state={track.state}
                            durationSecs={track.durationSecs}
                            cached={cacheStore.isCached(track.id)}
                        />
                        <!--
                          Only while levelling is on. Measured-or-not is a fact
                          about every row, but it only *means* anything when
                          something is using it, and a badge on a thousand rows
                          that changes nothing is noise.
                        -->
                        {#if player.normalize}
                            {#if loudnessStore.isMeasuring(track.id)}
                                <LoaderIcon
                                    class="size-3 shrink-0 animate-spin"
                                    aria-label="Measuring loudness"
                                />
                            {:else if loudnessStore.isMeasured(track.id)}
                                <CheckIcon
                                    class="size-3 shrink-0 text-emerald-500"
                                    aria-label="Loudness measured"
                                />
                            {:else}
                                <span
                                    class="text-muted-foreground/50 shrink-0 text-[10px]"
                                    title="Not measured yet — plays as mastered"
                                >
                                    ·
                                </span>
                            {/if}
                        {/if}
                    </span>
                </span>
            </button>

            {#if showTags && tags.length > 0}
                <div class="hidden shrink-0 items-center gap-1 sm:flex">
                    {#each shownTags as tag (tag.id)}
                        <TagChip id={tag.id} name={tag.name} color={tag.color} look="dot" />
                    {/each}
                    {#if hiddenTags.length > 0}
                        <span
                            class="text-muted-foreground text-[11px]"
                            title={hiddenTags.map((t) => t.name).join(", ")}
                        >
                            +{hiddenTags.length}
                        </span>
                    {/if}
                </div>
            {/if}

            <!-- One 7rem column, so the values line up down the list. -->
            {#if detail}
                <span
                    class="text-muted-foreground ml-3 w-28 shrink-0 truncate text-right text-xs tabular-nums"
                    title={detail.title}
                >
                    {detail.text}
                </span>
            {/if}

            <!--
              One slot, two things.

              The duration belongs at the *end* of the row: it is the last
              thing the eye reads, and a menu button parked to its right left
              it stranded in the middle of nowhere. So they share a fixed slot
              -- duration at rest, menu over it on hover -- and nothing moves
              when the pointer arrives, which is the whole point of pinning the
              width.
            -->
            <span class="{detail ? 'ml-2' : 'ml-8'} grid h-8 w-12 shrink-0 items-center justify-items-end">
                <!--
                  Both children share one grid cell, so they sit exactly on top
                  of each other and neither can push the other around.

                  The duration's right padding is the same 8px as the menu button's
                  own padding around its 16px glyph, which is what makes the number
                  at rest and the dots on hover end on the same vertical line
                  rather than a few pixels apart.
                -->
                <span
                    class="text-muted-foreground col-start-1 row-start-1 pr-2 text-right text-xs tabular-nums transition-opacity group-hover/row:opacity-0 {menuOpen
                        ? 'opacity-0'
                        : ''}"
                >
                    {formatDuration(track.durationSecs)}
                </span>

                <span class="col-start-1 row-start-1">
                    <TrackMenu
                        bind:open={menuOpen}
                        resolveTrackId={async () => track.id}
                        label="More actions for {track.title}"
                        {track}
                        {extra}
                        onSelectTrack={selectable
                            ? () => selection.toggle(track.id)
                            : undefined}
                        onEdit={startEdit}
                        onTag={startTagging}
                        onLibraryChange={refreshLists}
                        trigger="opacity-0 transition-opacity group-hover/row:opacity-100 focus-visible:opacity-100 data-open:opacity-100"
                    />
                </span>
            </span>
    </div>

    {#if tagging}
        <!-- Sits under the row rather than replacing part of it, so nothing
             the user was reading moves while they type. -->
        <div class="flex flex-wrap items-center gap-2 px-3 pb-2 pl-16">
            <Input
                bind:ref={tagInput}
                bind:value={newTag}
                placeholder="Tag name, then Enter"
                class="h-7 w-48 text-xs"
                aria-label="New tag for {track.title}"
                onblur={() => {
                    if (newTag.trim() === "") tagging = false;
                }}
                onkeydown={(e) => {
                    if (e.key === "Enter") commitTag();
                    if (e.key === "Escape") {
                        tagging = false;
                        newTag = "";
                    }
                }}
            />
            {#each tags as tag (tag.id)}
                <TagChip
                    id={tag.id}
                    name={tag.name}
                    color={tag.color}
                    look="dot"
                    onremove={() => tagStore.remove(track.id, tag.id)}
                />
            {/each}
        </div>
    {/if}
</div>
