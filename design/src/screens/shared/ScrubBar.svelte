<script lang="ts">
	/**
	 * A draggable bar for seeking and volume, after the app's `scrub-bar.svelte`
	 * (without the waveform and A-B loop): 4px at rest, thicker under the
	 * pointer, and a handle that only shows while it is useful.
	 */
	interface Props {
		value: number;
		max: number;
		/** Fired continuously while dragging. */
		onScrub: (value: number) => void;
		/** Fired once, on release. Defaults to `onScrub`. */
		onCommit?: (value: number) => void;
		label: string;
		/** Lighter track and handle, for a short bar (volume). */
		compact?: boolean;
		/** Width classes; the caller owns them. */
		class?: string;
		/** The played part's colour (a CSS colour), over the default greys; the desktop's adaptive colour (S45b). */
		fill?: string;
	}

	let { value, max, onScrub, onCommit, label, compact = false, class: className = "w-full", fill }: Props = $props();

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
		(onCommit ?? onScrub)(valueAt(event.clientX));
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
		(onCommit ?? onScrub)(Math.min(Math.max(next, 0), max));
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
	class="group/scrub relative flex h-4 cursor-pointer touch-none items-center focus-visible:outline-none {className}"
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerenter={() => (hovering = true)}
	onpointerleave={() => (hovering = false)}
	onkeydown={key}
>
	<div
		class="relative w-full overflow-hidden rounded-full bg-muted transition-[height] duration-control ease-standard {active
			? compact
				? 'h-1'
				: 'h-1.5'
			: compact
				? 'h-[3px]'
				: 'h-1'}"
	>
		<div
			class="h-full rounded-full {active ? 'bg-primary' : 'bg-foreground/55'} {dragging
				? ''
				: 'transition-[width,background-color] duration-control ease-standard'}"
			style:width="{fraction * 100}%"
			style:background-color={fill}
		></div>
	</div>

	<div
		class="pointer-events-none absolute rounded-full bg-foreground shadow-sm transition-opacity duration-control ease-standard group-focus-visible/scrub:opacity-100 {compact
			? 'size-2.5'
			: 'size-3'} {active ? 'opacity-100' : 'opacity-0'}"
		style:left="calc({fraction * 100}% - {compact ? 5 : 6}px)"
	></div>
</div>
