<script lang="ts">
    import CoverArt from "$components/cover-art.svelte";
    import PlayIcon from "@lucide/svelte/icons/play";
    import ShuffleIcon from "@lucide/svelte/icons/shuffle";
    import type { Snippet } from "svelte";
    import { shellBand } from "$components/page-shell.svelte";

    /**
     * The head of a track list.
     *
     * Lifted from the demo, which puts `Play / Shuffle / 56 songs` in a single
     * row above the list. It is the best thing in that design: the two actions
     * anyone actually wants are one click away without touching a row, and the
     * count sits with them instead of being tucked into a heading.
     *
     * The block above it is the upgrade. The demo's list views open straight
     * onto a toolbar with no name and no artwork, so a 56-track playlist does
     * not say which playlist it is -- and a two-track one reads as broken
     * rather than as small. Giving the list an identity fixes both, and costs
     * nothing but the space it fills with something worth reading.
     *
     * Inside a `PageShell` the identity block stays here, in the shell's
     * title block, and the action row and the toolbar go to the shell
     * (`shellBand`), which pins them as the page's toolbar (refresh S41): the
     * row docks in the title bar or sticks under it, the toolbar rides under
     * the row, and once the meta line has scrolled out the title and meta
     * fade into the row's free space as the docked name. Play and Shuffle
     * take the shared toolbar look (refresh S34: Filled, 28px, 8px corners),
     * read from the frame's custom properties.
     */
    interface Props {
        /** "Playlist", "Recently played" — what kind of thing this is. */
        eyebrow?: string;
        title: string;
        /** Text the generated artwork derives from. Omit for no artwork. */
        cover?: string | null;
        /** A real image, when the user chose one. Falls back to generated. */
        coverKey?: string | null;
        /** A remote picture, for an artist whose avatar is not stored. */
        coverSrc?: string | null;
        /**
         * Draws the head as a person rather than as a collection.
         *
         * A round, larger picture, because that is what a circle means
         * everywhere else in this app and in every other music player: a
         * collection is a square, a person is not. A playlist that fills
         * itself from one artist *is* that artist's page, and looking like a
         * different kind of thing than the provider's page for the same person
         * is the confusion worth avoiding.
         */
        artist?: boolean;
        /** "56 songs", "3h 12m", "12 offline" — joined with separators. */
        meta?: (string | null)[];
        onPlay?: () => void;
        onShuffle?: () => void;
        /** Both actions are meaningless on an empty list. */
        empty?: boolean;
        /** Sits before the title: a back button, when a view has depth. */
        leading?: Snippet;
        /** Right-aligned controls on the action row. */
        actions?: Snippet;
        /** Search boxes and filters, below the action row. */
        toolbar?: Snippet;
    }

    let {
        eyebrow,
        title,
        cover = null,
        coverKey = null,
        coverSrc = null,
        artist = false,
        meta = [],
        onPlay,
        onShuffle,
        empty = false,
        leading,
        actions,
        toolbar,
    }: Props = $props();

    const parts = $derived(meta.filter((m): m is string => !!m));

    /** Inside a shell, the row and toolbar are pinned by it rather than drawn here. */
    const band = shellBand();
    let metaLine = $state<HTMLElement | null>(null);
    let titleLine = $state<HTMLElement | null>(null);

    $effect(() => {
        if (!band) return;
        band.row = actionRow;
        band.strip = toolbar ?? null;
        band.docked = { name: title, meta: parts.join(" · ") };
        band.watch = metaLine ?? titleLine;
        return () => {
            band.row = null;
            band.strip = null;
            band.docked = null;
            band.watch = null;
        };
    });

    /**
     * The bright control. One per screen, on the action everyone came for. The
     * toolbar's size and corners (S34), the theme's primary (L53).
     */
    const solid =
        "h-(--lib-control) rounded-(--lib-radius) bg-(--lib-primary) px-(--lib-pad) text-(--lib-primary-fg) inline-flex shrink-0 items-center gap-2 text-[13px] font-medium transition-opacity hover:opacity-90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
</script>

{#snippet spacer()}
    <div class="flex-1"></div>
{/snippet}

<!-- Play, Shuffle, then the free space the shell hands it, then the view's actions. -->
{#snippet actionRow(free: Snippet)}
    {#if onPlay}
        <button type="button" class={solid} disabled={empty} onclick={onPlay}>
            <PlayIcon class="size-4 fill-current" />
            Play
        </button>
    {/if}
    {#if onShuffle}
        <button type="button" class="page-button disabled:opacity-40" disabled={empty} aria-label="Shuffle" onclick={onShuffle}>
            <ShuffleIcon class="size-4" />
            <span class="label">Shuffle</span>
        </button>
    {/if}

    {@render free()}

    {#if actions}
        <div class="flex shrink-0 items-center gap-2">{@render actions()}</div>
    {/if}
{/snippet}

<div class="flex flex-col gap-4">
    <div class="flex items-end gap-4">
        {#if leading}
            <div class="flex shrink-0 items-center self-center">
                {@render leading()}
            </div>
        {/if}

        {#if cover !== null}
            <CoverArt
                seed={cover}
                {coverKey}
                src={coverSrc}
                class={artist
                    ? "size-28 rounded-full shadow-sm sm:size-32"
                    : "size-[104px] rounded-xl"}
                glyph={false}
            />
        {/if}

        <div class="flex min-w-0 flex-1 flex-col gap-1">
            {#if eyebrow}
                <span
                    class="text-muted-foreground text-[11px] font-semibold tracking-[0.08em] uppercase"
                >
                    {eyebrow}
                </span>
            {/if}

            <!-- Big and tight. The demo's headings are the only large type on
                 screen, which is what lets everything else stay quiet. -->
            <h1
                class="truncate text-[28px] leading-[1.15] font-bold tracking-[-0.02em]"
                {title}
                bind:this={titleLine}
            >
                {title}
            </h1>

            {#if parts.length > 0}
                <p class="text-muted-foreground truncate text-[13px]" bind:this={metaLine}>
                    {parts.join(" · ")}
                </p>
            {/if}
        </div>
    </div>

    {#if !band}
        <div class="flex flex-wrap items-center gap-2">
            {@render actionRow(spacer)}
        </div>

        {#if toolbar}
            <div class="flex flex-col gap-2">{@render toolbar()}</div>
        {/if}
    {/if}
</div>

