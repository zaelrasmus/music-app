<script lang="ts">
	/**
	 * Edge's seek: a line along the player bar's whole top edge, standing in
	 * for the hairline. The shared `ScrubBar` is a rounded 4px bar meant to sit
	 * between times; this one is square-ended (it runs into the window's
	 * sides), 2px at rest so it reads as the old line, and thickens to 4px
	 * under the pointer with the same handle. The unplayed part keeps the
	 * hairline's colour, so the bar never gains a second line.
	 *
	 * Pointer and keys follow `ScrubBar`. The hit area hangs below the line,
	 * inside the bar, so it never steals clicks from the view above.
	 *
	 * `handleAtRest` (Refined controls, S19) keeps a smaller handle on the 2px
	 * line at rest, so the line reads as something to grab.
	 */
	interface Props {
		value: number;
		max: number;
		onScrub: (value: number) => void;
		label: string;
		/** The played part's colour (a CSS colour), over the default greys: the adaptive colour (S45b). */
		fill?: string;
		handleAtRest?: boolean;
	}

	let { value, max, onScrub, label, handleAtRest = false, fill }: Props = $props();

	let bar = $state<HTMLDivElement | null>(null);
	let dragging = $state(false);
	let hovering = $state(false);

	const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));
	const active = $derived(hovering || dragging);
	/** Refined at rest: 10px on the 2px line instead of hidden; focus still grows it with the line. */
	const resting = $derived(handleAtRest && !active);

	function valueAt(clientX: number) {
		if (!bar) return 0;
		const rect = bar.getBoundingClientRect();
		if (rect.width === 0) return 0;
		return Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1) * max;
	}

	function down(event: PointerEvent) {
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
		onScrub(valueAt(event.clientX));
	}

	function key(event: KeyboardEvent) {
		const step = (max / 20) * (event.shiftKey ? 4 : 1);
		let next: number | null = null;
		if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = value - step;
		else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = value + step;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = max;
		if (next === null) return;
		event.preventDefault();
		onScrub(Math.min(Math.max(next, 0), max));
	}
</script>

<div
	bind:this={bar}
	role="slider"
	tabindex="0"
	aria-label={label}
	aria-valuemin={0}
	aria-valuemax={max}
	aria-valuenow={value}
	class="group/edge absolute inset-x-0 top-0 z-10 h-3 cursor-pointer touch-none focus-visible:outline-none"
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerenter={() => (hovering = true)}
	onpointerleave={() => (hovering = false)}
	onkeydown={key}
>
	<div
		class="absolute inset-x-0 top-0 bg-border/60 transition-[height] duration-control ease-standard group-focus-visible/edge:h-1 motion-reduce:transition-none {active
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
	</div>

	<!-- Centred on its point and on the thickened line (2px down), or the resting line (1px); it may overhang the edge by a few px. -->
	<div
		class="pointer-events-none absolute -translate-x-1/2 -translate-y-1/2 rounded-full bg-foreground shadow-sm transition-opacity duration-control ease-standard group-focus-visible/edge:opacity-100 motion-reduce:transition-none {resting
			? 'top-px size-2.5 group-focus-visible/edge:top-0.5 group-focus-visible/edge:size-3'
			: 'top-0.5 size-3'} {active || handleAtRest ? 'opacity-100' : 'opacity-0'}"
		style:left="{fraction * 100}%"
	></div>
</div>
