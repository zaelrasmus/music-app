<script lang="ts">
	import type { Snippet } from "svelte";

	/*
	 * A push button for the desktop stage's toolbar section, styled like the
	 * lab/ui primitives (--lab-* palette). lab/ui has no button yet; move this
	 * there if other stages need one.
	 */

	let {
		onclick,
		title,
		children,
	}: { onclick: () => void; title?: string; children: Snippet } = $props();
</script>

<button type="button" {title} {onclick}>{@render children()}</button>

<style>
	button {
		flex: 1 1 0;
		min-width: 0;
		padding: 4px 8px;
		border: 1px solid var(--lab-border);
		border-radius: 6px;
		background: var(--lab-well);
		color: var(--lab-fg);
		font: inherit;
		white-space: nowrap;
		cursor: pointer;
	}

	button:hover {
		background: var(--lab-raised);
	}

	button:focus-visible {
		outline: 1px solid var(--lab-accent);
		outline-offset: 1px;
	}
</style>
