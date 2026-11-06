<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import ListMinus from "@lucide/svelte/icons/list-minus";
	import { tick } from "svelte";

	/**
	 * A playlist row's menu dots (S35e), in the row's end slot where the
	 * library's plain dots sit (same size, same hover reveal): "Remove from
	 * playlist", at once, with the page's Undo strip instead of a
	 * confirmation. While open the row is lifted over the next rows (they are
	 * `isolate`, so a menu inside one would otherwise paint under them; the
	 * page lifts the `li` holding `.row-menu-open`). Escape, Tab or a click
	 * outside close it; Escape returns focus to the dots.
	 */
	interface Props {
		title: string;
		onremove: () => void;
	}

	let { title, onremove }: Props = $props();

	let open = $state(false);
	let button = $state<HTMLButtonElement | null>(null);
	let menu = $state<HTMLElement | null>(null);

	async function show() {
		open = true;
		await tick();
		menu?.querySelector<HTMLElement>("[role=menuitem]")?.focus();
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

<span class="relative block" class:row-menu-open={open}>
	<button
		bind:this={button}
		type="button"
		class="inline-grid size-8 shrink-0 place-items-center rounded-md text-muted-foreground opacity-0 transition-[color,background-color,opacity] duration-quick ease-standard group-hover/row:opacity-100 hover:bg-accent hover:text-foreground focus-visible:opacity-100"
		class:shown={open}
		aria-label="More actions for {title}"
		aria-haspopup="menu"
		aria-expanded={open}
		onclick={() => (open ? close(false) : show())}
	>
		<Ellipsis class="size-4" />
	</button>

	{#if open}
		<div
			bind:this={menu}
			class="menu absolute top-full right-0 z-50 mt-1 flex w-52 flex-col rounded-lg border bg-popover p-1 shadow-lg"
			role="menu"
			aria-label="Actions for {title}"
			tabindex="-1"
			onkeydown={(e) => {
				if (e.key === "Escape") {
					e.preventDefault();
					e.stopPropagation();
					close(true);
				} else if (e.key === "Tab") close(false);
			}}
		>
			<button
				type="button"
				role="menuitem"
				class="item flex h-7 w-full items-center gap-2 rounded-md px-2 text-left text-[12px] text-popover-foreground outline-none transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.08]"
				onclick={() => {
					close(false);
					onremove();
				}}
			>
				<ListMinus class="size-3.5 text-muted-foreground" />
				Remove from playlist
			</button>
		</div>
	{/if}
</span>

<style>
	.shown {
		opacity: 1;
		background: var(--accent);
		color: var(--foreground);
	}

	.menu {
		animation: rise 140ms var(--ease-standard);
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
	}
</style>
