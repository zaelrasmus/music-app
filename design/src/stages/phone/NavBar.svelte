<script lang="ts">
	import type { Geometry, NavStyle } from "./devices";

	/*
	 * Android navigation bar, looks only: the gesture handle, or back / home /
	 * recents. Bottom in portrait; three buttons move to the right edge in
	 * landscape, back nearest the bottom, as on a Pixel.
	 */
	let {
		geo,
		style,
		light,
		background,
	}: {
		geo: Geometry;
		style: NavStyle;
		/** Light icons (for dark content) or dark icons. */
		light: boolean;
		background: string;
	} = $props();

	const side = $derived(geo.navSide);
</script>

<div
	class="nav {side} {style}"
	class:light
	style:height={side === "bottom" ? `${geo.bars.bottom}px` : null}
	style:width={side === "right" ? `${geo.bars.right}px` : null}
	style:background
	aria-hidden="true"
>
	{#if style === "gesture"}
		<span class="handle"></span>
	{:else}
		<svg viewBox="0 0 24 24" width="22" height="22">
			<path d="M17 4.6v14.8a.6.6 0 0 1-.9.5L5.7 12.5a.6.6 0 0 1 0-1L16.1 4.1a.6.6 0 0 1 .9.5z" />
		</svg>
		<svg viewBox="0 0 24 24" width="22" height="22">
			<circle cx="12" cy="12" r="7.5" />
		</svg>
		<svg viewBox="0 0 24 24" width="22" height="22">
			<rect x="5.5" y="5.5" width="13" height="13" rx="2" />
		</svg>
	{/if}
</div>

<style>
	.nav {
		position: absolute;
		z-index: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		color: rgb(0 0 0 / 0.8);
		pointer-events: none;
	}

	.nav.light {
		color: #fff;
	}

	.bottom {
		left: 0;
		right: 0;
		bottom: 0;
	}

	.right {
		top: 0;
		right: 0;
		bottom: 0;
		flex-direction: column-reverse;
	}

	.buttons.bottom {
		justify-content: space-evenly;
		padding: 0 14%;
	}

	.buttons.right {
		justify-content: space-evenly;
		padding: 14% 0;
	}

	.handle {
		width: 108px;
		height: 4px;
		border-radius: 2px;
		background: currentColor;
		opacity: 0.9;
	}

	svg {
		display: block;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linejoin: round;
	}
</style>
