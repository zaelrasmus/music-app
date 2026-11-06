<script lang="ts" generics="T extends string">
	import Check from "@lucide/svelte/icons/check";
	import type { Snippet } from "svelte";
	import { tick } from "svelte";

	/**
	 * A pill that opens a one-level menu of radio groups, for the library's
	 * Sort and View (S29b, c), and checkbox groups (the View menu's "Show in
	 * rows", S30c). After the sidebar's `PlaylistListMenu`: arrows move, Home
	 * and End jump, Enter or Space choose; choosing a radio closes the menu
	 * (one decision per opening), toggling a checkbox keeps it open (several
	 * can change, and the list shows each change behind the menu); Escape
	 * closes and returns focus to the pill; Tab or a click outside close it.
	 *
	 * Action groups (the playlist page's ⋯ menu, S35b): plain commands, no
	 * check column and no heading (the label names the group for assistive
	 * tech). Choosing one closes the menu first, focus back on the pill, then
	 * runs it, so a command that moves focus (Rename) keeps it.
	 */
	type RadioGroup = {
		kind?: "radio";
		label: string;
		options: { value: T; label: string; hint?: string }[];
		value: T;
		onselect: (value: T) => void;
	};
	/** Values are the group's own (not `T`), so one menu can mix both kinds. */
	type CheckGroup = {
		kind: "checkbox";
		label: string;
		options: { value: string; label: string; checked: boolean; hint?: string }[];
		ontoggle: (value: string) => void;
	};
	/** Commands; `danger` draws the destructive one in the theme's red. */
	type ActionGroup = {
		kind: "action";
		label: string;
		options: { value: string; label: string; hint?: string; danger?: boolean }[];
		onselect: (value: string) => void;
	};
	type Group = RadioGroup | CheckGroup | ActionGroup;

	interface Props {
		/** The menu's accessible name, also the pill's. */
		label: string;
		groups: Group[];
		/** The pill's content. */
		trigger: Snippet;
		/** Right edges line up (the toolbar's right group). */
		align?: "start" | "end";
		width?: number;
		/** Icon only (S34c): a square at the toolbar's height, the label as its tooltip. */
		square?: boolean;
	}

	let { label, groups, trigger, align = "end", width = 208, square = false }: Props = $props();

	let open = $state(false);
	let button = $state<HTMLButtonElement | null>(null);
	let menu = $state<HTMLElement | null>(null);

	function items(): HTMLElement[] {
		return menu ? [...menu.querySelectorAll<HTMLElement>("[data-menu-item]")] : [];
	}

	async function show() {
		open = true;
		await tick();
		(menu?.querySelector<HTMLElement>("[role=menuitemradio][aria-checked=true]") ?? items()[0])?.focus();
	}

	function close(returnFocus: boolean) {
		open = false;
		if (returnFocus) button?.focus();
	}

	function onkeydown(event: KeyboardEvent) {
		const all = items();
		const at = all.indexOf(document.activeElement as HTMLElement);
		let next: HTMLElement | undefined;
		if (event.key === "ArrowDown") next = all[(at + 1) % all.length];
		else if (event.key === "ArrowUp") next = all[(at - 1 + all.length) % all.length];
		else if (event.key === "Home") next = all[0];
		else if (event.key === "End") next = all[all.length - 1];
		else if (event.key === "Escape") {
			event.preventDefault();
			event.stopPropagation();
			close(true);
			return;
		} else if (event.key === "Tab") {
			close(false);
			return;
		} else return;
		event.preventDefault();
		next?.focus();
	}

	function onpointerdown(event: PointerEvent) {
		if (!open) return;
		const target = event.target as Node | null;
		if (menu?.contains(target) || button?.contains(target)) return;
		if ((target as Element | null)?.closest?.("[data-lab-chrome]")) return;
		close(false);
	}

	const itemClass =
		"flex h-7 w-full items-center gap-2 rounded-md pr-2 pl-1.5 text-left text-[12px] text-popover-foreground outline-none transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.08]";
</script>

<svelte:window {onpointerdown} />

{#snippet item(checked: boolean, text: string, hint: string | undefined)}
	<span class="grid size-4 shrink-0 place-items-center">
		{#if checked}<Check class="size-3.5" stroke-width={2.2} />{/if}
	</span>
	<span class="flex-1">{text}</span>
	{#if hint}
		<span class="text-[10px] text-muted-foreground" aria-hidden="true">?</span>
	{/if}
{/snippet}

<div class="relative">
	<button
		bind:this={button}
		type="button"
		class="pill"
		class:open
		class:square
		aria-label={label}
		title={square ? label : undefined}
		aria-haspopup="menu"
		aria-expanded={open}
		onclick={() => (open ? close(false) : show())}
		onkeydown={(e) => {
			if (e.key === "ArrowDown" && !open) {
				e.preventDefault();
				show();
			}
		}}
	>
		{@render trigger()}
	</button>

	{#if open}
		<div
			bind:this={menu}
			class="menu absolute top-full z-50 mt-1.5 flex flex-col rounded-lg border bg-popover p-1 shadow-lg"
			class:right-0={align === "end"}
			class:left-0={align === "start"}
			style:width="{width}px"
			role="menu"
			aria-label={label}
			tabindex="-1"
			{onkeydown}
		>
			{#each groups as group, g (group.label)}
				{#if g > 0}
					<div class="mx-1 my-1 h-px bg-border" role="separator"></div>
				{/if}
				<div role="group" aria-label={group.label}>
					{#if group.kind !== "action"}
						<span
							class="block px-2 pt-1.5 pb-1 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase"
							aria-hidden="true"
						>
							{group.label}
						</span>
					{/if}
					{#if group.kind === "action"}
						{#each group.options as option (option.value)}
							<button
								type="button"
								data-menu-item
								role="menuitem"
								tabindex="-1"
								class="{itemClass} action"
								class:danger={option.danger}
								title={option.hint}
								onclick={() => {
									close(true);
									group.onselect(option.value);
								}}
							>
								{option.label}
							</button>
						{/each}
					{:else if group.kind === "checkbox"}
						{#each group.options as option (option.value)}
							<button
								type="button"
								data-menu-item
								role="menuitemcheckbox"
								aria-checked={option.checked}
								tabindex="-1"
								class={itemClass}
								title={option.hint}
								onclick={() => group.ontoggle(option.value)}
							>
								{@render item(option.checked, option.label, option.hint)}
							</button>
						{/each}
					{:else}
						{#each group.options as option (option.value)}
							<button
								type="button"
								data-menu-item
								role="menuitemradio"
								aria-checked={group.value === option.value}
								tabindex="-1"
								class={itemClass}
								title={option.hint}
								onclick={() => {
									group.onselect(option.value);
									close(true);
								}}
							>
								{@render item(group.value === option.value, option.label, option.hint)}
							</button>
						{/each}
					{/if}
				</div>
			{/each}
		</div>
	{/if}
</div>

<style>
	/*
	 * Height, corners, side padding and look from the library's toolbar
	 * (S33, S34b), an outlined 36px pill elsewhere.
	 */
	.pill {
		display: inline-flex;
		height: var(--lib-control, 36px);
		flex-shrink: 0;
		align-items: center;
		gap: 6px;
		border-radius: var(--lib-radius, 999px);
		border: 1px solid var(--lib-border, var(--border));
		background: var(--lib-fill, transparent);
		padding: 0 var(--lib-pad-end, 10px) 0 var(--lib-pad-start, 12px);
		font-size: 13px;
		font-weight: 500;
		white-space: nowrap;
		transition: background-color 120ms var(--ease-standard);
	}

	.pill:hover {
		background: var(--lib-fill-hover, var(--accent));
	}

	.pill:active,
	.pill.open {
		background: var(--lib-fill-open, var(--accent));
	}

	/* The 16px icon centred in a square (the border's 2px come out of the padding). */
	.pill.square {
		min-width: var(--lib-control, 36px);
		justify-content: center;
		padding-inline: calc((var(--lib-control, 36px) - 18px) / 2);
	}

	.pill:focus-visible {
		outline: none;
		box-shadow: 0 0 0 2px var(--ring);
	}

	/* Commands have no check column: the words start at the item's own padding. */
	.action {
		padding-left: 8px;
	}

	.danger {
		color: var(--destructive);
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
