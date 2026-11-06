<script lang="ts">
	import Palette from "@lucide/svelte/icons/palette";
	import { coverGradient } from "../../../data/cover";
	import { playlists } from "../../../data/playlists";
	import { sidebar, type SidebarDirection } from "../sidebar/sidebar.svelte";

	/**
	 * The Settings view, after the app's `settings-view.svelte`, with only what
	 * the lab designs: Appearance → "Sidebar icons", the two sidebar directions
	 * offered to the user. It writes the same store value as the lab panel's
	 * Sidebar → Direction, so the two stay in sync.
	 */

	type Choice = {
		value: SidebarDirection;
		label: string;
		description: string;
	};

	const choices: Choice[] = [
		{
			value: "continuity",
			label: "Top",
			description: "Icons stay at the top. Pinned playlists show under them.",
		},
		{
			value: "calm",
			label: "Centered",
			description: "Icons sit in the middle of the window. Playlists open from the Playlists icon.",
		},
	];

	/** Three covers for the "Top" preview, the first pins'. */
	const previewPins = playlists.slice(0, 3).map((p) => coverGradient(p.name));

	let cards = $state<HTMLButtonElement[]>([]);

	/** A radio group: arrows move the choice and the focus together. */
	function onkeydown(event: KeyboardEvent, index: number) {
		const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
		if (step === undefined) return;
		event.preventDefault();
		const next = (index + step + choices.length) % choices.length;
		sidebar.direction = choices[next].value;
		cards[next]?.focus();
	}
</script>

{#snippet preview(value: SidebarDirection)}
	<!-- A window in miniature: the collapsed sidebar, then the view's rows. -->
	<span class="flex h-[84px] w-full overflow-hidden rounded-md border border-border bg-background" aria-hidden="true">
		<span class="flex w-6 shrink-0 flex-col items-center gap-[3px] py-2 {value === 'calm' ? 'justify-center' : ''}">
			{#each { length: 5 } as _, i (i)}
				<span class="size-[7px] rounded-[2px] {i === 0 ? 'bg-foreground/70' : 'bg-foreground/25'}"></span>
			{/each}
			{#if value === "continuity"}
				<span class="my-[2px] h-px w-3 bg-foreground/15"></span>
				{#each previewPins as background, i (i)}
					<span class="size-[9px] rounded-[2px]" style:background></span>
				{/each}
			{/if}
		</span>
		<span class="flex min-w-0 flex-1 flex-col gap-[5px] py-2.5 pr-3 pl-1">
			<span class="h-[5px] w-10 rounded-full bg-foreground/30"></span>
			{#each { length: 5 } as _, i (i)}
				<span class="flex items-center gap-1.5">
					<span class="size-[7px] shrink-0 rounded-[2px] bg-foreground/15"></span>
					<span class="h-[3px] rounded-full bg-foreground/12" style:width="{[70, 55, 80, 45, 62][i]}%"></span>
				</span>
			{/each}
		</span>
	</span>
{/snippet}

<div class="flex h-full min-h-0 flex-col">
	<header class="flex shrink-0 flex-col gap-1 px-8 pt-6 pb-4">
		<h1 class="text-[28px] leading-[1.15] font-bold tracking-[-0.02em]">Settings</h1>
		<p class="text-[13px] text-muted-foreground">Everything here is local to this machine.</p>
	</header>

	<div class="min-h-0 flex-1 overflow-y-auto px-8 pb-8">
		<div class="mx-auto flex max-w-3xl flex-col gap-4 px-2">
			<section class="rounded-xl border bg-card">
				<header class="flex items-start gap-3 px-4 pt-4 pb-3">
					<div class="mt-0.5 grid size-8 shrink-0 place-items-center rounded-lg bg-muted text-muted-foreground">
						<Palette class="size-4" />
					</div>
					<div class="flex min-w-0 flex-col gap-0.5">
						<h2 class="text-sm font-semibold">Appearance</h2>
						<p class="text-[13px] leading-relaxed text-muted-foreground">How the window looks around your music.</p>
					</div>
				</header>

				<div class="flex flex-col gap-2 px-4 pb-4">
					<span class="text-xs font-medium text-muted-foreground">
						Sidebar icons
						<span class="opacity-70">— when the sidebar is collapsed to icons</span>
					</span>
					<div class="grid max-w-[30rem] grid-cols-2 gap-3" role="radiogroup" aria-label="Sidebar icons">
						{#each choices as choice, index (choice.value)}
							{@const selected = sidebar.direction === choice.value}
							<button
								bind:this={cards[index]}
								type="button"
								role="radio"
								aria-checked={selected}
								tabindex={selected ? 0 : -1}
								class="flex flex-col gap-2.5 rounded-lg border p-2.5 text-left transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none {selected
									? 'border-primary bg-primary/10'
									: 'hover:bg-accent'}"
								onclick={() => (sidebar.direction = choice.value)}
								onkeydown={(event) => onkeydown(event, index)}
							>
								{@render preview(choice.value)}
								<span class="flex flex-col gap-0.5 px-0.5">
									<span class="flex items-center gap-2 text-[13px] {selected ? 'font-medium text-foreground' : 'text-foreground/90'}">
										<span
											class="grid size-3.5 shrink-0 place-items-center rounded-full border {selected
												? 'border-primary'
												: 'border-input'}"
										>
											{#if selected}<span class="size-1.5 rounded-full bg-primary"></span>{/if}
										</span>
										{choice.label}
									</span>
									<span class="pl-5.5 text-xs leading-relaxed text-muted-foreground">{choice.description}</span>
								</span>
							</button>
						{/each}
					</div>
				</div>
			</section>
		</div>
	</div>
</div>
