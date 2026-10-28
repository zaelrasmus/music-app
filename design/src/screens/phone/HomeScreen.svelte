<script lang="ts">
	import { library } from "../../data/tracks";
	import TrackItem from "./TrackItem.svelte";

	/** The home tab (`HomeScreen.kt`): recently played. Faked as a slice of the library. */
	const recent = library.filter((_, i) => i % 7 === 3).slice(0, 20);
	const ids = recent.map((t) => t.id);
</script>

<h1 class="px-4 pb-1 text-base font-medium" style:padding-top="calc(var(--safe-top, 0px) + 1rem)">
	Recently played
</h1>
{#each recent as track, i (track.id)}
	<TrackItem {track} queueIds={ids} index={i} contextName="recently played" />
{/each}
