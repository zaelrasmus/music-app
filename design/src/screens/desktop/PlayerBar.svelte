<script lang="ts">
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Maximize2 from "@lucide/svelte/icons/maximize-2";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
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
	import { coverSeed } from "../../data/cover";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import { fullscreen } from "../fullscreen/fullscreen.svelte";
	import CoverArt from "../shared/CoverArt.svelte";
	import ScrubBar from "../shared/ScrubBar.svelte";

	/**
	 * The player bar, after the app's `player-bar.svelte`: what is playing on
	 * the left, transport over the seek bar in a fixed centre column, volume
	 * and the panels on the right. It sits on the window background with one
	 * hairline above it, not on a raised card.
	 */

	/** Panel toggles; the panels themselves are not built. */
	let lyricsOpen = $state(false);
	let queueOpen = $state(false);

	const repeatLabel = $derived(
		player.repeat === "one"
			? "Repeat this track"
			: player.repeat === "all"
				? "Repeat the playlist"
				: "Repeat off — the playlist stops at the end",
	);
	const volume = $derived(player.muted ? 0 : player.volume);

	/** Ghost buttons in the transport row; the play button is separate. */
	const ghost =
		"grid size-8 shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-accent focus-visible:outline-none focus-visible:bg-accent disabled:opacity-40 disabled:hover:bg-transparent";
	const on = "text-foreground";
	const off = "text-muted-foreground hover:text-foreground";
</script>

<footer class="relative flex h-[78px] shrink-0 items-center gap-4 border-t border-border/60 px-4">
	<!-- Left: what is playing. -->
	<div class="flex min-w-0 flex-1 items-center gap-3">
		{#if player.track}
			<!-- The cover opens the fullscreen player, like the button on the right. -->
			<button
				type="button"
				class="group/cover relative shrink-0 rounded-lg focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				aria-label="Open the fullscreen player"
				title="Fullscreen (F)"
				onclick={() => fullscreen.enter()}
			>
				<CoverArt seed={coverSeed(player.track)} class="size-[52px] rounded-lg" />
				<span
					class="absolute inset-0 grid place-items-center rounded-lg bg-black/45 text-white opacity-0 transition-opacity duration-quick ease-standard group-hover/cover:opacity-100 group-focus-visible/cover:opacity-100"
				>
					<Maximize2 class="size-4" />
				</span>
			</button>
			<div class="flex min-w-0 flex-col gap-0.5">
				<span class="truncate text-[13px] leading-tight font-medium">{player.track.title}</span>
				<span class="truncate text-xs leading-tight text-muted-foreground">{player.track.artist}</span>
			</div>
		{:else}
			<div class="grid size-[52px] shrink-0 place-items-center rounded-lg bg-muted">
				<ListMusic class="size-5 text-muted-foreground" />
			</div>
			<span class="text-[13px] text-muted-foreground">Nothing playing</span>
		{/if}
	</div>

	<!-- Centre: transport over the seek bar, fixed width so it never moves. -->
	<div class="flex w-[34rem] max-w-[45%] shrink-0 flex-col items-center gap-1">
		<div class="flex items-center gap-1">
			<button
				type="button"
				class="{ghost} {player.shuffle ? on : off}"
				aria-label="Shuffle"
				aria-pressed={player.shuffle}
				onclick={() => player.toggleShuffle()}
			>
				<Shuffle class="size-4" />
			</button>

			<button type="button" class="{ghost} {off}" aria-label="Previous track" onclick={() => player.previous()}>
				<SkipBack class="size-[18px] fill-current" />
			</button>

			<!-- The one solid control. -->
			<button
				type="button"
				class="grid size-9 shrink-0 place-items-center rounded-full bg-foreground text-background transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none active:scale-95 disabled:opacity-50 disabled:hover:scale-100"
				aria-label={player.playing ? "Pause" : "Play"}
				disabled={player.trackId === null}
				onclick={() => player.togglePlayPause()}
			>
				{#if player.playing}
					<Pause class="size-4 fill-current" />
				{:else}
					<Play class="size-4 translate-x-[1px] fill-current" />
				{/if}
			</button>

			<button type="button" class="{ghost} {off}" aria-label="Next track" onclick={() => player.next()}>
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
			</button>
		</div>

		<div class="flex w-full items-center gap-2.5">
			<span class="w-9 shrink-0 text-right text-[11px] text-muted-foreground tabular-nums">
				{formatTime(player.positionSecs)}
			</span>
			<ScrubBar
				value={player.positionSecs}
				max={Math.max(player.durationSecs, 1)}
				label="Seek"
				onScrub={(v) => player.seek(v)}
			/>
			<span class="w-9 shrink-0 text-[11px] text-muted-foreground tabular-nums">
				{formatTime(player.durationSecs)}
			</span>
		</div>
	</div>

	<!-- Right: volume and the panels. -->
	<div class="flex min-w-0 flex-1 items-center justify-end gap-1">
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
		</button>

		<!-- 102px: the app's volume width (ten percent over Spotify's 93px). -->
		<ScrubBar class="w-[102px] shrink-0" compact value={volume} max={1} label="Volume" onScrub={(v) => player.setVolume(v)} />

		<button
			type="button"
			class="{ghost} {lyricsOpen ? on : off}"
			aria-label="Lyrics"
			aria-pressed={lyricsOpen}
			disabled={player.trackId === null}
			onclick={() => (lyricsOpen = !lyricsOpen)}
		>
			<MicVocal class="size-4" />
		</button>

		<div class="ml-2 flex shrink-0 items-center gap-1">
			<button
				type="button"
				class="{ghost} {queueOpen ? on : off}"
				aria-label="Up next"
				aria-pressed={queueOpen}
				onclick={() => (queueOpen = !queueOpen)}
			>
				<ListMusic class="size-4" />
			</button>
			{#if player.queue.length > 0}
				<span class="w-12 text-right text-[11px] text-muted-foreground tabular-nums">
					{player.index + 1}/{player.queue.length}
				</span>
			{/if}
		</div>

		<button
			type="button"
			class="{ghost} {off} ml-1"
			aria-label="Fullscreen"
			title="Fullscreen (F)"
			disabled={player.trackId === null}
			onclick={() => fullscreen.enter()}
		>
			<Maximize2 class="size-4" />
		</button>
	</div>
</footer>
