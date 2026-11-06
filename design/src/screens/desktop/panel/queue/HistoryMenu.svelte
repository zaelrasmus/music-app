<script lang="ts" module>
	import type { Component } from "svelte";

	export type MenuItem = { label: string; icon?: Component; disabled?: boolean; onselect: () => void };
</script>

<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import { tick } from "svelte";

	/**
	 * A ⋯ button with a small menu, for the Recently played view (S39d): a
	 * streamed row's "Save to library" and the view's "Clear history". After
	 * the playlist page's `RowMenu.svelte` (same dots, same popover), with the
	 * items passed in. `reveal` hides the dots until the row is hovered or
	 * focused, as a row's end slot does; the view's own ⋯ stays visible.
	 * Escape, Tab or a click outside close it; Escape returns focus to the dots.
	 */

	interface Props {
		label: string;
		items: MenuItem[];
		reveal?: boolean;
	}

	let { label, items, reveal = false }: Props = $props();

	let open = $state(false);
	let button = $state<HTMLButtonElement | null>(null);
	let menu = $state<HTMLElement | null>(null);

	async function show() {
		open = true;
		await tick();
		menu?.querySelector<HTMLElement>("[role=menuitem]:not(:disabled)")?.focus();
	}

	function close(returnFocus: boolean) {
		open = false;
		if (returnFocus) button?.focus();
	}

	function onpointerdown(event: PointerEvent) {
		if (!open) return;
		const target = event.target as Node | null;
		if (menu?.contains(target) || button?.contains(target)) return;
		close(false);
	}
</script>

<svelte:window {onpointerdown} />

<span class="history-menu" class:open>
	<button
		bind:this={button}
		type="button"
		class="dots"
		class:reveal
		aria-label={label}
		aria-haspopup="menu"
		aria-expanded={open}
		onclick={(e) => {
			e.stopPropagation();
			if (open) close(false);
			else void show();
		}}
	>
		<Ellipsis class="size-4" />
	</button>

	{#if open}
		<div
			bind:this={menu}
			class="menu"
			role="menu"
			aria-label={label}
			tabindex="-1"
			onkeydown={(e) => {
				if (e.key === "Escape") {
					e.preventDefault();
					e.stopPropagation();
					close(true);
				} else if (e.key === "Tab") close(false);
			}}
		>
			{#each items as item (item.label)}
				<button
					type="button"
					role="menuitem"
					class="item"
					disabled={item.disabled}
					onclick={(e) => {
						e.stopPropagation();
						close(false);
						item.onselect();
					}}
				>
					{#if item.icon}
						<item.icon class="size-3.5" />
					{/if}
					{item.label}
				</button>
			{/each}
		</div>
	{/if}
</span>

<style>
	.history-menu {
		position: relative;
		display: block;
		flex-shrink: 0;
	}
	.history-menu.open {
		z-index: 20;
	}
	.dots {
		display: inline-grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: 6px;
		color: var(--muted-foreground);
		cursor: pointer;
		transition:
			color 150ms ease,
			background-color 150ms ease,
			opacity 150ms ease;
	}
	.dots:hover,
	.dots:focus-visible,
	.open .dots {
		background: color-mix(in oklab, var(--foreground) 8%, transparent);
		color: var(--foreground);
		outline: none;
	}
	.dots.reveal {
		opacity: 0;
	}
	:global(.group\/row:hover) .dots.reveal,
	:global(.group\/row:focus-within) .dots.reveal,
	.dots.reveal:focus-visible,
	.open .dots.reveal {
		opacity: 1;
	}
	.menu {
		position: absolute;
		top: 100%;
		right: 0;
		z-index: 50;
		margin-top: 4px;
		display: flex;
		width: 176px;
		flex-direction: column;
		border: 1px solid var(--border);
		border-radius: 8px;
		background: var(--popover);
		padding: 4px;
		box-shadow: 0 10px 30px -10px rgb(0 0 0 / 0.45);
		animation: rise 140ms var(--ease-standard);
	}
	.item {
		display: flex;
		height: 28px;
		width: 100%;
		align-items: center;
		gap: 8px;
		border-radius: 6px;
		padding: 0 8px;
		text-align: left;
		font-size: 12px;
		color: var(--popover-foreground);
		cursor: pointer;
		outline: none;
		transition: background-color 150ms ease;
	}
	.item :global(svg) {
		color: var(--muted-foreground);
	}
	.item:hover:not(:disabled),
	.item:focus-visible {
		background: color-mix(in oklab, var(--foreground) 7%, transparent);
	}
	.item:disabled {
		color: var(--muted-foreground);
		cursor: default;
	}
	@keyframes rise {
		from {
			opacity: 0;
			translate: 0 -4px;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.menu {
			animation-duration: 1ms;
		}
		.dots {
			transition: none;
		}
	}
</style>
