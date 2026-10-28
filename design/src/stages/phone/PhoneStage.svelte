<script lang="ts">
	/*
	 * PLACEHOLDER (T1). T3 replaces this file; keep the props exactly.
	 *
	 * Contract:
	 * - `children` is the phone app (screens/phone/PhoneApp). It fills the
	 *   content container.
	 * - The stage sets `--safe-top`, `--safe-bottom`, `--safe-left` and
	 *   `--safe-right` (lengths, e.g. `0px`, `24px`) on the content container;
	 *   the screen pads itself with them. Bare mode (App.svelte) sets the same
	 *   variables from `env(safe-area-inset-*)`.
	 * - The stage may contribute a toolbar section with `useLabControls()`.
	 */
	import type { Snippet } from "svelte";

	let { children }: { children: Snippet } = $props();
</script>

<div class="stage">
	<div
		class="screen"
		style:--safe-top="0px"
		style:--safe-bottom="0px"
		style:--safe-left="0px"
		style:--safe-right="0px"
	>
		{@render children()}
	</div>
</div>

<style>
	.stage {
		display: grid;
		place-items: center;
		height: 100%;
		padding: 24px;
		overflow: auto;
	}

	.screen {
		width: 390px;
		height: 844px;
		flex: none;
		overflow: hidden;
		border-radius: 44px;
		box-shadow: 0 0 0 10px #0a0a0b, 0 0 0 11px rgb(255 255 255 / 0.14);
	}
</style>
