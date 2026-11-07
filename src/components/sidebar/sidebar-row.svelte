<script lang="ts">
    import type { Snippet } from "svelte";

    /**
     * One sidebar row, the same anatomy in every mode: a 40px slot whose
     * centre sits 30px from the window edge (the 60px rail's centre), then the
     * label. The content is held at its expanded width, so collapsing narrows
     * the row to its slot and clips the label instead of reflowing it.
     *
     * Ported from the design lab (`design/src/screens/desktop/sidebar/SidebarRow.svelte`)
     * without its rhythm backdrop: the visualizer feed has one listener at a
     * time, and the player bar holds it.
     */
    let {
        label,
        current = false,
        fill = true,
        engaged = false,
        height = 40,
        rail,
        contentWidth,
        widthMs,
        labelOpacity,
        labelMs,
        onclick,
        ontip,
        onhover,
        onkeydown,
        popup,
        keyshortcuts,
        element = $bindable(null),
        lead,
        children,
    }: {
        /** Accessible name; also the rail's tooltip. */
        label: string;
        /** The open destination. */
        current?: boolean;
        /** Current rows are filled; quiet rows (playlists) only brighten their text. */
        fill?: boolean;
        /** Looks hovered while something it opened is showing (its flyout). */
        engaged?: boolean;
        height?: number;
        rail: boolean;
        /** The row's width when expanded, kept while it collapses. */
        contentWidth: number;
        widthMs: number;
        labelOpacity: number;
        labelMs: number;
        onclick: () => void;
        /** The row asks for the rail tooltip (`null` hides it). */
        ontip: (row: HTMLElement | null, label: string) => void;
        /** The pointer entered (`true`) or left the row. */
        onhover?: (inside: boolean) => void;
        onkeydown?: (event: KeyboardEvent) => void;
        /** For a row whose activation opens a dialog: whether it is open. */
        popup?: { open: boolean };
        /** `aria-keyshortcuts`, for a dialog opened by a key rather than activation. */
        keyshortcuts?: string;
        element?: HTMLButtonElement | null;
        /** The 40px slot: an icon or a cover. */
        lead: Snippet;
        children: Snippet;
    } = $props();
</script>

<button
    bind:this={element}
    type="button"
    class="relative isolate flex shrink-0 items-center overflow-hidden rounded-lg text-left {current && fill
        ? 'bg-foreground/[0.09] text-foreground'
        : current || engaged
          ? 'text-foreground hover:bg-foreground/[0.05]'
          : 'text-muted-foreground hover:bg-foreground/[0.05] hover:text-foreground'} {engaged && !(current && fill)
        ? 'bg-foreground/[0.05]'
        : ''}"
    style:width={rail ? "40px" : "100%"}
    style:height="{height}px"
    style:transition="width {widthMs}ms var(--ease-standard), background-color var(--transition-duration-quick) var(--ease-standard), color var(--transition-duration-quick) var(--ease-standard)"
    aria-label={label}
    aria-current={current ? "page" : undefined}
    aria-haspopup={popup ? "dialog" : undefined}
    aria-expanded={popup?.open}
    aria-keyshortcuts={keyshortcuts}
    {onclick}
    {onkeydown}
    onpointerenter={(event) => {
        // Hover first, so a row that is about to open a flyout can hold its tooltip back.
        onhover?.(true);
        ontip(event.currentTarget, label);
    }}
    onpointerleave={() => {
        onhover?.(false);
        ontip(null, label);
    }}
    onfocus={(event) => ontip(event.currentTarget, label)}
    onblur={() => ontip(null, label)}
>
    <span class="flex h-full shrink-0 items-center" style:width="{contentWidth}px">
        <span class="grid h-full w-10 shrink-0 place-items-center">{@render lead()}</span>
        <span
            class="flex min-w-0 flex-1 items-center gap-2 pr-2.5"
            style:opacity={labelOpacity}
            style:transition="opacity {labelMs}ms var(--ease-standard)"
        >
            {@render children()}
        </span>
    </span>
</button>
