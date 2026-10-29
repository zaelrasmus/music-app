<script lang="ts">
	/*
	 * macOS traffic lights: 12px circles, 8px apart; the glyphs show while the
	 * pointer is over the group. Grey when the window is not active.
	 */

	let {
		active,
		controls = "full",
		onclose,
		onminimize,
		onmaximize,
	}: {
		active: boolean;
		/** "close" for extra windows: minimize and zoom drawn disabled. */
		controls?: "full" | "close";
		onclose?: () => void;
		onminimize?: () => void;
		onmaximize?: () => void;
	} = $props();
</script>

<div class="lights" class:inactive={!active}>
	<button type="button" class="close" title="Close" onclick={onclose}>
		<svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.8 3.8l4.4 4.4M8.2 3.8l-4.4 4.4" /></svg>
	</button>
	<button type="button" class="min" title="Minimize" disabled={controls === "close"} onclick={onminimize}>
		<svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.2 6h5.6" /></svg>
	</button>
	<button type="button" class="zoom" title="Zoom" disabled={controls === "close"} onclick={onmaximize}>
		<svg viewBox="0 0 12 12" aria-hidden="true" class="fill"><path d="M3.6 8.4V4.6l3.8 3.8zM8.4 3.6v3.8L4.6 3.6z" /></svg>
	</button>
</div>

<style>
	.lights {
		display: flex;
		flex: none;
		gap: 8px;
		align-items: center;
	}

	button {
		display: grid;
		place-items: center;
		width: 12px;
		height: 12px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		box-shadow: inset 0 0 0 0.5px rgb(0 0 0 / 0.22);
		cursor: default;
	}

	.close {
		background: #ff5f57;
	}

	.min {
		background: #febc2e;
	}

	.zoom {
		background: #28c840;
	}

	.inactive button,
	button:disabled {
		background: var(--win-light-off);
		box-shadow: inset 0 0 0 0.5px rgb(0 0 0 / 0.12);
	}

	svg {
		width: 12px;
		height: 12px;
		fill: none;
		stroke: rgb(0 0 0 / 0.6);
		stroke-width: 1.2;
		stroke-linecap: round;
		opacity: 0;
	}

	svg.fill {
		fill: rgb(0 0 0 / 0.6);
		stroke: none;
	}

	.lights:hover .close:not(:disabled) {
		background: #ff5f57;
	}

	.lights:hover .min:not(:disabled) {
		background: #febc2e;
	}

	.lights:hover .zoom:not(:disabled) {
		background: #28c840;
	}

	.lights:hover button:not(:disabled) svg {
		opacity: 1;
	}

	button:active:not(:disabled) {
		filter: brightness(0.85);
	}
</style>
