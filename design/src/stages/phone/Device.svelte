<script lang="ts">
	import type { Snippet } from "svelte";
	import type { Geometry, NavStyle } from "./devices";
	import NavBar from "./NavBar.svelte";
	import StatusBar from "./StatusBar.svelte";

	/*
	 * One phone: bezel, screen, punch hole, system bars, and the content box
	 * that carries the `--safe-*` variables. Drawn at 1:1 CSS px and scaled as
	 * a whole, so the screen inside always lays out at the device's real size.
	 */
	let {
		geo,
		scale,
		nav,
		edgeToEdge,
		statusLight,
		navLight,
		barColor,
		navScrim,
		children,
	}: {
		geo: Geometry;
		scale: number;
		nav: NavStyle;
		edgeToEdge: boolean;
		statusLight: boolean;
		navLight: boolean;
		/** Opaque bar colour when not edge-to-edge. */
		barColor: string;
		/** Three-button bar scrim when edge-to-edge (gesture navigation stays transparent). */
		navScrim: string;
		children: Snippet;
	} = $props();

	const BEZEL = 11;

	const frame = $derived({ width: geo.width + BEZEL * 2, height: geo.height + BEZEL * 2 });
	const hole = $derived.by(() => {
		const { hole: size, statusBar } = geo.device;
		// The cutout sits in the portrait status bar; landscape turns it to the left edge.
		const across = (statusBar - size) / 2;
		return geo.landscape
			? { size, left: across, top: (geo.height - size) / 2 }
			: { size, left: (geo.width - size) / 2, top: across };
	});
	const navBackground = $derived(edgeToEdge ? (nav === "buttons" ? navScrim : "transparent") : barColor);
	const safe = $derived(geo.safe);
	const content = $derived(geo.content);
</script>

<div class="sizer" style:width="{frame.width * scale}px" style:height="{frame.height * scale}px">
	<div
		class="frame"
		class:landscape={geo.landscape}
		style:width="{frame.width}px"
		style:height="{frame.height}px"
		style:border-radius="{geo.device.radius + BEZEL}px"
		style:transform="scale({scale})"
	>
		<span class="key power"></span>
		<span class="key volume"></span>

		<div class="screen" style:border-radius="{geo.device.radius}px">
			<div
				class="content"
				style:top="{content.top}px"
				style:right="{content.right}px"
				style:bottom="{content.bottom}px"
				style:left="{content.left}px"
				style:--safe-top="{safe.top}px"
				style:--safe-right="{safe.right}px"
				style:--safe-bottom="{safe.bottom}px"
				style:--safe-left="{safe.left}px"
			>
				{@render children()}
			</div>

			<StatusBar {geo} light={statusLight} background={edgeToEdge ? "transparent" : barColor} />
			<NavBar {geo} style={nav} light={navLight} background={navBackground} />

			{#if hole.size}
				<span
					class="hole"
					style:width="{hole.size}px"
					style:height="{hole.size}px"
					style:left="{hole.left}px"
					style:top="{hole.top}px"
				></span>
			{/if}
		</div>
	</div>
</div>

<style>
	.sizer {
		position: relative;
		flex: none;
	}

	.frame {
		position: absolute;
		top: 0;
		left: 0;
		padding: 11px;
		transform-origin: 0 0;
		background: #121215;
		box-shadow:
			inset 0 0 0 1px rgb(255 255 255 / 0.06),
			0 0 0 1px rgb(255 255 255 / 0.16),
			0 24px 60px rgb(0 0 0 / 0.5);
	}

	.screen {
		position: relative;
		width: 100%;
		height: 100%;
		overflow: hidden;
		/* Letterbox: what shows where the content box does not reach. */
		background: #000;
		box-shadow: 0 0 0 1px rgb(0 0 0 / 0.8);
	}

	/* The app's window. Layout containment keeps `position: fixed` overlays inside the phone. */
	.content {
		position: absolute;
		overflow: hidden;
		contain: layout paint;
	}

	.hole {
		position: absolute;
		z-index: 2;
		border-radius: 50%;
		background: radial-gradient(circle at 35% 35%, #2a2d3a 0 18%, #050506 40%);
		box-shadow: 0 0 0 1px rgb(255 255 255 / 0.06);
		pointer-events: none;
	}

	/* Power and volume keys on the right edge; on the top edge once rotated. */
	.key {
		position: absolute;
		right: -3px;
		width: 3px;
		border-radius: 0 2px 2px 0;
		background: #26262b;
	}

	.power {
		top: 20%;
		height: 7%;
	}

	.volume {
		top: 31%;
		height: 12%;
	}

	.landscape .key {
		top: -3px;
		right: auto;
		width: auto;
		height: 3px;
		border-radius: 2px 2px 0 0;
	}

	.landscape .power {
		left: 20%;
		width: 7%;
	}

	.landscape .volume {
		left: 31%;
		width: 12%;
	}
</style>
