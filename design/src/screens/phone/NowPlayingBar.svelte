<script lang="ts">
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import SkipForward from "@lucide/svelte/icons/skip-forward";
	import { coverSeed } from "../../data/cover";
	import { player } from "../../data/player.svelte";
	import CoverArt from "../shared/CoverArt.svelte";

	/**
	 * The mini player docked above the navigation (`NowPlayingBar.kt`): a 2dp
	 * progress line on top, then cover, title over artist, queue, play/pause
	 * and next. Tapping anywhere else opens the full player.
	 */
	let { onOpen }: { onOpen: () => void } = $props();

	const icon =
		"grid size-12 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard active:bg-foreground/10";
</script>

{#if player.track}
	<div
		class="flex shrink-0 flex-col bg-card transition-colors duration-quick ease-standard active:bg-muted"
		role="button"
		tabindex="0"
		aria-label="Open the player"
		onclick={onOpen}
		onkeydown={(e) => {
			if (e.key === "Enter" || e.key === " ") onOpen();
		}}
	>
		<div class="h-0.5 w-full bg-muted">
			<div class="h-full bg-primary" style:width="{player.progress * 100}%"></div>
		</div>
		<div class="flex items-center gap-3 px-3 py-2">
			<CoverArt seed={coverSeed(player.track)} class="size-11 rounded-sm" />
			<div class="flex min-w-0 flex-1 flex-col">
				<span class="truncate text-base">{player.track.title}</span>
				<span class="truncate text-sm text-muted-foreground">{player.track.artist}</span>
			</div>
			<button type="button" class={icon} aria-label="Queue" onclick={(e) => e.stopPropagation()}>
				<ListMusic class="size-6" />
			</button>
			<button
				type="button"
				class={icon}
				aria-label={player.playing ? "Pause" : "Play"}
				onclick={(e) => {
					e.stopPropagation();
					player.togglePlayPause();
				}}
			>
				{#if player.playing}
					<Pause class="size-6 fill-current" />
				{:else}
					<Play class="size-6 fill-current" />
				{/if}
			</button>
			<button
				type="button"
				class={icon}
				aria-label="Next"
				onclick={(e) => {
					e.stopPropagation();
					player.next();
				}}
			>
				<SkipForward class="size-6 fill-current" />
			</button>
		</div>
	</div>
{/if}
