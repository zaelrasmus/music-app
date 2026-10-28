<script lang="ts">
	/*
	 * PLACEHOLDER (T1). T2 replaces this file; keep the props exactly.
	 *
	 * Contract:
	 * - `children` is the main app window's content (screens/desktop/DesktopApp).
	 *   It fills the window's content area.
	 * - `extras` are further windows (mini player, pop-ups), each drawn as its
	 *   own floating window of `width` x `height` content pixels titled `title`.
	 * - Title bar: Windows- or macOS-style title bars are drawn by the stage
	 *   ABOVE the content. In the "custom" style the stage overlays only the
	 *   window controls on top of the content and sets
	 *   `--lab-titlebar-height: 36px` on the content element, so the screen can
	 *   reserve that space; in every other style it sets
	 *   `--lab-titlebar-height: 0px`.
	 * - The stage may contribute a toolbar section with `useLabControls()`
	 *   (lab/controls.svelte.ts) built from lab/ui primitives.
	 */
	import { onMount, type Snippet } from "svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import type { ExtraWindow } from "../../lab/types";
	import { Section, Toggle } from "../../lab/ui";

	let { children, extras = [] }: { children: Snippet; extras?: ExtraWindow[] } = $props();

	// Shows the toolbar-section contract in use; T2 replaces it with real settings.
	let showExtras = $state(true);
	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Desktop (placeholder)">
		<Toggle label="Extra windows" bind:checked={showExtras} />
	</Section>
{/snippet}

<div class="stage">
	<div class="window" style:--lab-titlebar-height="0px">
		{@render children()}
	</div>

	{#each showExtras ? extras : [] as extra (extra.id)}
		<figure>
			<figcaption>{extra.title}</figcaption>
			<div class="extra" style:width="{extra.width}px" style:height="{extra.height}px" style:--lab-titlebar-height="0px">
				{@render extra.content()}
			</div>
		</figure>
	{/each}
</div>

<style>
	.stage {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 16px;
		height: 100%;
		padding: 24px;
		overflow: auto;
	}

	.window {
		width: min(1100px, 100%);
		height: min(640px, 70vh);
		flex: none;
		overflow: hidden;
		border-radius: 8px;
		box-shadow: 0 0 0 1px rgb(255 255 255 / 0.12);
	}

	figure {
		margin: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 4px;
	}

	figcaption {
		font: 11px var(--lab-font);
		color: var(--lab-fg-muted);
	}

	.extra {
		overflow: hidden;
		border-radius: 8px;
		box-shadow: 0 0 0 1px rgb(255 255 255 / 0.12);
	}
</style>
