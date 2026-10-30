<script lang="ts">
	import Expand from "@lucide/svelte/icons/expand";
	import Shrink from "@lucide/svelte/icons/shrink";
	import type { Snippet } from "svelte";

	/**
	 * One module of the visualizer rack: a mono caps title, a small meta
	 * line, a live readout, and the instrument itself. The whole panel is a
	 * button that enlarges it (and restores it when enlarged); the screws
	 * in the corners are decoration.
	 */

	interface Props {
		/** Stable id: the view-transition name. */
		id: string;
		title: string;
		meta?: string;
		readout?: string;
		expanded: boolean;
		onToggle: () => void;
		children: Snippet;
	}

	let { id, title, meta = "", readout = "", expanded, onToggle, children }: Props = $props();
</script>

<section
	class="panel group relative flex min-h-0 min-w-0 flex-col overflow-hidden rounded-lg border border-border/80"
	style:view-transition-name="studio-rack-{id}"
	aria-label={title}
>
	<header
		class="pointer-events-none relative z-[2] flex h-9 shrink-0 items-center gap-2.5 border-b border-border/50 pr-3 pl-4 font-mono text-[10px] tracking-[0.14em] whitespace-nowrap uppercase"
	>
		<span class="size-1.5 shrink-0 rounded-full bg-[var(--vivid)] shadow-[0_0_6px_var(--vivid-glow)]" aria-hidden="true"></span>
		<span class="text-foreground">{title}</span>
		{#if meta}<span class="hidden truncate text-muted-foreground @min-[22rem]/panel:inline">{meta}</span>{/if}
		<span class="ml-auto text-foreground tabular-nums">{readout}</span>
		<span
			class="text-muted-foreground opacity-0 transition-opacity duration-quick ease-standard group-focus-within:opacity-100 group-hover:opacity-100"
			aria-hidden="true"
		>
			{#if expanded}<Shrink class="size-3.5" />{:else}<Expand class="size-3.5" />{/if}
		</span>
	</header>

	<div class="relative min-h-0 flex-1">
		{@render children()}
	</div>

	<button
		type="button"
		class="absolute inset-0 z-[1] cursor-zoom-in rounded-lg focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
		class:cursor-zoom-out={expanded}
		aria-label={expanded ? `Restore the rack (Esc)` : `Enlarge ${title}`}
		aria-expanded={expanded}
		onclick={onToggle}
	></button>

	<span class="screw top-1.5 left-1.5" aria-hidden="true"></span>
	<span class="screw top-1.5 right-1.5" aria-hidden="true"></span>
	<span class="screw bottom-1.5 left-1.5" aria-hidden="true"></span>
	<span class="screw right-1.5 bottom-1.5" aria-hidden="true"></span>
</section>

<style>
	.panel {
		container: panel / inline-size;
		background:
			linear-gradient(180deg, oklch(1 0 0 / 0.035), transparent 40%),
			color-mix(in oklch, var(--background) 72%, transparent);
		box-shadow:
			inset 0 1px 0 oklch(1 0 0 / 0.05),
			0 10px 30px -18px oklch(0 0 0 / 0.8);
		transition: border-color var(--transition-duration-quick) var(--ease-standard);
	}

	.panel:hover {
		border-color: oklch(1 0 0 / 0.2);
	}

	.screw {
		position: absolute;
		z-index: 2;
		width: 4px;
		height: 4px;
		border-radius: 999px;
		background: oklch(1 0 0 / 0.14);
		box-shadow: inset 0 0 0 1px oklch(0 0 0 / 0.4);
		pointer-events: none;
	}
</style>
