<script lang="ts">
	import ChevronDown from "@lucide/svelte/icons/chevron-down";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import Repeat from "@lucide/svelte/icons/repeat";
	import Repeat1 from "@lucide/svelte/icons/repeat-1";
	import Shuffle from "@lucide/svelte/icons/shuffle";
	import SkipBack from "@lucide/svelte/icons/skip-back";
	import SkipForward from "@lucide/svelte/icons/skip-forward";
	import Volume2 from "@lucide/svelte/icons/volume-2";
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import CoverArt from "../shared/CoverArt.svelte";
	import Slider from "./Slider.svelte";

	/**
	 * The full player (`FullPlayer.kt`): close and queue on top, then the
	 * artwork, title and artist, the seek bar, the transport row and volume,
	 * centred in the space between.
	 *
	 * In the app it is a navigation destination over the tabs. Here it is a
	 * sheet that slides up from the bottom when opened (`duration-slow`,
	 * `ease-emphasized`) and back down when closed (`duration-base`,
	 * `ease-accelerate`). It stays mounted, off screen and inert, while closed.
	 */
	let { open, onClose }: { open: boolean; onClose: () => void } = $props();

	const icon =
		"grid size-12 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard active:bg-foreground/10";
	const toggle = (on: boolean) => (on ? "text-primary" : "text-muted-foreground");
</script>

<section
	class="absolute inset-0 z-20 flex flex-col bg-background transition-transform will-change-transform {open
		? 'translate-y-0 duration-slow ease-emphasized'
		: 'translate-y-full duration-base ease-accelerate'}"
	style:padding="var(--safe-top, 0px) var(--safe-right, 0px) var(--safe-bottom, 0px) var(--safe-left, 0px)"
	aria-label="Now playing"
	aria-hidden={!open}
	inert={!open}
>
	<div class="flex min-h-0 flex-1 flex-col items-center px-6">
		<div class="flex w-full">
			<button type="button" class={icon} aria-label="Close the player" onclick={onClose}>
				<ChevronDown class="size-6" />
			</button>
			<span class="flex-1"></span>
			<button type="button" class={icon} aria-label="Queue">
				<ListMusic class="size-6" />
			</button>
		</div>

		<span class="flex-1"></span>

		{#if player.track}
			<CoverArt seed={coverSeed(player.track)} class="aspect-square w-[min(280px,100%)] rounded-2xl" />
			<h2 class="mt-6 line-clamp-2 text-center text-2xl">{player.track.title}</h2>
			<p class="truncate text-center text-base font-medium text-muted-foreground">{player.track.artist}</p>
		{/if}

		<div class="mt-4 w-full">
			<Slider value={player.positionSecs} max={Math.max(player.durationSecs, 1)} label="Seek" onChange={(v) => player.seek(v)} />
			<div class="flex text-xs font-medium tabular-nums">
				<span>{formatTime(player.positionSecs)}</span>
				<span class="flex-1"></span>
				<span>{formatTime(player.durationSecs)}</span>
			</div>
		</div>

		<div class="mt-2 flex w-full items-center justify-between">
			<button
				type="button"
				class="{icon} {toggle(player.shuffle)}"
				aria-label="Shuffle"
				aria-pressed={player.shuffle}
				onclick={() => player.toggleShuffle()}
			>
				<Shuffle class="size-6" />
			</button>
			<button type="button" class={icon} aria-label="Previous" onclick={() => player.previous()}>
				<SkipBack class="size-9 fill-current" />
			</button>
			<button
				type="button"
				class="grid size-18 place-items-center rounded-full bg-primary text-primary-foreground transition-transform duration-quick ease-standard active:scale-95"
				aria-label={player.playing ? "Pause" : "Play"}
				onclick={() => player.togglePlayPause()}
			>
				{#if player.playing}
					<Pause class="size-9 fill-current" />
				{:else}
					<Play class="size-9 translate-x-0.5 fill-current" />
				{/if}
			</button>
			<button type="button" class={icon} aria-label="Next" onclick={() => player.next()}>
				<SkipForward class="size-9 fill-current" />
			</button>
			<button
				type="button"
				class="{icon} {toggle(player.repeat !== 'off')}"
				aria-label="Repeat {player.repeat}"
				onclick={() => player.cycleRepeat()}
			>
				{#if player.repeat === "one"}
					<Repeat1 class="size-6" />
				{:else}
					<Repeat class="size-6" />
				{/if}
			</button>
		</div>

		<div class="mt-4 flex w-full items-center gap-3">
			<Volume2 class="size-6 shrink-0 text-muted-foreground" />
			<Slider
				class="flex-1"
				value={player.muted ? 0 : player.volume}
				max={1}
				label="Volume"
				onChange={(v) => player.setVolume(v)}
			/>
		</div>

		<span class="flex-1"></span>
	</div>
</section>
