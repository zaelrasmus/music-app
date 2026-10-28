<script lang="ts">
	/**
	 * A Material-style slider for the full player's seek and volume bars:
	 * filled track up to an always-visible thumb. Fires `onChange` while
	 * dragging; the fake player has no cost to seeking, so there is no
	 * separate commit.
	 */
	interface Props {
		value: number;
		max: number;
		onChange: (value: number) => void;
		label: string;
		class?: string;
	}

	let { value, max, onChange, label, class: className = "w-full" }: Props = $props();

	let bar = $state<HTMLDivElement | null>(null);
	let dragging = $state(false);

	const fraction = $derived(max <= 0 ? 0 : Math.min(Math.max(value / max, 0), 1));

	function valueAt(clientX: number) {
		if (!bar) return 0;
		const rect = bar.getBoundingClientRect();
		if (rect.width === 0) return 0;
		return Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1) * max;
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
	class="relative flex h-11 touch-none items-center {className}"
	onpointerdown={(e) => {
		bar?.setPointerCapture(e.pointerId);
		dragging = true;
		onChange(valueAt(e.clientX));
	}}
	onpointermove={(e) => {
		if (dragging) onChange(valueAt(e.clientX));
	}}
	onpointerup={(e) => {
		bar?.releasePointerCapture(e.pointerId);
		dragging = false;
	}}
	onpointercancel={() => (dragging = false)}
	onkeydown={(e) => {
		if (e.key === "ArrowLeft") onChange(Math.max(value - max / 20, 0));
		if (e.key === "ArrowRight") onChange(Math.min(value + max / 20, max));
	}}
>
	<div class="h-1 w-full overflow-hidden rounded-full bg-muted">
		<div class="h-full bg-primary" style:width="{fraction * 100}%"></div>
	</div>
	<div
		class="pointer-events-none absolute size-5 rounded-full bg-primary shadow-sm transition-transform duration-control ease-standard {dragging
			? 'scale-110'
			: ''}"
		style:left="calc({fraction * 100}% - 10px)"
	></div>
</div>
