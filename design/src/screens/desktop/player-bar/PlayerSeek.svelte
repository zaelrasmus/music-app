<script lang="ts">
	/**
	 * The Refined controls' seek (S19): the shared `ScrubBar` with its handle
	 * visible at rest, so the bar reads as something to grab before the pointer
	 * finds it. `ScrubBar` stays as it is for the other screens; pointer and
	 * keys are copied from it, as `EdgeSeek` does.
	 *
	 * 4px at rest, 6px under the pointer; the handle 10px at rest, 12px while
	 * hovered, focused or dragged. No movement with reduced motion.
	 */
	interface Props {
		value: number;
		max: number;
		onScrub: (value: number) => void;
		label: string;
		/** The played part's colour (a CSS colour), over the default greys: the adaptive colour (S45b). */
		fill?: string;
	}

	let { value, max, onScrub, label, fill }: Props = $props();

	let bar = $state<HTMLDivElement | null>(null);
	let dragging = $state(false);
	let hovering = $state(false);

	const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));
	const active = $derived(hovering || dragging);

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
	class="group/seek relative flex h-4 w-full min-w-0 cursor-pointer touch-none items-center focus-visible:outline-none"
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerenter={() => (hovering = true)}
	onpointerleave={() => (hovering = false)}
	onkeydown={key}
>
	<div
		class="relative w-full overflow-hidden rounded-full bg-muted transition-[height] duration-control ease-standard motion-reduce:transition-none {active
			? 'h-1.5'
			: 'h-1'}"
	>
		<div
			class="h-full rounded-full {active ? 'bg-primary' : 'bg-foreground/55'} {dragging
				? ''
				: 'transition-[width,background-color] duration-control ease-standard motion-reduce:transition-none'}"
			style:width="{fraction * 100}%"
			style:background-color={fill}
		></div>
	</div>

	<!-- Centred on its point, so the size can change without moving it. -->
	<div
		class="pointer-events-none absolute -translate-x-1/2 rounded-full bg-foreground shadow-sm transition-[width,height] duration-control ease-standard group-focus-visible/seek:size-3 motion-reduce:transition-none {active
			? 'size-3'
			: 'size-2.5'}"
		style:left="{fraction * 100}%"
	></div>
</div>
