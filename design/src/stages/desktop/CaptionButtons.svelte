<script lang="ts">
	import Pin from "@lucide/svelte/icons/pin";
	import PinOff from "@lucide/svelte/icons/pin-off";

	/*
	 * Windows 11 caption buttons: 46px wide, Segoe Fluent-like 10px glyphs,
	 * close turns red on hover. Colours come from the window (`--win-glyph`,
	 * `--win-hover`), so they follow the theme.
	 */

	let {
		height,
		controls = "full",
		maximized = false,
		pinned,
		onminimize,
		onmaximize,
		onclose,
		onpin,
	}: {
		height: number;
		/** "close" for tool windows (extra windows): no minimize or maximize. */
		controls?: "full" | "close";
		maximized?: boolean;
		/** Shows a pin button when defined. */
		pinned?: boolean;
		onminimize?: () => void;
		onmaximize?: () => void;
		onclose?: () => void;
		onpin?: () => void;
	} = $props();
</script>

<div class="caption" style:height="{height}px">
	{#if pinned !== undefined}
		<button type="button" class:on={pinned} title={pinned ? "Unpin" : "Keep on top"} onclick={onpin}>
			{#if pinned}<PinOff size={13} strokeWidth={1.5} />{:else}<Pin size={13} strokeWidth={1.5} />{/if}
		</button>
	{/if}
	{#if controls === "full"}
		<button type="button" title="Minimize" onclick={onminimize}>
			<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M0 5.5h10" /></svg>
		</button>
		<button type="button" title={maximized ? "Restore" : "Maximize"} onclick={onmaximize}>
			{#if maximized}
				<svg viewBox="0 0 10 10" aria-hidden="true">
					<path d="M2.5 2.5V1.6A1.1 1.1 0 0 1 3.6.5h4.8a1.1 1.1 0 0 1 1.1 1.1v4.8a1.1 1.1 0 0 1-1.1 1.1h-.9" />
					<rect x=".5" y="2.5" width="7" height="7" rx="1.1" />
				</svg>
			{:else}
				<svg viewBox="0 0 10 10" aria-hidden="true"><rect x=".5" y=".5" width="9" height="9" rx="1.3" /></svg>
			{/if}
		</button>
	{/if}
	<button type="button" class="close" title="Close" onclick={onclose}>
		<svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.6.6l8.8 8.8M9.4.6L.6 9.4" /></svg>
	</button>
</div>

<style>
	.caption {
		display: flex;
		flex: none;
		align-items: stretch;
	}

	button {
		display: grid;
		place-items: center;
		width: 46px;
		padding: 0;
		border: 0;
		border-radius: 0;
		background: transparent;
		color: var(--win-glyph);
		cursor: default;
	}

	.caption:not(:hover) button {
		color: var(--win-glyph-idle);
	}

	button:hover {
		background: var(--win-hover);
		color: var(--win-glyph);
	}

	button:active {
		background: var(--win-pressed);
	}

	button.close:hover {
		background: #c42b1c;
		color: #fff;
	}

	button.close:active {
		background: #c42b1ccc;
		color: #fff;
	}

	button.on {
		color: var(--win-glyph);
	}

	svg {
		width: 10px;
		height: 10px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1;
		shape-rendering: geometricPrecision;
	}

	/* The window's top-right corner is rounded; keep the red close inside it. */
	button.close {
		border-top-right-radius: var(--win-radius, 0);
	}
</style>
