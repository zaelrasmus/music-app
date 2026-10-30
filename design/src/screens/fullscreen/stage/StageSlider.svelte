<script lang="ts">
	/**
	 * The stage's seek and volume bar. Same behaviour as the shared `ScrubBar`
	 * (drag, click, arrows, Home / End), drawn for a tinted backdrop: a
	 * translucent track instead of the opaque `bg-muted`, a white fill, and
	 * on hover a bubble with the value under the pointer ("2:41" on the seek).
	 */
	interface Props {
		value: number;
		max: number;
		label: string;
		/** Spoken and shown value, e.g. formatTime. */
		format: (value: number) => string;
		onScrub: (value: number) => void;
		onCommit?: (value: number) => void;
		/** Thinner, no bubble (volume). */
		compact?: boolean;
		class?: string;
	}

	let { value, max, label, format, onScrub, onCommit, compact = false, class: className = "w-full" }: Props = $props();

	let bar = $state<HTMLDivElement | null>(null);
	let dragging = $state(false);
	let hoverX = $state<number | null>(null);

	const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));
	const active = $derived(hoverX !== null || dragging);
	const hoverFraction = $derived(hoverX ?? fraction);

	function fractionAt(clientX: number): number {
		if (!bar) return 0;
		const rect = bar.getBoundingClientRect();
		return rect.width === 0 ? 0 : Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1);
	}

	function down(event: PointerEvent) {
		bar?.setPointerCapture(event.pointerId);
		dragging = true;
		onScrub(fractionAt(event.clientX) * max);
		event.preventDefault();
	}

	function move(event: PointerEvent) {
		hoverX = fractionAt(event.clientX);
		if (dragging) onScrub(hoverX * max);
	}

	function up(event: PointerEvent) {
		if (!dragging) return;
		bar?.releasePointerCapture(event.pointerId);
		dragging = false;
		(onCommit ?? onScrub)(fractionAt(event.clientX) * max);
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
	aria-valuetext={format(value)}
	class="group/slider relative flex h-5 cursor-pointer touch-none items-center rounded-full focus-visible:outline-none {className}"
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerleave={() => (hoverX = null)}
	onkeydown={key}
>
	<div
		class="relative w-full overflow-hidden rounded-full bg-foreground/18 transition-[height] duration-control ease-standard group-focus-visible/slider:ring-2 group-focus-visible/slider:ring-ring/70 {active
			? compact
				? 'h-[5px]'
				: 'h-[7px]'
			: compact
				? 'h-[3px]'
				: 'h-[5px]'}"
	>
		{#if !compact && hoverX !== null && !dragging}
			<!-- Where a click would land, a step lighter than the track. -->
			<div class="absolute inset-y-0 left-0 bg-foreground/14" style:width="{hoverX * 100}%"></div>
		{/if}
		<div
			class="relative h-full rounded-full bg-foreground/90 {dragging ? '' : 'transition-[width] duration-control ease-standard'}"
			style:width="{fraction * 100}%"
		></div>
	</div>

	<div
		class="pointer-events-none absolute rounded-full bg-foreground shadow-[0_1px_6px_oklch(0_0_0/0.4)] transition-[opacity,scale] duration-control ease-standard group-focus-visible/slider:scale-100 group-focus-visible/slider:opacity-100 {compact
			? 'size-3'
			: 'size-3.5'} {active ? 'scale-100 opacity-100' : 'scale-50 opacity-0'}"
		style:left="calc({fraction * 100}% - {compact ? 6 : 7}px)"
	></div>

	{#if !compact}
		<div
			class="pointer-events-none absolute -top-8 -translate-x-1/2 rounded-md bg-popover/95 px-1.5 py-0.5 text-[11px] font-medium text-popover-foreground tabular-nums shadow-md transition-opacity duration-quick ease-standard {active
				? 'opacity-100'
				: 'opacity-0'}"
			style:left="{hoverFraction * 100}%"
			aria-hidden="true"
		>
			{format(hoverFraction * max)}
		</div>
	{/if}
</div>
