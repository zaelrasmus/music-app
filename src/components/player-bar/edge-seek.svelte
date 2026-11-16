<script lang="ts">
    /**
     * Edge's seek: a line along the player bar's whole top edge, standing in
     * for the hairline. `ScrubBar` is a rounded 4px bar meant to sit between
     * times; this one is square-ended (it runs into the window's sides), 2px
     * at rest so it reads as the old line, and thickens to 4px under the
     * pointer. The unplayed part keeps the hairline's colour, so the bar never
     * gains a second line. A small handle stays on the line at rest, so it
     * reads as something to grab.
     *
     * Pointer, keys, the live value while dragging and the A-B loop marks
     * follow `ScrubBar`. The hit area hangs below the line, inside the bar, so
     * it never steals clicks from the view above.
     */
    interface Props {
        value: number;
        max: number;
        /** Fired continuously while dragging. Cheap operations only. */
        onScrub: (value: number) => void;
        /** Fired once, on release. */
        onCommit: (value: number) => void;
        disabled?: boolean;
        label: string;
        step?: number;
        valueText?: string;
        /** An A-B loop to mark out, in the units of `max`. */
        loop?: [number, number] | null;
        /** A half-built loop: A is marked, B is not. */
        loopPending?: number | null;
        /** The played part's colour (a CSS colour) over the default greys: the adaptive colour. */
        fill?: string;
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
        loop = null,
        loopPending = null,
        fill,
    }: Props = $props();

    let bar = $state<HTMLDivElement | null>(null);
    let dragging = $state(false);
    let hovering = $state(false);

    const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));
    const active = $derived(!disabled && (hovering || dragging));

    const loopFrom = $derived(loop && max > 0 ? (loop[0] / max) * 100 : null);
    const loopTo = $derived(loop && max > 0 ? (loop[1] / max) * 100 : null);
    const loopMark = $derived(
        loopPending !== null && max > 0 ? (loopPending / max) * 100 : null,
    );

    function valueAt(clientX: number) {
        if (!bar) return 0;
        const rect = bar.getBoundingClientRect();
        if (rect.width === 0) return 0;
        return Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1) * max;
    }

    function down(event: PointerEvent) {
        if (disabled) return;
        bar?.setPointerCapture(event.pointerId);
        dragging = true;
        onScrub(valueAt(event.clientX));
        event.preventDefault();
    }

    function move(event: PointerEvent) {
        if (dragging) onScrub(valueAt(event.clientX));
    }

    function up(event: PointerEvent) {
        if (!dragging) return;
        bar?.releasePointerCapture(event.pointerId);
        dragging = false;
        onCommit(valueAt(event.clientX));
    }

    function key(event: KeyboardEvent) {
        if (disabled) return;
        const big = event.shiftKey ? 4 : 1;
        let next: number | null = null;
        if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = value - step * big;
        else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = value + step * big;
        else if (event.key === "Home") next = 0;
        else if (event.key === "End") next = max;
        if (next === null) return;
        event.preventDefault();
        const clamped = Math.min(Math.max(next, 0), max);
        onScrub(clamped);
        onCommit(clamped);
    }
</script>

<div
    bind:this={bar}
    role="slider"
    tabindex={disabled ? -1 : 0}
    aria-label={label}
    aria-valuemin={0}
    aria-valuemax={max}
    aria-valuenow={value}
    aria-valuetext={valueText}
    aria-disabled={disabled}
    class="group/edge absolute inset-x-0 top-0 z-10 h-3 touch-none focus-visible:outline-none {disabled
        ? 'cursor-default'
        : 'cursor-pointer'}"
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
    onpointerenter={() => (hovering = true)}
    onpointerleave={() => (hovering = false)}
    onkeydown={key}
>
    <div
        class="bg-border/60 absolute inset-x-0 top-0 transition-[height] duration-control ease-standard group-focus-visible/edge:h-1 motion-reduce:transition-none {active
            ? 'h-1'
            : 'h-0.5'}"
    >
        <div
            class="h-full {active ? 'bg-primary' : 'bg-foreground/55'} {dragging
                ? ''
                : 'transition-[width,background-color] duration-control ease-standard motion-reduce:transition-none'}"
            style:width="{fraction * 100}%"
            style:background-color={fill}
        ></div>

        {#if loopFrom !== null && loopTo !== null}
            <div
                class="bg-primary/30 border-primary/70 pointer-events-none absolute inset-y-0 border-x"
                style:left="{loopFrom}%"
                style:width="{Math.max(loopTo - loopFrom, 0.4)}%"
            ></div>
        {:else if loopMark !== null}
            <div
                class="bg-primary pointer-events-none absolute -top-0.5 h-2 w-[2px]"
                style:left="{loopMark}%"
            ></div>
        {/if}
    </div>

    <!-- Centred on its point and on the line: 10px on the resting 2px line,
         12px on the thickened one; it may overhang the edge by a few px. -->
    {#if !disabled}
        <div
            class="bg-foreground pointer-events-none absolute -translate-x-1/2 -translate-y-1/2 rounded-full shadow-sm transition-[width,height,top] duration-control ease-standard group-focus-visible/edge:top-0.5 group-focus-visible/edge:size-3 motion-reduce:transition-none {active
                ? 'top-0.5 size-3'
                : 'top-px size-2.5'}"
            style:left="{fraction * 100}%"
        ></div>
    {/if}
</div>
