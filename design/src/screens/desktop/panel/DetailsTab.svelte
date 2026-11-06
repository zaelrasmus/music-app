<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import { cubicOut } from "svelte/easing";
	import { coverSeed, hash } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import { rightPanel } from "./right-panel.svelte";
	import SoundSections from "./sound/SoundSections.svelte";

	/**
	 * The panel's Details tab: the playing track's cover, large, then what the
	 * library knows about it. The lab has no tags or play counts, so format,
	 * plays and date added are fixed fakes derived from the track.
	 *
	 * With the lab's "Sound: In Details" (S24c) the Sound stack moves here, as
	 * a collapsible section under the facts: the track first, its sound on
	 * request. Closed by default and remembered (`rightPanel.soundOpen`);
	 * closed, the stack is not mounted, so nothing draws. Same column, same
	 * scroll, no card or line around it (L9-L11): one generous gap sets it
	 * apart from the facts.
	 */

	const FORMATS = ["FLAC · 44.1 kHz · 16-bit", "FLAC · 96 kHz · 24-bit", "MP3 · 320 kbps", "Opus · 160 kbps", "AAC · 256 kbps"];

	const track = $derived(player.track);
	/** The lab's albums end in their year: "Low Tide (1997)". */
	const albumParts = $derived(track ? /^(.*) \((\d{4})\)$/.exec(track.album) : null);
	const album = $derived(albumParts?.[1] ?? track?.album ?? "");
	const year = $derived(albumParts?.[2] ?? null);

	const facts = $derived.by(() => {
		if (!track) return null;
		const h = hash(`${track.id}::details`);
		const addedDays = h % 400;
		return {
			format: FORMATS[h % FORMATS.length],
			plays: (h >>> 8) % 120,
			added: addedDays === 0 ? "Today" : addedDays === 1 ? "Yesterday" : `${addedDays} days ago`,
		};
	});

	/** `duration-base`; the open/close reads as one short unfold, none with reduced motion. */
	const REVEAL_MS = 200;

	/** Height and opacity together, so the stack fades in as it unfolds instead of being cut. */
	function reveal(node: HTMLElement) {
		const height = node.offsetHeight;
		return {
			duration: reducedMotion.current ? 0 : REVEAL_MS,
			easing: cubicOut,
			css: (t: number) => `overflow: hidden; height: ${t * height}px; opacity: ${t}`,
		};
	}
</script>

<div class="h-full overflow-y-auto px-4 pt-4 pb-8">
	{#if track && facts}
		<CoverArt seed={coverSeed(track)} class="aspect-square w-full rounded-xl" />

		<div class="mt-4 flex flex-col gap-0.5">
			<h3 class="text-[19px] leading-tight font-bold tracking-[-0.01em]">{track.title}</h3>
			<p class="text-[13px] text-muted-foreground">{track.artist}</p>
		</div>

		<dl class="mt-5 grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-[13px]">
			<dt class="text-muted-foreground">Album</dt>
			<dd class="truncate">{album}</dd>
			{#if year}
				<dt class="text-muted-foreground">Year</dt>
				<dd class="tabular-nums">{year}</dd>
			{/if}
			<dt class="text-muted-foreground">Length</dt>
			<dd class="tabular-nums">{formatTime(track.durationSecs)}</dd>
			<dt class="text-muted-foreground">Format</dt>
			<dd>{facts.format}</dd>
			<dt class="text-muted-foreground">Plays</dt>
			<dd class="tabular-nums">{facts.plays === 0 ? "Never" : facts.plays}</dd>
			<dt class="text-muted-foreground">Added</dt>
			<dd>{facts.added}</dd>
		</dl>

		{#if rightPanel.soundPlace === "details"}
			<section class="mt-10" aria-labelledby="details-sound-toggle">
				<!-- The panel's quiet heading, made a full-width button: the whole row toggles. -->
				<button
					type="button"
					id="details-sound-toggle"
					class="flex h-8 w-full items-center justify-between rounded-md text-left text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase transition-colors duration-quick ease-standard hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
					aria-expanded={rightPanel.soundOpen}
					aria-controls="details-sound"
					onclick={() => (rightPanel.soundOpen = !rightPanel.soundOpen)}
				>
					Sound
					<ChevronDown
						class="size-3.5 transition-[opacity,rotate] duration-quick ease-standard {rightPanel.soundOpen
							? 'rotate-180'
							: ''}"
						aria-hidden="true"
					/>
				</button>
				<!-- Always present, so `aria-controls` points at something while closed. -->
				<div id="details-sound">
					{#if rightPanel.soundOpen}
						<div class="pt-4" transition:reveal>
							<SoundSections />
						</div>
					{/if}
				</div>
			</section>
		{/if}
	{:else}
		<p class="py-6 text-center text-[13px] text-muted-foreground">Nothing playing.</p>
	{/if}
</div>
