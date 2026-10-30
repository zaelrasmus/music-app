<script lang="ts">
	import ChevronLeft from "@lucide/svelte/icons/chevron-left";
	import ChevronRight from "@lucide/svelte/icons/chevron-right";
	import ListEnd from "@lucide/svelte/icons/list-end";
	import ListStart from "@lucide/svelte/icons/list-start";
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import Repeat from "@lucide/svelte/icons/repeat";
	import X from "@lucide/svelte/icons/x";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import type { Track } from "../../../data/tracks";
	import CoverArt from "../../shared/CoverArt.svelte";
	import PlayingBars from "../../shared/PlayingBars.svelte";
	import { startsIn } from "./immersive.svelte";
	import { drag, nudge } from "./queue-ops.svelte";
	import Tip from "./Tip.svelte";

	/**
	 * The shelf: the playing track as the first and largest card ("Now"), then
	 * what comes next as smaller cards on the same baseline, each saying when
	 * it starts. The wheel scrolls it sideways; Left / Right move between
	 * cards, Alt+Left / Alt+Right move the focused card. Hover or focus a card
	 * for play now, play next, remove and the move buttons; drag to reorder
	 * (a glowing bar marks the drop).
	 */
	interface Props {
		palette: Palette;
		/** The next tracks on the shelf, with their queue indices and start times. */
		cards: { track: Track; index: number; startsInSecs: number }[];
	}

	let { palette, cards }: Props = $props();

	let scroller = $state<HTMLDivElement | null>(null);
	let canLeft = $state(false);
	let canRight = $state(false);

	function measure() {
		if (!scroller) return;
		canLeft = scroller.scrollLeft > 4;
		canRight = scroller.scrollLeft + scroller.clientWidth < scroller.scrollWidth - 4;
	}

	// The wheel scrolls sideways; a non-passive listener so the page never scrolls instead.
	$effect(() => {
		const el = scroller;
		if (!el) return;
		const wheel = (event: WheelEvent) => {
			const delta = Math.abs(event.deltaY) > Math.abs(event.deltaX) ? event.deltaY : event.deltaX;
			if (delta === 0) return;
			event.preventDefault();
			el.scrollLeft += delta;
		};
		el.addEventListener("wheel", wheel, { passive: false });
		const observer = new ResizeObserver(measure);
		observer.observe(el);
		measure();
		return () => {
			el.removeEventListener("wheel", wheel);
			observer.disconnect();
		};
	});

	$effect(() => {
		void cards.length;
		queueMicrotask(measure);
	});

	function page(dir: 1 | -1) {
		scroller?.scrollBy({ left: dir * scroller.clientWidth * 0.7, behavior: "smooth" });
	}

	/** Arrow keys walk the cards' main buttons; Alt+arrows move the focused card. */
	function key(event: KeyboardEvent) {
		if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
		const target = event.target as HTMLElement;
		const card = target.closest<HTMLElement>("[data-card]");
		if (!card) return;
		event.preventDefault();
		event.stopPropagation();
		const step = event.key === "ArrowRight" ? 1 : -1;
		if (event.altKey) {
			const index = Number(card.dataset.index);
			if (index > player.index) void nudge(index, step);
			return;
		}
		const all = [...(scroller?.querySelectorAll<HTMLElement>("[data-card] [data-primary]") ?? [])];
		const at = all.indexOf(card.querySelector<HTMLElement>("[data-primary]")!);
		all[Math.min(Math.max(at + step, 0), all.length - 1)]?.focus();
	}

	const remainingSecs = $derived(Math.max(player.durationSecs - player.positionSecs, 0));

	const action =
		"group/tip relative grid size-8 place-items-center rounded-full bg-black/45 text-white backdrop-blur-md transition-colors duration-quick ease-standard hover:bg-black/70 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-35";
</script>

<div class="group/shelf relative">
	<!-- svelte-ignore a11y_no_noninteractive_element_interactions: arrow-key navigation between the cards' buttons. -->
	<div
		bind:this={scroller}
		role="list"
		aria-label="Now playing and up next"
		class="shelf flex items-end gap-5 overflow-x-auto px-12 pt-3 pb-4"
		class:fade-left={canLeft}
		class:fade-right={canRight}
		onscroll={measure}
		onkeydown={key}
		ondragover={(e) => drag.from !== null && e.preventDefault()}
		ondrop={(e) => drag.drop(e)}
	>
		<!-- Now -->
		{#if player.track}
			<div role="listitem" data-card data-index={player.index} class="now group/card flex shrink-0 flex-col gap-3">
				<div class="relative">
					<div
						class="pointer-events-none absolute -inset-6 rounded-[40px] opacity-70 blur-3xl"
						style:background-image="radial-gradient(closest-side, {palette.vividAlpha(0.55)}, transparent)"
						aria-hidden="true"
					></div>
					<div class="relative overflow-hidden rounded-2xl shadow-[0_24px_60px_-10px_rgb(0_0_0/0.65)]">
						<CoverArt seed={coverSeed(player.track)} class="size-(--big)" />
						<button
							type="button"
							data-primary
							class="absolute inset-0 grid place-items-center bg-black/0 text-white transition-colors duration-quick ease-standard group-hover/card:bg-black/25 focus-visible:bg-black/25 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
							aria-label={player.playing ? `Pause ${player.track.title}` : `Play ${player.track.title}`}
							onclick={() => player.togglePlayPause()}
						>
							<span
								class="grid size-16 scale-90 place-items-center rounded-full bg-white/90 text-black opacity-0 shadow-xl transition-[opacity,scale] duration-base ease-emphasized group-hover/card:scale-100 group-hover/card:opacity-100 group-focus-within/card:scale-100 group-focus-within/card:opacity-100"
							>
								{#if player.playing}<Pause class="size-6 fill-current" />{:else}<Play class="size-6 translate-x-0.5 fill-current" />{/if}
							</span>
						</button>
						<span
							class="pointer-events-none absolute top-3 left-3 flex items-center gap-1.5 rounded-full bg-black/55 px-2.5 py-1 text-[11px] font-semibold tracking-[0.12em] text-white uppercase backdrop-blur-md"
						>
							<PlayingBars animate={player.playing} />
							Now
						</span>
						<!-- Progress, along the cover's bottom edge. -->
						<span class="pointer-events-none absolute inset-x-0 bottom-0 h-1 bg-black/40">
							<span class="block h-full bg-white" style:width="{player.progress * 100}%"></span>
						</span>
					</div>
				</div>
				<div class="flex w-(--big) min-w-0 flex-col gap-0.5">
					<span class="truncate text-xl leading-tight font-bold tracking-[-0.01em]">{player.track.title}</span>
					<span class="truncate text-sm text-muted-foreground">{player.track.artist}</span>
					<span class="text-xs text-muted-foreground tabular-nums">{formatTime(remainingSecs)} left</span>
				</div>
			</div>
		{/if}

		{#each cards as card, k (card.track.id)}
			{@const dropHere = drag.before === card.index && drag.from !== card.index && drag.from !== card.index - 1}
			{@const dropAfter = k === cards.length - 1 && drag.before === card.index + 1 && drag.from !== card.index}
			<div
				role="listitem"
				data-card
				data-index={card.index}
				draggable="true"
				class="group/card relative flex shrink-0 cursor-grab flex-col gap-3 transition-opacity duration-quick ease-standard active:cursor-grabbing"
				class:opacity-40={drag.from === card.index}
				ondragstart={(e) => drag.start(e, card.index)}
				ondragover={(e) => drag.over(e, card.index, "x")}
				ondragend={() => drag.end()}
			>
				{#if dropHere}
					<span class="drop -left-3"></span>
				{/if}
				{#if dropAfter}
					<span class="drop -right-3"></span>
				{/if}
				<div class="relative overflow-hidden rounded-xl shadow-[0_16px_40px_-12px_rgb(0_0_0/0.6)]">
					<CoverArt seed={coverSeed(card.track)} class="size-(--small)" />
					<button
						type="button"
						data-primary
						data-qid={card.track.id}
						class="absolute inset-0 bg-gradient-to-t from-black/70 via-black/10 to-black/30 opacity-0 transition-opacity duration-quick ease-standard group-hover/card:opacity-100 group-focus-within/card:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none focus-visible:ring-inset"
						aria-label="Play {card.track.title} now"
						aria-keyshortcuts="Alt+ArrowLeft Alt+ArrowRight"
						onclick={() => player.jumpTo(card.index)}
					>
						<span class="absolute bottom-2.5 left-2.5 grid size-10 place-items-center rounded-full bg-white/90 text-black shadow-lg">
							<Play class="size-4 translate-x-px fill-current" />
						</span>
					</button>
					<!-- Actions over the cover; shown with the scrim. -->
					<div
						class="absolute top-2 right-2 flex gap-1 opacity-0 transition-opacity duration-quick ease-standard group-hover/card:opacity-100 group-focus-within/card:opacity-100"
					>
						<button
							type="button"
							class={action}
							aria-label="Play {card.track.title} next"
							disabled={card.index === player.index + 1}
							onclick={() => player.playNext(card.index)}
						>
							<ListStart class="size-4" />
							<Tip label="Play next" />
						</button>
						<button type="button" class={action} aria-label="Remove {card.track.title} from the queue" onclick={() => player.removeAt(card.index)}>
							<X class="size-4" />
							<Tip label="Remove" />
						</button>
					</div>
					<div
						class="absolute right-2 bottom-2.5 flex gap-1 opacity-0 transition-opacity duration-quick ease-standard group-hover/card:opacity-100 group-focus-within/card:opacity-100"
					>
						<button
							type="button"
							class={action}
							aria-label="Move {card.track.title} earlier"
							disabled={card.index === player.index + 1}
							onclick={() => nudge(card.index, -1)}
						>
							<ChevronLeft class="size-4" />
							<Tip label="Move earlier" keys={["Alt", "←"]} />
						</button>
						<button
							type="button"
							class={action}
							aria-label="Move {card.track.title} later"
							disabled={card.index === player.queue.length - 1}
							onclick={() => nudge(card.index, 1)}
						>
							<ChevronRight class="size-4" />
							<Tip label="Move later" keys={["Alt", "→"]} />
						</button>
					</div>
				</div>
				<div class="flex w-(--small) min-w-0 flex-col gap-0.5">
					<span class="truncate text-[15px] leading-tight font-semibold">{card.track.title}</span>
					<span class="truncate text-[13px] text-muted-foreground">{card.track.artist}</span>
					<span class="text-xs text-muted-foreground tabular-nums">{startsIn(card.startsInSecs)}</span>
				</div>
			</div>
		{:else}
			<!-- Nothing up next. -->
			<div role="listitem" class="flex shrink-0 flex-col gap-3">
				<div
					class="grid size-(--small) place-items-center rounded-xl border border-dashed border-foreground/20 bg-foreground/[0.03] p-5 text-center"
				>
					<div class="flex flex-col items-center gap-3">
						<ListEnd class="size-7 text-muted-foreground" />
						<p class="text-sm leading-snug font-semibold">Nothing up next</p>
						<p class="text-xs leading-snug text-muted-foreground">
							{player.repeat === "all" ? "The queue starts over after this track." : "Playback stops after this track."}
						</p>
						{#if player.repeat === "off"}
							<button
								type="button"
								class="flex h-8 items-center gap-1.5 rounded-full border border-border bg-foreground/[0.06] px-3 text-xs font-medium transition-colors duration-quick ease-standard hover:bg-foreground/12 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
								onclick={() => (player.repeat = "all")}
							>
								<Repeat class="size-3.5" />
								Repeat the queue
							</button>
						{/if}
					</div>
				</div>
				<div class="h-[3.75rem]"></div>
			</div>
		{/each}
	</div>

	<!-- Page buttons for a pointer without a sideways wheel. -->
	{#if canLeft}
		<button
			type="button"
			class="absolute top-[calc(50%-2.5rem)] left-3 grid size-10 place-items-center rounded-full border border-border bg-background/70 text-foreground opacity-0 shadow-lg backdrop-blur-md transition-opacity duration-quick ease-standard group-hover/shelf:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			aria-label="Scroll back"
			tabindex="-1"
			onclick={() => page(-1)}
		>
			<ChevronLeft class="size-5" />
		</button>
	{/if}
	{#if canRight}
		<button
			type="button"
			class="absolute top-[calc(50%-2.5rem)] right-3 grid size-10 place-items-center rounded-full border border-border bg-background/70 text-foreground opacity-0 shadow-lg backdrop-blur-md transition-opacity duration-quick ease-standard group-hover/shelf:opacity-100 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			aria-label="Scroll forward"
			tabindex="-1"
			onclick={() => page(1)}
		>
			<ChevronRight class="size-5" />
		</button>
	{/if}
</div>

<style>
	.shelf {
		scrollbar-width: none;
		--mask-l: black;
		--mask-r: black;
		mask-image: linear-gradient(to right, var(--mask-l), black 48px, black calc(100% - 48px), var(--mask-r));
	}

	.fade-left {
		--mask-l: transparent;
	}

	.fade-right {
		--mask-r: transparent;
	}

	.drop {
		position: absolute;
		top: 0;
		width: 3px;
		height: var(--small);
		border-radius: 999px;
		background: white;
		box-shadow: 0 0 14px 2px rgb(255 255 255 / 0.55);
	}
</style>
