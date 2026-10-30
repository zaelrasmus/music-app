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
	import ScrubBar from "../../shared/ScrubBar.svelte";
	import WaveformSeek from "./WaveformSeek.svelte";

	/**
	 * The full-width transport: the controls on the left, the waveform seek
	 * with elapsed / total / remaining times in the middle, volume on the
	 * right. Labels and the repeat cycle follow the desktop player bar.
	 */

	let { dim }: { dim: boolean } = $props();

	const repeatLabel = $derived(
		player.repeat === "one"
			? "Repeat this track"
			: player.repeat === "all"
				? "Repeat the playlist"
				: "Repeat off — the playlist stops at the end",
	);
	const volume = $derived(player.muted ? 0 : player.volume);

	const ghost =
		"relative grid size-9 shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40";
	const on = "text-foreground";
	const off = "text-muted-foreground hover:text-foreground";
</script>

<footer
	class="relative z-10 flex h-[clamp(4.75rem,11cqh,5.75rem)] items-center gap-[clamp(1rem,2.4cqw,2.25rem)] border-t border-border/70 bg-background/60 px-6"
>
	<div class="flex shrink-0 items-center gap-1.5 transition-opacity duration-slow ease-standard" class:opacity-40={dim}>
		<button
			type="button"
			class="{ghost} {player.shuffle ? on : off}"
			aria-label="Shuffle"
			aria-pressed={player.shuffle}
			title="Shuffle"
			onclick={() => player.toggleShuffle()}
		>
			<Shuffle class="size-4" />
			{#if player.shuffle}<span class="lit" aria-hidden="true"></span>{/if}
		</button>
		<button type="button" class="{ghost} {off}" aria-label="Previous track" title="Previous (P)" onclick={() => player.previous()}>
			<SkipBack class="size-[18px] fill-current" />
		</button>
		<button
			type="button"
			class="mx-1 grid size-12 shrink-0 place-items-center rounded-full bg-foreground text-background shadow-[0_0_0_6px_oklch(1_0_0/0.05)] transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none active:scale-95 disabled:opacity-50"
			aria-label={player.playing ? "Pause" : "Play"}
			title={player.playing ? "Pause (Space)" : "Play (Space)"}
			disabled={player.trackId === null}
			onclick={() => player.togglePlayPause()}
		>
			{#if player.playing}
				<Pause class="size-5 fill-current" />
			{:else}
				<Play class="size-5 translate-x-[1px] fill-current" />
			{/if}
		</button>
		<button type="button" class="{ghost} {off}" aria-label="Next track" title="Next (N)" onclick={() => player.next()}>
			<SkipForward class="size-[18px] fill-current" />
		</button>
		<button
			type="button"
			class="{ghost} {player.repeat !== 'off' ? on : off}"
			aria-label={repeatLabel}
			title={repeatLabel}
			aria-pressed={player.repeat !== "off"}
			onclick={() => player.cycleRepeat()}
		>
			{#if player.repeat === "one"}
				<Repeat1 class="size-4" />
			{:else}
				<Repeat class="size-4" />
			{/if}
			{#if player.repeat !== "off"}<span class="lit" aria-hidden="true"></span>{/if}
		</button>
	</div>

	<div class="flex min-w-0 flex-1 items-center gap-4">
		<div class="flex w-14 shrink-0 flex-col items-end font-mono leading-none tabular-nums">
			<span class="text-[15px] text-foreground">{formatTime(player.positionSecs)}</span>
			<span class="mt-1.5 text-[9.5px] tracking-[0.14em] text-muted-foreground uppercase">Elapsed</span>
		</div>
		<WaveformSeek />
		<div class="flex w-14 shrink-0 flex-col items-start font-mono leading-none tabular-nums">
			<span class="text-[15px] text-foreground">{formatTime(player.durationSecs)}</span>
			<span class="mt-1.5 text-[9.5px] tracking-[0.14em] whitespace-nowrap text-muted-foreground">
				−{formatTime(Math.max(player.durationSecs - player.positionSecs, 0))}
			</span>
		</div>
	</div>

	<div class="flex shrink-0 items-center gap-2 transition-opacity duration-slow ease-standard" class:opacity-40={dim}>
		<button
			type="button"
			class="{ghost} {off}"
			aria-label={player.muted ? "Unmute" : "Mute"}
			title={player.muted ? "Unmute (M)" : "Mute (M)"}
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
		<ScrubBar class="w-[clamp(5rem,8cqw,7.5rem)] shrink-0" compact value={volume} max={1} label="Volume" onScrub={(v) => player.setVolume(v)} />
		<span class="w-8 text-right font-mono text-[11px] text-muted-foreground tabular-nums">{Math.round(volume * 100)}</span>
	</div>
</footer>

<style>
	/* A small lit dot under a toggled control, like a hardware switch's LED. */
	.lit {
		position: absolute;
		bottom: 3px;
		left: 50%;
		width: 3px;
		height: 3px;
		margin-left: -1.5px;
		border-radius: 999px;
		background: var(--vivid);
		box-shadow: 0 0 6px var(--vivid-glow);
	}
</style>
