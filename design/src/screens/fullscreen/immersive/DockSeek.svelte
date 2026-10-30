<script lang="ts">
	import { formatTime } from "../../../data/format";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";

	/**
	 * The seek, drawn as a line along the dock's top edge. A hairline at rest
	 * with a soft glow in the cover's colour; under the pointer it thickens,
	 * shows its handle and a bubble with the time under the pointer. Arrow
	 * keys step 5 s (Shift: 15 s), Home and End jump to the ends.
	 */
	let { palette }: { palette: Palette } = $props();

	let bar = $state<HTMLDivElement | null>(null);
	let dragging = $state(false);
	let hovering = $state(false);
	/** 0..1 under the pointer, for the bubble. */
	let hoverAt = $state(0);

	const max = $derived(Math.max(player.durationSecs, 1));
	const fraction = $derived(Math.min(Math.max(player.positionSecs / max, 0), 1));
	const active = $derived(hovering || dragging);

	function at(clientX: number): number {
		if (!bar) return 0;
		const rect = bar.getBoundingClientRect();
		return rect.width === 0 ? 0 : Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1);
	}

	function down(event: PointerEvent) {
		bar?.setPointerCapture(event.pointerId);
		dragging = true;
		player.seek(at(event.clientX) * max);
		event.preventDefault();
	}

	function move(event: PointerEvent) {
		hoverAt = at(event.clientX);
		if (dragging) player.seek(hoverAt * max);
	}

	function up(event: PointerEvent) {
		if (!dragging) return;
		bar?.releasePointerCapture(event.pointerId);
		dragging = false;
	}

	function key(event: KeyboardEvent) {
		const step = event.shiftKey ? 15 : 5;
		let next: number | null = null;
		if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = player.positionSecs - step;
		else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = player.positionSecs + step;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = max;
		if (next === null) return;
		event.preventDefault();
		event.stopPropagation();
		player.seek(next);
	}
</script>

<div
	bind:this={bar}
	role="slider"
	tabindex="0"
	aria-label="Seek"
	aria-valuemin={0}
	aria-valuemax={Math.round(max)}
	aria-valuenow={Math.round(player.positionSecs)}
	aria-valuetext="{formatTime(player.positionSecs)} of {formatTime(player.durationSecs)}"
	class="group/seek absolute inset-x-6 top-0 z-10 h-5 -translate-y-1/2 cursor-pointer touch-none outline-none"
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerenter={() => (hovering = true)}
	onpointerleave={() => (hovering = false)}
	onkeydown={key}
>
	<div
		class="absolute inset-x-0 top-1/2 -translate-y-1/2 overflow-hidden rounded-full bg-foreground/15 transition-[height] duration-control ease-standard group-focus-visible/seek:h-[5px] {active
			? 'h-[5px]'
			: 'h-[2px]'}"
	>
		<div
			class="h-full rounded-full bg-foreground {dragging ? '' : 'transition-[width] duration-control ease-standard'}"
			style:width="{fraction * 100}%"
		></div>
	</div>
	<!-- The glow under the played part: a visual element, so it may use the cover's colour. -->
	<div
		class="pointer-events-none absolute top-1/2 left-0 h-3 -translate-y-1/2 rounded-full blur-md"
		style:width="{fraction * 100}%"
		style:background-image="linear-gradient(to right, transparent, {palette.vividAlpha(0.55)})"
	></div>
	<div
		class="pointer-events-none absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 rounded-full bg-foreground shadow-[0_0_0_4px_rgb(255_255_255/0.12)] transition-opacity duration-control ease-standard group-focus-visible/seek:opacity-100 {active
			? 'opacity-100'
			: 'opacity-0'}"
		style:left="{fraction * 100}%"
	></div>
	{#if hovering}
		<span
			class="pointer-events-none absolute bottom-full mb-1 -translate-x-1/2 rounded-md border border-border bg-popover/95 px-1.5 py-0.5 text-[11px] font-medium text-popover-foreground tabular-nums shadow-lg"
			style:left="{hoverAt * 100}%"
		>
			{formatTime(hoverAt * max)}
		</span>
	{/if}
</div>
