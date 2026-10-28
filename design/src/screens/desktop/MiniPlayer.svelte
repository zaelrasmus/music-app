<script lang="ts">
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import SkipBack from "@lucide/svelte/icons/skip-back";
	import SkipForward from "@lucide/svelte/icons/skip-forward";
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import CoverArt from "../shared/CoverArt.svelte";

	/*
	 * The mini player extra window (about 360 x 120): cover, title and artist,
	 * previous / play / next, and a thin progress line along the bottom.
	 * Driven by the same fake player as the main window, so both stay in sync.
	 * Paints `--window-surface` when the stage sets one, `--card` otherwise.
	 */

	const ghost =
		"grid size-8 shrink-0 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground";
</script>

<div
	class="relative flex h-full w-full items-center gap-3 overflow-hidden px-3 text-card-foreground"
	style:background="var(--window-surface, var(--card))"
	style:padding-top="var(--lab-titlebar-height, 0px)"
>
	{#if player.track}
		<CoverArt seed={coverSeed(player.track)} class="size-[76px] rounded-lg" />

		<div class="flex min-w-0 flex-1 flex-col gap-1.5">
			<div class="flex min-w-0 flex-col gap-0.5">
				<span class="truncate text-[13px] leading-tight font-medium">{player.track.title}</span>
				<span class="truncate text-xs leading-tight text-muted-foreground">{player.track.artist}</span>
			</div>

			<div class="flex items-center gap-1">
				<button type="button" class={ghost} aria-label="Previous track" onclick={() => player.previous()}>
					<SkipBack class="size-4 fill-current" />
				</button>
				<button
					type="button"
					class="grid size-8 shrink-0 place-items-center rounded-full bg-foreground text-background transition-transform duration-quick ease-standard hover:scale-105 active:scale-95"
					aria-label={player.playing ? "Pause" : "Play"}
					onclick={() => player.togglePlayPause()}
				>
					{#if player.playing}
						<Pause class="size-3.5 fill-current" />
					{:else}
						<Play class="size-3.5 translate-x-[1px] fill-current" />
					{/if}
				</button>
				<button type="button" class={ghost} aria-label="Next track" onclick={() => player.next()}>
					<SkipForward class="size-4 fill-current" />
				</button>
				<span class="ml-auto text-[11px] text-muted-foreground tabular-nums">
					{formatTime(player.positionSecs)} / {formatTime(player.durationSecs)}
				</span>
			</div>
		</div>
	{:else}
		<span class="text-[13px] text-muted-foreground">Nothing playing</span>
	{/if}

	<!-- The thin progress line. -->
	<div class="absolute inset-x-0 bottom-0 h-[3px] bg-muted">
		<div class="h-full bg-foreground/55" style:width="{player.progress * 100}%"></div>
	</div>
</div>
