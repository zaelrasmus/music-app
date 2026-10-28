<script lang="ts">
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import type { Track } from "../../data/tracks";
	import CoverArt from "../shared/CoverArt.svelte";
	import PlayingBars from "../shared/PlayingBars.svelte";
	import ListRow from "./ListRow.svelte";

	/**
	 * A library track (`TrackRow` in `TrackRows.kt`): 40dp cover, title,
	 * "artist · album", duration, menu. Tapping plays the list from here.
	 * The playing mark on the cover is the lab's addition; the Android row
	 * has none today.
	 */
	interface Props {
		track: Track;
		queueIds: number[];
		index: number;
		contextName?: string;
	}

	let { track, queueIds, index, contextName = "your library" }: Props = $props();

	const isCurrent = $derived(player.isCurrent(track.id));

	function play() {
		if (isCurrent) player.togglePlayPause();
		else player.playQueue(queueIds, index, contextName);
	}
</script>

<ListRow
	title={track.title}
	subtitle="{track.artist} · {track.album}"
	trailing={formatTime(track.durationSecs)}
	onclick={play}
>
	{#snippet leading()}
		<span class="relative shrink-0">
			<CoverArt seed={coverSeed(track)} class="size-10 rounded-sm" glyph={false} />
			{#if isCurrent}
				<span class="absolute inset-0 grid place-items-center rounded-sm bg-black/55 text-white">
					<PlayingBars animate={player.playing} />
				</span>
			{/if}
		</span>
	{/snippet}
</ListRow>
