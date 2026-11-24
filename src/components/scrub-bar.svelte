<script lang="ts">
    import { cn } from "$lib/utils";

    /**
     * A draggable bar, used for both seeking and volume.
     *
     * Hand-rolled rather than the shadcn slider because both uses want the same
     * two behaviours that a generic slider does not give: a *live* value during
     * the drag that is distinct from the committed one (seeking must not fire a
     * hundred times on the way past), and a track that is 4px at rest and
     * thickens under the pointer, so the bar reads as a progress indicator
     * first and a control second.
     */
    interface Props {
        value: number;
        max: number;
        /** Fired continuously while dragging. Cheap operations only. */
        onScrub: (value: number) => void;
        /** Fired once, on release. This is the one that costs something. */
        onCommit?: (value: number) => void;
        disabled?: boolean;
        label: string;
        /** Larger keyboard steps for a seek bar than for volume. */
        step?: number;
        /** Announced instead of the raw number, e.g. "1:23 of 4:05". */
        valueText?: string;
        /**
         * Lighter furniture, for a short bar.
         *
         * The track and the handle are fixed sizes, so the same 12px dot that
         * disappears on a 500px seek bar covers an eighth of an 80px volume
         * one — which is why the two read as different weights while being
         * literally the same component. Shrinking them in proportion is what
         * makes them look like a set, and it is also honest about rank: the
         * seek bar is the transport, volume is a thing you set once.
         *
         * The hit area does not shrink with it. That stays 16px tall either
         * way, because a control being visually quiet is not a reason to make
         * it harder to grab.
         */
        compact?: boolean;
        /**
         * Keep a smaller handle on the bar at rest, so the seek bar reads as
         * something to grab before the pointer finds it. The player bar's seek
         * sets it; volume, a thing you set once, does not.
         */
        handleAtRest?: boolean;
        /** An A-B loop to mark out, as fractions of `max`. */
        loop?: [number, number] | null;
        /** A half-built loop: A is marked, B is not. */
        loopPending?: number | null;
        /** The played part's colour (a CSS colour) over the default greys: the adaptive colour. */
        fill?: string;
        /** The empty part's colour (a CSS colour) over `bg-muted`: the player bar's, over its rhythm columns. */
        track?: string;
        class?: string;
    }

    let {
        value,
        max,
        onScrub,
        onCommit,
        disabled = false,
        label,
        step = 1,
        valueText,
        compact = false,
        handleAtRest = false,
        loop = null,
        loopPending = null,
        fill,
        track: trackColour,
        class: className = "",
    }: Props = $props();

    const loopFrom = $derived(loop && max > 0 ? (loop[0] / max) * 100 : null);
    const loopTo = $derived(loop && max > 0 ? (loop[1] / max) * 100 : null);
    const loopMark = $derived(
        loopPending !== null && max > 0 ? (loopPending / max) * 100 : null,
    );

    let track = $state<HTMLDivElement | null>(null);
    let dragging = $state(false);
    let hovering = $state(false);

    const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));
    /** The thumb and the thicker track share one trigger. */
    const active = $derived(!disabled && (hovering || dragging));

    function valueAt(clientX: number) {
        if (!track) return 0;
        const rect = track.getBoundingClientRect();
        if (rect.width === 0) return 0;
        const ratio = (clientX - rect.left) / rect.width;
        return Math.min(Math.max(ratio, 0), 1) * max;
    }

    function down(event: PointerEvent) {
        if (disabled) return;
        track?.setPointerCapture(event.pointerId);
        dragging = true;
        onScrub(valueAt(event.clientX));
        event.preventDefault();
    }

    function move(event: PointerEvent) {
        if (!dragging) return;
        onScrub(valueAt(event.clientX));
    }

    function up(event: PointerEvent) {
        if (!dragging) return;
        track?.releasePointerCapture(event.pointerId);
        dragging = false;
        // Committing from the event rather than from `value` avoids landing on
        // a stale prop if the parent has not re-rendered since the last move.
        (onCommit ?? onScrub)(valueAt(event.clientX));
    }

    function key(event: KeyboardEvent) {
        if (disabled) return;

        const big = event.shiftKey ? 4 : 1;
        let next: number | null = null;

        if (event.key === "ArrowLeft" || event.key === "ArrowDown") {
            next = value - step * big;
        } else if (event.key === "ArrowRight" || event.key === "ArrowUp") {
            next = value + step * big;
        } else if (event.key === "Home") {
            next = 0;
        } else if (event.key === "End") {
            next = max;
        }

        if (next === null) return;
        event.preventDefault();

        const clamped = Math.min(Math.max(next, 0), max);
        onScrub(clamped);
        (onCommit ?? onScrub)(clamped);
    }
</script>

<!--
  `cn`, not string concatenation.

  The root sets `w-full`, which is right for the seek bar and wrong for anything
  the caller sizes. Appending `w-20` to that leaves *both* on the element, and
  two single-class rules of equal specificity are settled by their order in the
  stylesheet — where Tailwind emits `w-full` last. So the caller's width lost
  silently: the volume slider was the full width of its column, and editing that
  number changed nothing at all. `cn` drops the conflicting utility rather than
  trusting stylesheet order. Same for `cursor-default` over `cursor-pointer`.
-->
<div
    bind:this={track}
    role="slider"
    tabindex={disabled ? -1 : 0}
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={valueText}
    aria-disabled={disabled}
    class={cn(
        "group/scrub relative flex h-4 w-full cursor-pointer touch-none items-center focus-visible:outline-none",
        disabled && "cursor-default opacity-50",
        className,
    )}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onpointerenter={() => (hovering = true)}
    onpointerleave={() => (hovering = false)}
    onkeydown={key}
>
    <div
        class="bg-muted relative w-full overflow-hidden rounded-full transition-[height] duration-100 {active
            ? compact
                ? 'h-1'
                : 'h-1.5'
            : compact
              ? 'h-[3px]'
              : 'h-1'}"
        style:background-color={trackColour}
    >
        <div
            class="h-full rounded-full {active ? 'bg-primary' : 'bg-foreground/55'} {dragging
                ? ''
                : 'transition-[width,background-color] duration-100'}"
            style="width: {fraction * 100}%"
            style:background-color={fill}
        ></div>
    </div>

    <!--
      The loop, marked on the bar it applies to.

      A loop the user cannot see the ends of is one they have to discover by
      listening, and the whole gesture is "press at the start, press at the
      end" — so the marks are the feedback that the presses landed.
    -->
    {#if loopFrom !== null && loopTo !== null}
        <div
            class="bg-primary/20 border-primary/70 pointer-events-none absolute inset-y-0 border-x"
            style="left: {loopFrom}%; width: {Math.max(loopTo - loopFrom, 0.4)}%"
        ></div>
    {:else if loopMark !== null}
        <div
            class="bg-primary pointer-events-none absolute inset-y-0 w-[2px]"
            style="left: {loopMark}%"
        ></div>
    {/if}

    {#if handleAtRest}
        <!-- 10px at rest, 12px while hovered, focused or dragged; centred on
             its point, so the size can change without moving it. -->
        <div
            class="bg-foreground pointer-events-none absolute -translate-x-1/2 rounded-full shadow-sm transition-[width,height] duration-control ease-standard group-focus-visible/scrub:size-3 motion-reduce:transition-none {active
                ? 'size-3'
                : 'size-2.5'}"
            style="left: {fraction * 100}%"
        ></div>
    {:else}
        <!-- The handle only exists while it is useful. A permanent dot on a 1px
             track is the single easiest way to make a player look cluttered. -->
        <div
            class="bg-foreground pointer-events-none absolute rounded-full shadow-sm transition-opacity duration-100 {compact
                ? 'size-2.5'
                : 'size-3'} {active ? 'opacity-100' : 'opacity-0'} group-focus-visible/scrub:opacity-100"
            style="left: calc({fraction * 100}% - {compact ? 5 : 6}px)"
        ></div>
    {/if}
</div>
