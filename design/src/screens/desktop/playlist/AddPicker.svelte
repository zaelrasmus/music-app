<script lang="ts" generics="K extends string | number">
	import Check from "@lucide/svelte/icons/check";
	import Plus from "@lucide/svelte/icons/plus";
	import Search from "@lucide/svelte/icons/search";
	import { tick } from "svelte";
	import { coverGradient } from "../../../data/cover";

	/**
	 * A button that opens a picker to add things to the playlist (S35d):
	 * "Add songs" (the library, searched by title or artist) and an automatic
	 * playlist's "+ Add artist". The popover holds a search field (focused on
	 * open), the matches and, per match, Add; what is already in turns to
	 * "Added" in place, so several can be added in one opening and the list
	 * never jumps. Done, Escape or a click outside close it; Escape returns
	 * focus to the button. The page's list behind it updates as songs land.
	 *
	 * The button is the page's own button in the toolbar's look
	 * (`.page-button`, from `PageFrame`), or a quieter text link
	 * (`quiet`: "+ Add artist" after the chips).
	 */
	type Item = { id: K; title: string; subtitle?: string; cover?: string };

	interface Props {
		/** The button's words ("Add songs"). */
		label: string;
		/** The search field's placeholder. */
		placeholder: string;
		/** The matches for a search, in order (the picker shows the first 50). */
		search: (query: string) => Item[];
		added: (id: K) => boolean;
		onadd: (id: K) => void;
		/** Said when the search finds nothing. */
		empty?: string;
		/** The footer's line, what adding does. */
		note?: string;
		/** A text link instead of the page's button. */
		quiet?: boolean;
		/** Open towards the right edge (a button near the window's right). */
		align?: "start" | "end";
	}

	let {
		label,
		placeholder,
		search,
		added,
		onadd,
		empty = "Nothing matches.",
		note = "Added songs go to the end.",
		quiet = false,
		align = "start",
	}: Props = $props();

	let open = $state(false);
	let query = $state("");
	let button = $state<HTMLButtonElement | null>(null);
	let pop = $state<HTMLElement | null>(null);
	let field = $state<HTMLInputElement | null>(null);

	const matches = $derived(open ? search(query.trim().toLowerCase()).slice(0, 50) : []);

	async function show() {
		open = true;
		query = "";
		await tick();
		field?.focus({ preventScroll: true });
	}

	function close(returnFocus: boolean) {
		open = false;
		if (returnFocus) button?.focus({ preventScroll: true });
	}

	function onpointerdown(event: PointerEvent) {
		if (!open) return;
		const target = event.target as Node | null;
		if (pop?.contains(target) || button?.contains(target)) return;
		if ((target as Element | null)?.closest?.("[data-lab-chrome]")) return;
		close(false);
	}
</script>

<svelte:window {onpointerdown} />

<div class="relative">
	<button
		bind:this={button}
		type="button"
		class={quiet
			? "quiet-link inline-flex items-center gap-1 text-[12px] font-medium text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
			: "page-button inline-flex items-center gap-2 text-[13px] font-medium transition-colors duration-quick ease-standard focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"}
		aria-haspopup="dialog"
		aria-expanded={open}
		onclick={() => (open ? close(false) : show())}
	>
		<Plus class={quiet ? "size-3.5" : "size-4"} />
		{label}
	</button>

	{#if open}
		<div
			bind:this={pop}
			class="pop absolute top-full z-50 mt-1.5 flex flex-col rounded-lg border bg-popover text-popover-foreground shadow-lg"
			class:right-0={align === "end"}
			class:left-0={align === "start"}
			role="dialog"
			aria-label={label}
			tabindex="-1"
			onkeydown={(e) => {
				if (e.key !== "Escape") return;
				e.preventDefault();
				e.stopPropagation();
				close(true);
			}}
		>
			<div class="search-row relative p-2 pb-1">
				<Search class="search-icon pointer-events-none absolute size-4 text-muted-foreground" />
				<input
					bind:this={field}
					bind:value={query}
					{placeholder}
					aria-label={placeholder}
					class="search h-8 w-full rounded-md bg-foreground/[0.06] pr-2 pl-8 text-[13px] outline-none placeholder:text-muted-foreground"
				/>
			</div>

			<ul class="list flex flex-col p-1">
				{#each matches as item (item.id)}
					{@const isIn = added(item.id)}
					<li class="flex items-center gap-3 rounded-md px-2 py-1.5 hover:bg-foreground/[0.04]">
						{#if item.cover}
							<span class="size-8 shrink-0 rounded-[5px]" style:background-image={coverGradient(item.cover)}></span>
						{/if}
						<span class="flex min-w-0 flex-1 flex-col gap-0.5">
							<span class="truncate text-[13px] leading-tight">{item.title}</span>
							{#if item.subtitle}
								<span class="truncate text-[11px] leading-tight text-muted-foreground">{item.subtitle}</span>
							{/if}
						</span>
						{#if isIn}
							<span class="added inline-flex shrink-0 items-center gap-1 text-[12px] text-muted-foreground">
								<Check class="size-3.5" />
								Added
							</span>
						{:else}
							<button
								type="button"
								class="add shrink-0 text-[12px] font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
								aria-label="Add {item.title}"
								onclick={() => onadd(item.id)}
							>
								Add
							</button>
						{/if}
					</li>
				{:else}
					<li class="px-2 py-3 text-[12px] text-muted-foreground">{empty}</li>
				{/each}
			</ul>

			<div class="foot flex items-center gap-2 border-t px-3 py-2 text-[11px] text-muted-foreground">
				<span class="flex-1">{note}</span>
				<button type="button" class="done text-[12px] font-semibold text-foreground" onclick={() => close(true)}>Done</button>
			</div>
		</div>
	{/if}
</div>

<style>
	.pop {
		width: 360px;
		animation: rise 140ms var(--ease-standard);
	}

	.list {
		max-height: 320px;
		overflow-y: auto;
	}

	.add {
		height: 26px;
		border-radius: 6px;
		padding-inline: 10px;
		background: color-mix(in oklch, var(--foreground) 8%, transparent);
		transition: background-color 120ms var(--ease-standard);
	}

	.add:hover {
		background: color-mix(in oklch, var(--foreground) 14%, transparent);
	}

	.added {
		height: 26px;
		padding-inline: 4px;
	}

	/* In the field's 32px, 10px from its start. */
	.search-row :global(.search-icon) {
		top: 16px;
		left: 18px;
	}

	.search:focus-visible {
		box-shadow: inset 0 0 0 1px color-mix(in oklch, var(--foreground) 22%, transparent);
	}

	.quiet-link {
		height: 26px;
		border-radius: 999px;
		padding-inline: 8px;
		transition:
			color 120ms var(--ease-standard),
			background-color 120ms var(--ease-standard);
	}

	.quiet-link:hover {
		background: color-mix(in oklch, var(--foreground) 6%, transparent);
		color: var(--foreground);
	}

	.done:hover {
		text-decoration: underline;
	}

	@keyframes rise {
		from {
			opacity: 0;
			translate: 0 -4px;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.pop {
			animation-duration: 1ms;
		}
	}
</style>
