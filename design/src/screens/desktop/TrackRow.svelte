<script lang="ts">
	import Ellipsis from "@lucide/svelte/icons/ellipsis";
	import Play from "@lucide/svelte/icons/play";
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import type { Track } from "../../data/tracks";
	import CoverArt from "../shared/CoverArt.svelte";
	import PlayingBars from "../shared/PlayingBars.svelte";

	/**
	 * One library row, after the app's `track-row.svelte`: cover (which is the
	 * play control), title over artist, and one fixed slot at the end holding
	 * the duration at rest and the menu dots on hover. The current row is
	 * tinted and its cover shows the playing bars.
	 */
	interface Props {
		track: Track;
		/** The list as displayed, played from this row on click. */
		queueIds: number[];
		index: number;
	}

	let { track, queueIds, index }: Props = $props();

	const isCurrent = $derived(player.isCurrent(track.id));
	const isPlaying = $derived(isCurrent && player.playing);

	function play() {
		if (isCurrent) player.togglePlayPause();
		else player.playQueue(queueIds, index);
	}
</script>

<div
	class="group/row relative rounded-lg transition-colors duration-quick ease-standard has-[:focus-visible]:ring-2 has-[:focus-visible]:ring-ring {isCurrent
		? 'bg-foreground/[0.055]'
		: 'hover:bg-foreground/[0.04]'}"
>
	<div class="flex items-center gap-3 pr-4 pl-3">
		<!-- The whole title block is the play control. -->
		<button
			type="button"
			class="flex min-w-0 flex-1 items-center gap-3 py-3 text-left focus-visible:outline-none"
			aria-label={isPlaying ? `Pause ${track.title}` : `Play ${track.title}`}
			onclick={play}
		>
			<span class="relative shrink-0">
				<CoverArt seed={coverSeed(track)} class="size-10 rounded-md" glyph={false} />

				{#if isCurrent}
					<span class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white" aria-hidden="true">
						<PlayingBars animate={isPlaying} />
					</span>
				{:else}
					<!-- The hover play overlay. -->
					<span
						class="absolute inset-0 grid place-items-center rounded-md bg-black/55 text-white opacity-0 transition-opacity duration-quick ease-standard group-hover/row:opacity-100 group-has-[:focus-visible]/row:opacity-100"
						aria-hidden="true"
					>
						<Play class="size-4 fill-current" />
					</span>
				{/if}
			</span>

			<span class="flex min-w-0 flex-1 flex-col gap-[3px]">
				<span class="truncate text-[13px] leading-tight {isCurrent ? 'font-medium' : ''}" title={track.title}>
					{track.title}
				</span>
				<span class="flex items-center gap-1.5 text-[11px] leading-tight text-muted-foreground">
					<span class="truncate">{track.artist}</span>
				</span>
			</span>
		</button>

		<!-- One slot, two things: the duration at rest, the menu over it on hover. -->
		<span class="ml-8 grid h-8 w-12 shrink-0 items-center justify-items-end">
			<span
				class="col-start-1 row-start-1 pr-2 text-right text-xs text-muted-foreground tabular-nums transition-opacity duration-quick ease-standard group-hover/row:opacity-0"
			>
				{formatTime(track.durationSecs)}
			</span>

			<span class="col-start-1 row-start-1">
				<button
					type="button"
					class="inline-grid size-8 shrink-0 place-items-center rounded-md text-muted-foreground opacity-0 transition-[color,background-color,opacity] duration-quick ease-standard group-hover/row:opacity-100 hover:bg-accent hover:text-foreground focus-visible:opacity-100"
					aria-label="More actions for {track.title}"
				>
					<Ellipsis class="size-4" />
				</button>
			</span>
		</span>
	</div>
</div>
