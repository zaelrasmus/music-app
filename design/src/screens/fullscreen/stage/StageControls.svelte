<script lang="ts">
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import Repeat from "@lucide/svelte/icons/repeat";
	import Repeat1 from "@lucide/svelte/icons/repeat-1";
	import Shuffle from "@lucide/svelte/icons/shuffle";
	import SkipBack from "@lucide/svelte/icons/skip-back";
	import SkipForward from "@lucide/svelte/icons/skip-forward";
	import Volume1 from "@lucide/svelte/icons/volume-1";
	import Volume2 from "@lucide/svelte/icons/volume-2";
	import VolumeX from "@lucide/svelte/icons/volume-x";
	import { formatTime } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import StageSlider from "./StageSlider.svelte";

	/**
	 * Seek with both times, the transport and the volume. Split layout: a
	 * column as wide as the cover, volume on its own quiet row. Centred
	 * (visualizer): a wider bar near the bottom, volume at the right end of
	 * the transport row. `hidden` fades the transport and volume (idle);
	 * `hideSeek` also fades the seek row.
	 */
	interface Props {
		centred: boolean;
		hidden: boolean;
		hideSeek: boolean;
	}

	let { centred, hidden, hideSeek }: Props = $props();

	const volume = $derived(player.muted ? 0 : player.volume);
	const repeatLabel = $derived(
		player.repeat === "one"
			? "Repeat this track"
			: player.repeat === "all"
				? "Repeat the playlist"
				: "Repeat off — the playlist stops at the end",
	);

	const ghost =
		"relative grid size-11 shrink-0 place-items-center rounded-full transition-[background-color,color,scale] duration-quick ease-standard hover:bg-foreground/10 active:scale-90 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
	const off = "text-foreground/65 hover:text-foreground";
	const fade = "transition-opacity duration-slow ease-standard";
</script>

<div
	class="flex flex-col"
	style:width={centred ? "min(36rem, 62cqw)" : "var(--stage-cover)"}
>
	<!-- Seek and times. -->
	<div data-flip="size" class="w-full {fade} {hideSeek ? 'pointer-events-none opacity-0' : 'opacity-100'}">
		<StageSlider
			value={player.positionSecs}
			max={Math.max(player.durationSecs, 1)}
			label="Seek"
			format={formatTime}
			onScrub={(v) => player.seek(v)}
		/>
		<div class="mt-0.5 flex justify-between text-xs font-medium text-muted-foreground tabular-nums">
			<span>{formatTime(player.positionSecs)}</span>
			<span>{formatTime(player.durationSecs)}</span>
		</div>
	</div>

	<div
		class="grid items-center {fade} {hidden ? 'pointer-events-none opacity-0' : 'opacity-100'} {centred
			? 'mt-1 grid-cols-[1fr_auto_1fr]'
			: 'mt-2 grid-cols-1 justify-items-center gap-3'}"
	>
		{#if centred}<span></span>{/if}

		<!-- Transport. -->
		<div data-flip class="flex items-center gap-[clamp(0.25rem,1cqw,1rem)]">
			<button
				type="button"
				class="{ghost} {player.shuffle ? 'text-foreground' : off}"
				aria-label="Shuffle"
				aria-pressed={player.shuffle}
				title="Shuffle"
				onclick={() => player.toggleShuffle()}
			>
				<Shuffle class="size-[18px]" />
				{#if player.shuffle}<span class="absolute bottom-1 size-1 rounded-full bg-foreground"></span>{/if}
			</button>

			<button type="button" class="{ghost} {off}" aria-label="Previous track" title="Previous (P)" onclick={() => player.previous()}>
				<SkipBack class="size-[22px] fill-current" />
			</button>

			<button
				type="button"
				class="grid size-16 shrink-0 place-items-center rounded-full bg-foreground text-background shadow-[0_10px_30px_-8px_oklch(0_0_0/0.6)] transition-[scale] duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-4 focus-visible:ring-offset-transparent focus-visible:outline-none active:scale-95 disabled:opacity-50"
				aria-label={player.playing ? "Pause" : "Play"}
				title={player.playing ? "Pause (Space)" : "Play (Space)"}
				disabled={player.trackId === null}
				onclick={() => player.togglePlayPause()}
			>
				{#if player.playing}
					<Pause class="size-7 fill-current" />
				{:else}
					<Play class="size-7 translate-x-[2px] fill-current" />
				{/if}
			</button>

			<button type="button" class="{ghost} {off}" aria-label="Next track" title="Next (N)" onclick={() => player.next()}>
				<SkipForward class="size-[22px] fill-current" />
			</button>

			<button
				type="button"
				class="{ghost} {player.repeat !== 'off' ? 'text-foreground' : off}"
				aria-label={repeatLabel}
				title={repeatLabel}
				aria-pressed={player.repeat !== "off"}
				onclick={() => player.cycleRepeat()}
			>
				{#if player.repeat === "one"}
					<Repeat1 class="size-[18px]" />
				{:else}
					<Repeat class="size-[18px]" />
				{/if}
				{#if player.repeat !== "off"}<span class="absolute bottom-1 size-1 rounded-full bg-foreground"></span>{/if}
			</button>
		</div>

		<!-- Volume. -->
		<div data-flip class="flex items-center gap-1.5 {centred ? 'justify-self-end' : ''}">
			<button
				type="button"
				class="grid size-8 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {off}"
				aria-label={player.muted ? "Unmute (M)" : "Mute (M)"}
				onclick={() => player.toggleMute()}
			>
				{#if volume === 0}
					<VolumeX class="size-4" />
				{:else if volume < 0.5}
					<Volume1 class="size-4" />
				{:else}
					<Volume2 class="size-4" />
				{/if}
			</button>
			<StageSlider
				class="w-24"
				compact
				value={volume}
				max={1}
				label="Volume"
				format={(v) => `${Math.round(v * 100)}%`}
				onScrub={(v) => player.setVolume(v)}
			/>
		</div>
	</div>
</div>
