<script lang="ts">
	import { lyricsFor } from "../../../data/lyrics";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import InstrumentalState from "./InstrumentalState.svelte";
	import SyncedLyrics from "./SyncedLyrics.svelte";
	import UnsyncedLyrics from "./UnsyncedLyrics.svelte";

	/** Lyrics mode: picks the design for the lyrics' kind and credits the source. */
	let { idle, palette }: { idle: boolean; palette: Palette } = $props();

	const lyrics = $derived(
		player.track ? lyricsFor(player.track, fullscreen.lyricsState === "auto" ? undefined : fullscreen.lyricsState) : null,
	);
</script>

{#if !lyrics || lyrics.kind === "instrumental"}
	<InstrumentalState {palette} />
{:else}
	{#key player.trackId}
		{#if lyrics.kind === "synced"}
			<SyncedLyrics lines={lyrics.lines} {palette} />
		{:else}
			<UnsyncedLyrics lines={lyrics.lines} />
		{/if}
	{/key}
	<p
		class="pointer-events-none absolute top-[46px] left-6 text-xs text-muted-foreground transition-opacity duration-slow ease-standard"
		class:opacity-0={idle}
	>
		Lyrics from {lyrics.origin}
	</p>
{/if}
