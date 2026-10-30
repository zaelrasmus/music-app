<script lang="ts">
	import Heart from "@lucide/svelte/icons/heart";
	import Minimize2 from "@lucide/svelte/icons/minimize-2";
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
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import ScrubBar from "../../shared/ScrubBar.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import DockSeek from "./DockSeek.svelte";
	import { glass, immersive } from "./immersive.svelte";
	import ModeSwitch from "./ModeSwitch.svelte";
	import ScenePicker from "./ScenePicker.svelte";
	import Tip from "./Tip.svelte";

	/**
	 * The one piece of chrome: a floating glass dock, bottom centre. What is
	 * playing on the left, transport between the two times in the middle,
	 * volume, the scene picker (visualizer only), the modes and exit on the
	 * right; the seek is the dock's top edge. When the viewer goes idle it
	 * slides down out of the window (a slide, never a fade: a frosted surface
	 * must not change opacity natively, REPLICATION.md "Backdrop blur") and
	 * comes back on any movement or key. With reduced motion it fades instead.
	 * A control focused from the keyboard keeps it up (`data-keep-awake`).
	 */
	let { idle, palette, panelId }: { idle: boolean; palette: Palette; panelId: string } = $props();

	const volume = $derived(player.muted ? 0 : player.volume);
	const liked = $derived(player.trackId !== null && immersive.liked.has(player.trackId));
	const repeatLabel = $derived(
		player.repeat === "one" ? "Repeat this track" : player.repeat === "all" ? "Repeat the playlist" : "Repeat off",
	);

	const ghost =
		"group/tip relative grid size-9 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-accent focus-visible:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
	const on = "text-foreground";
	const off = "text-muted-foreground hover:text-foreground";
</script>

<div
	class="pointer-events-none absolute inset-x-0 bottom-0 z-20 flex justify-center pb-6 transition-[translate,opacity] ease-emphasized {idle
		? 'duration-[700ms]'
		: 'duration-slow'}"
	style:translate={idle && !reducedMotion.current ? "0 calc(100% + 24px)" : "0 0"}
	style:opacity={idle && reducedMotion.current ? 0 : 1}
>
	<div
		data-keep-awake
		class="@container/dock pointer-events-auto relative w-[min(1180px,calc(100%-48px))] rounded-[22px] {glass}"
	>
		<DockSeek {palette} />

		<div class="grid h-[72px] grid-cols-[minmax(0,1fr)_auto_minmax(max-content,1fr)] items-center gap-4 px-3">
			<!-- Left: what is playing. -->
			<div class="flex min-w-0 items-center gap-3">
				{#if player.track}
					<CoverArt seed={coverSeed(player.track)} glyph={false} class="size-11 rounded-[10px] shadow-md" />
					<div class="flex min-w-0 flex-col">
						<div class="flex min-w-0 items-center gap-1">
							<span class="truncate text-sm leading-tight font-semibold">{player.track.title}</span>
							<button
								type="button"
								class="group/tip relative grid size-7 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {liked
									? 'text-foreground'
									: 'text-muted-foreground hover:text-foreground'}"
								aria-label={liked ? "Remove from Liked" : "Add to Liked"}
								aria-pressed={liked}
								onclick={() => player.trackId !== null && immersive.toggleLike(player.trackId)}
							>
								<Heart class="size-3.5 transition-transform duration-quick ease-emphasized {liked ? 'scale-110 fill-current' : ''}" />
								<Tip label={liked ? "Liked" : "Like"} />
							</button>
						</div>
						<span class="truncate text-xs leading-tight text-muted-foreground">{player.track.artist}</span>
					</div>
				{:else}
					<span class="text-sm text-muted-foreground">Nothing playing</span>
				{/if}
			</div>

			<!-- Centre: transport between the two times. -->
			<div class="flex items-center gap-1">
				<span class="w-10 text-right text-[11px] text-muted-foreground tabular-nums">{formatTime(player.positionSecs)}</span>
				<button
					type="button"
					class="{ghost} {player.shuffle ? on : off}"
					aria-label="Shuffle"
					aria-pressed={player.shuffle}
					onclick={() => player.toggleShuffle()}
				>
					<Shuffle class="size-4" />
					{#if player.shuffle}<span class="absolute bottom-1 size-1 rounded-full bg-current"></span>{/if}
					<Tip label={player.shuffle ? "Shuffle on" : "Shuffle"} />
				</button>
				<button type="button" class="{ghost} {off}" aria-label="Previous track" onclick={() => player.previous()}>
					<SkipBack class="size-[18px] fill-current" />
					<Tip label="Previous" keys={["P"]} />
				</button>
				<button
					type="button"
					class="group/tip relative mx-1 grid size-11 shrink-0 place-items-center rounded-full bg-foreground text-background shadow-[0_6px_20px_rgb(0_0_0/0.35)] transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none active:scale-95 disabled:opacity-50"
					aria-label={player.playing ? "Pause" : "Play"}
					disabled={player.trackId === null}
					onclick={() => player.togglePlayPause()}
				>
					{#if player.playing}
						<Pause class="size-[18px] fill-current" />
					{:else}
						<Play class="size-[18px] translate-x-[1px] fill-current" />
					{/if}
					<Tip label={player.playing ? "Pause" : "Play"} keys={["Space"]} />
				</button>
				<button type="button" class="{ghost} {off}" aria-label="Next track" onclick={() => player.next()}>
					<SkipForward class="size-[18px] fill-current" />
					<Tip label="Next" keys={["N"]} />
				</button>
				<button
					type="button"
					class="{ghost} {player.repeat !== 'off' ? on : off}"
					aria-label={repeatLabel}
					aria-pressed={player.repeat !== "off"}
					onclick={() => player.cycleRepeat()}
				>
					{#if player.repeat === "one"}
						<Repeat1 class="size-4" />
					{:else}
						<Repeat class="size-4" />
					{/if}
					{#if player.repeat !== "off"}<span class="absolute bottom-1 size-1 rounded-full bg-current"></span>{/if}
					<Tip label={repeatLabel} />
				</button>
				<span class="w-10 text-[11px] text-muted-foreground tabular-nums">{formatTime(player.durationSecs)}</span>
			</div>

			<!-- Right: volume, scene, modes, exit. -->
			<div class="flex min-w-0 items-center justify-end gap-1.5">
				<div class="group/volume flex items-center">
					<button
						type="button"
						class="{ghost} {off}"
						aria-label={player.muted ? "Unmute" : "Mute"}
						onclick={() => player.toggleMute()}
					>
						{#if volume === 0}
							<VolumeX class="size-4" />
						{:else if volume < 0.5}
							<Volume1 class="size-4" />
						{:else}
							<Volume2 class="size-4" />
						{/if}
						<Tip label={player.muted ? "Unmute" : "Mute"} keys={["M"]} />
					</button>
					<!-- Always shown on a wide dock; on a narrow one it opens on hover or focus. -->
					<div
						class="w-0 overflow-hidden transition-[width] duration-base ease-standard group-focus-within/volume:w-[88px] group-hover/volume:w-[88px] @min-[1040px]/dock:w-[88px]"
					>
						<ScrubBar class="mx-1 w-[80px]" compact value={volume} max={1} label="Volume" onScrub={(v) => player.setVolume(v)} />
					</div>
				</div>

				{#if fullscreen.mode === "visualizer"}
					<span class="mx-1 h-6 w-px bg-border" aria-hidden="true"></span>
					<ScenePicker />
				{/if}

				<span class="mx-1 h-6 w-px bg-border" aria-hidden="true"></span>
				<ModeSwitch {panelId} />

				<button type="button" class="{ghost} {off}" aria-label="Exit fullscreen (Esc)" onclick={() => fullscreen.exit()}>
					<Minimize2 class="size-4" />
					<Tip label="Exit fullscreen" keys={["Esc"]} />
				</button>
			</div>
		</div>
	</div>
</div>
