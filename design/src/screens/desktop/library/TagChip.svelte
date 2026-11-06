<script lang="ts">
	import Minus from "@lucide/svelte/icons/minus";
	import X from "@lucide/svelte/icons/x";
	import { tagHue } from "../../../data/tags.svelte";
	import { libraryState } from "./library.svelte";

	/**
	 * A tag as a chip (S29f). Two lab looks: `dot` (default), a neutral chip
	 * whose only colour is a small dot, so colour stays a marker in the black
	 * and white UI; `tinted`, the app's `tag-chip.svelte` (the whole chip in
	 * the tag's hue, from the theme's `--tag-*` lightness and chroma).
	 *
	 * `excluded` marks a filter chip that removes songs: a minus before the
	 * name. `onremove` adds the ×.
	 */
	interface Props {
		id: number;
		name: string;
		color: string | null;
		excluded?: boolean;
		onremove?: () => void;
		size?: "sm" | "md";
	}

	let { id, name, color, excluded = false, onremove, size = "sm" }: Props = $props();

	const hue = $derived(tagHue(id, color));
	const tinted = $derived(libraryState.tagStyle === "tinted");
</script>

<span
	class="chip {size}"
	class:tinted
	class:excluded
	style:--tag-h={hue}
	title={excluded ? `Without ${name}` : name}
>
	{#if excluded}
		<Minus class="size-3 shrink-0" stroke-width={2.4} aria-label="Without" />
	{/if}
	{#if !tinted}
		<span class="dot" aria-hidden="true"></span>
	{/if}
	<span class="name">{name}</span>
	{#if onremove}
		<button type="button" class="remove" aria-label="Remove filter {excluded ? `without ${name}` : name}" onclick={onremove}>
			<X class="size-3" />
		</button>
	{/if}
</span>

<style>
	.chip {
		display: inline-flex;
		max-width: 11rem;
		min-width: 0;
		flex-shrink: 0;
		align-items: center;
		gap: 5px;
		border-radius: 999px;
		border: 1px solid transparent;
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
		color: var(--muted-foreground);
		font-weight: 500;
		line-height: 1.2;
		white-space: nowrap;
	}

	.sm {
		padding: 1px 7px;
		font-size: 11px;
	}

	.md {
		height: 26px;
		padding: 0 6px 0 9px;
		font-size: 12px;
		color: var(--foreground);
	}

	.tinted {
		background-color: oklch(var(--tag-bg-l) var(--tag-bg-c) var(--tag-h));
		color: oklch(var(--tag-fg-l) var(--tag-fg-c) var(--tag-h));
		border-color: oklch(var(--tag-border-l) var(--tag-border-c) var(--tag-h));
	}

	.dot {
		width: 6px;
		height: 6px;
		flex-shrink: 0;
		border-radius: 999px;
		background: oklch(0.7 0.15 var(--tag-h));
	}

	.name {
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.excluded .name {
		text-decoration: line-through;
		text-decoration-color: color-mix(in oklch, currentColor 55%, transparent);
	}

	.remove {
		display: grid;
		width: 16px;
		height: 16px;
		flex-shrink: 0;
		place-items: center;
		border-radius: 999px;
		opacity: 0.6;
		transition: opacity 120ms var(--ease-standard), background-color 120ms var(--ease-standard);
	}

	.remove:hover,
	.remove:focus-visible {
		opacity: 1;
		background: color-mix(in oklch, var(--foreground) 10%, transparent);
		outline: none;
	}
</style>
