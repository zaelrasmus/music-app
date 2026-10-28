<script lang="ts">
	import type { Geometry } from "./devices";

	/*
	 * Android status bar, looks only: clock left, signal, Wi-Fi and battery
	 * right. Transparent over the content when edge-to-edge, else an opaque
	 * strip. The clock is fixed so screenshots stay comparable.
	 */
	let {
		geo,
		light,
		background,
	}: {
		geo: Geometry;
		/** Light icons (for dark content) or dark icons. */
		light: boolean;
		background: string;
	} = $props();

	// Landscape: the bar spans up to the three-button bar and the clock clears the cutout.
	const inset = $derived(
		geo.landscape ? { left: geo.bars.left + 14, right: 14 } : { left: 24, right: 22 },
	);
</script>

<div
	class="status"
	class:light
	style:height="{geo.bars.top}px"
	style:right="{geo.bars.right}px"
	style:padding-left="{inset.left}px"
	style:padding-right="{inset.right}px"
	style:background
	aria-hidden="true"
>
	<span class="clock">12:30</span>
	<span class="icons">
		<svg viewBox="0 0 16 16" width="15" height="15">
			<path d="M14.5 1.5v13h-13z" />
		</svg>
		<svg viewBox="0 0 16 16" width="16" height="16">
			<path d="M8 14.2.6 5.4a11.4 11.4 0 0 1 14.8 0z" />
		</svg>
		<svg viewBox="0 0 16 16" width="15" height="15">
			<rect class="empty" x="4" y="2.5" width="8" height="12.5" rx="1.6" />
			<rect x="6" y="1" width="4" height="2" rx="0.6" />
			<path d="M4 6h8v7.4a1.6 1.6 0 0 1-1.6 1.6H5.6A1.6 1.6 0 0 1 4 13.4z" />
		</svg>
	</span>
</div>

<style>
	.status {
		position: absolute;
		top: 0;
		left: 0;
		z-index: 1;
		display: flex;
		align-items: center;
		justify-content: space-between;
		color: rgb(0 0 0 / 0.86);
		font-family: Roboto, "Segoe UI", system-ui, sans-serif;
		font-size: 14px;
		font-weight: 500;
		letter-spacing: 0.01em;
		pointer-events: none;
	}

	.status.light {
		color: #fff;
	}

	.clock {
		font-variant-numeric: tabular-nums;
	}

	.icons {
		display: inline-flex;
		align-items: center;
		gap: 5px;
	}

	svg {
		display: block;
		fill: currentColor;
	}

	.empty {
		opacity: 0.35;
	}
</style>
