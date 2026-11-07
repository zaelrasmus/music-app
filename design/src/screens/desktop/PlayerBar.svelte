<script lang="ts">
	import ListMusic from "@lucide/svelte/icons/list-music";
	import Maximize2 from "@lucide/svelte/icons/maximize-2";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import Moon from "@lucide/svelte/icons/moon";
	import Pause from "@lucide/svelte/icons/pause";
	import Play from "@lucide/svelte/icons/play";
	import Repeat from "@lucide/svelte/icons/repeat";
	import Repeat1 from "@lucide/svelte/icons/repeat-1";
	import Shuffle from "@lucide/svelte/icons/shuffle";
	import SkipBack from "@lucide/svelte/icons/skip-back";
	import SkipForward from "@lucide/svelte/icons/skip-forward";
	import SlidersVertical from "@lucide/svelte/icons/sliders-vertical";
	import Volume1 from "@lucide/svelte/icons/volume-1";
	import Volume2 from "@lucide/svelte/icons/volume-2";
	import VolumeX from "@lucide/svelte/icons/volume-x";
	import { coverSeed } from "../../data/cover";
	import { equalizer } from "../../data/equalizer.svelte";
	import { formatTime } from "../../data/format";
	import { player } from "../../data/player.svelte";
	import { formatCountdown, sleep } from "../../data/sleep.svelte";
	import { fullscreen } from "../fullscreen/fullscreen.svelte";
	import CoverArt from "../shared/CoverArt.svelte";
	import ScrubBar from "../shared/ScrubBar.svelte";
	import { adaptive } from "./adaptive.svelte";
	import { rightPanel } from "./panel/right-panel.svelte";
	import EdgeSeek from "./player-bar/EdgeSeek.svelte";
	import { CURRENT_GAPS, playerBar } from "./player-bar/player-bar.svelte";
	import PlayerSeek from "./player-bar/PlayerSeek.svelte";
	import PlayerWaveform from "./player-bar/PlayerWaveform.svelte";
	import RhythmBackdrop from "./player-bar/RhythmBackdrop.svelte";

	/**
	 * The player bar, after the app's `player-bar.svelte`: what is playing on
	 * the left, transport over the seek bar in a fixed centre column, volume
	 * and the panels on the right. It sits on the window background with one
	 * hairline above it, not on a raised card.
	 *
	 * The lyrics and queue buttons open their tab of the right panel, or close
	 * it when that tab is already showing; the cover and the title open Details.
	 *
	 * The lab tries two more layouts and three sizes (S18, `player-bar/`). The
	 * pieces are snippets shared by every layout, so a label or a disabled rule
	 * lives once; each layout only arranges them. The size is one scale passed
	 * down as custom properties on the footer, never per-control conditionals.
	 *
	 * The Controls switch (S19) changes how the pieces are drawn, in every
	 * layout. Refined: one outline icon size and stroke, gaps by purpose
	 * (`--pb-gap-in` inside a group, `--pb-gap-out` between transport, time,
	 * now playing and output/panels), a dot under shuffle and repeat when on,
	 * the seek handle visible at rest, no queue counter. Current: T18's bar,
	 * whose gaps the same variables carry so it comes back to the pixel.
	 *
	 * The Seek switch (S21) swaps the line for a monochrome waveform in
	 * Classic, Inline and Split, with Studio's times; Edge keeps its line,
	 * which is the bar's edge and has no height to give a waveform.
	 *
	 * The Rhythm switch (S22) puts soft spectrum bars behind the whole bar, in
	 * every layout, rising from its bottom edge; Off leaves the bar as it was.
	 * Text it must stay out from under is marked `data-rhythm-quiet`.
	 *
	 * The panels group ends with the equalizer (S27b): the EQ is changed
	 * often enough, and with the music, to earn a button beside lyrics and
	 * queue; it opens the panel on the Sound content's Equalizer section.
	 * Refined gives it the on-state dot while the curve shapes the sound.
	 * While a sleep timer is set, a moon with the time left sits just before
	 * that group (S27d): a status, so it never toggles; a click opens the
	 * Queue tab scrolled to the timer. Compact Inline and Edge are the tight
	 * rows, so there the moon goes without its time.
	 *
	 * Adaptive colour (S45): the seek's played part and the volume fill take
	 * the playing cover's colour (Accents); Ambient adds a soft wash behind
	 * the bar centred on the cover, `--adaptive-bar-wash` of the colour there
	 * fading out over `WASH_REACH` px. Its centre is measured, so it follows
	 * the cover in every layout and size. Play stays black and white (S45d).
	 */

	const lyricsOpen = $derived(rightPanel.showing("lyrics"));
	const queueOpen = $derived(rightPanel.showing("queue"));
	const detailsOpen = $derived(rightPanel.showing("details"));
	const eqOpen = $derived(rightPanel.showingEqualizer);

	/** What the sleep status says, for its label and tooltip. */
	const sleepLabel = $derived(
		sleep.mode === "end-of-track"
			? "Sleep timer: stops at the end of this track"
			: sleep.mode === "end-of-queue"
				? "Sleep timer: stops at the end of the queue"
				: `Sleep timer: ${sleep.fading ? "fading out, " : ""}stops in ${formatCountdown(sleep.secondsLeft)}`,
	);
	const sleepTimeShown = $derived(
		!(playerBar.size === "compact" && (playerBar.layout === "inline" || playerBar.layout === "edge")),
	);

	const repeatLabel = $derived(
		player.repeat === "one"
			? "Repeat this track"
			: player.repeat === "all"
				? "Repeat the playlist"
				: "Repeat off — the playlist stops at the end",
	);
	const volume = $derived(player.muted ? 0 : player.volume);
	/** Adaptive colour (S45b): the seek's played part and the volume fill take the playing cover's colour. */
	const seekFill = $derived(adaptive.on("seek") ? "var(--adaptive)" : undefined);
	const volumeFill = $derived(adaptive.on("volume") ? "var(--adaptive)" : undefined);

	/** How far the wash reaches sideways from the cover's centre, px. */
	const WASH_REACH = 420;
	let footer = $state<HTMLElement | null>(null);
	let coverButton = $state<HTMLElement | null>(null);
	/** The cover's centre in the bar, px from its left edge; null before it is measured. */
	let washX = $state<number | null>(null);
	const wash = $derived(adaptive.on("barWash") && player.track !== null);

	function measureWash() {
		if (!footer || !coverButton) {
			washX = null;
			return;
		}
		const bar = footer.getBoundingClientRect();
		const cover = coverButton.getBoundingClientRect();
		washX = cover.left + cover.width / 2 - bar.left;
	}

	// The cover moves with the layout, the size, the controls and the window's width.
	$effect(() => {
		if (!wash || !footer) return;
		void playerBar.layout;
		void playerBar.size;
		void playerBar.controls;
		void coverButton;
		const observer = new ResizeObserver(measureWash);
		observer.observe(footer);
		const frame = requestAnimationFrame(measureWash);
		return () => {
			observer.disconnect();
			cancelAnimationFrame(frame);
		};
	});
	const scale = $derived(playerBar.scale);
	const refined = $derived(playerBar.controls === "refined");
	const waveform = $derived(playerBar.seek === "waveform");
	/** Classic stacks the seek under the transport; Inline and Split give it the row's height. */
	const waveHeight = $derived(playerBar.layout === "classic" ? scale.wave : scale.waveRow);
	/** Refined, transport anchored at the left edge: play first (L18). */
	const playFirst = $derived(refined && (playerBar.layout === "inline" || playerBar.layout === "edge"));
	const gaps = $derived(
		refined ? { in: scale.gapIn, out: scale.gapOut, info: scale.gapText, time: scale.gapText } : CURRENT_GAPS,
	);

	/** Ghost buttons in the transport row; the play button is separate. */
	const ghost =
		"grid size-(--pb-ghost) shrink-0 place-items-center rounded-md transition-colors duration-quick ease-standard hover:bg-accent focus-visible:outline-none focus-visible:bg-accent disabled:opacity-40 disabled:hover:bg-transparent";
	const on = "text-foreground";
	const off = "text-muted-foreground hover:text-foreground";
	const icon = "size-(--pb-icon)";
	/** Current draws previous/next filled and a little larger; Refined keeps them in the outline set. */
	const skip = $derived(refined ? icon : "size-(--pb-skip) fill-current");
	/** Refined's on state, besides the brighter colour: brightness alone is easy to miss in black and white. */
	const dot = "pointer-events-none absolute bottom-0.5 left-1/2 size-(--pb-dot) -translate-x-1/2 rounded-full bg-foreground";
	const time = "w-(--pb-time-box) shrink-0 text-(length:--pb-time) text-muted-foreground tabular-nums";
</script>

{#snippet trackInfo()}
	{#if player.track}
		<!-- The cover opens the track's details in the right panel; fullscreen is the button on the right (F). -->
		<button
			bind:this={coverButton}
			type="button"
			class="shrink-0 rounded-lg transition-opacity duration-quick ease-standard hover:opacity-85 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			aria-label="Track details"
			aria-pressed={detailsOpen}
			aria-controls="right-panel"
			title="Track details"
			onclick={() => rightPanel.toggle("details")}
		>
			<CoverArt seed={coverSeed(player.track)} class="size-(--pb-cover) rounded-lg" />
		</button>
		<div class="flex min-w-0 flex-col items-start gap-0.5" data-rhythm-quiet>
			<button
				type="button"
				class="max-w-full truncate rounded-sm text-left text-(length:--pb-title) leading-tight font-medium underline-offset-2 hover:underline focus-visible:underline focus-visible:outline-none"
				aria-pressed={detailsOpen}
				aria-controls="right-panel"
				title="Track details"
				onclick={() => rightPanel.toggle("details")}
			>
				{player.track.title}
			</button>
			<span class="max-w-full truncate text-(length:--pb-artist) leading-tight text-muted-foreground">{player.track.artist}</span>
		</div>
	{:else}
		<div class="grid size-(--pb-cover) shrink-0 place-items-center rounded-lg bg-muted">
			<ListMusic class="size-(--pb-glyph) text-muted-foreground" />
		</div>
		<span class="truncate text-(length:--pb-title) text-muted-foreground" data-rhythm-quiet>Nothing playing</span>
	{/if}
{/snippet}

{#snippet playButton()}
	<!-- The one solid control. -->
	<button
		type="button"
		class="grid size-(--pb-play) shrink-0 place-items-center rounded-full bg-foreground text-background transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none active:scale-95 disabled:opacity-50 disabled:hover:scale-100"
		aria-label={player.playing ? "Pause" : "Play"}
		disabled={player.trackId === null}
		onclick={() => player.togglePlayPause()}
	>
		{#if player.playing}
			<Pause class="{icon} fill-current" />
		{:else}
			<Play class="{icon} translate-x-[1px] fill-current" />
		{/if}
	</button>
{/snippet}

<!--
  Where the group is anchored at the left edge (Refined Inline and Edge), play
  comes first: the most used button at a fixed, easy spot. Centred groups keep
  previous, play, next, with play as the middle anchor (L18).
-->
{#snippet skipButtons()}
	<button type="button" class="{ghost} {off}" aria-label="Previous track" onclick={() => player.previous()}>
		<SkipBack class={skip} />
	</button>
	<button type="button" class="{ghost} {off}" aria-label="Next track" onclick={() => player.next()}>
		<SkipForward class={skip} />
	</button>
{/snippet}

{#snippet transport()}
	<div class="flex shrink-0 items-center gap-(--pb-gap-in)">
		{#if playFirst}
			{@render playButton()}
			{@render skipButtons()}
		{/if}
		<button
			type="button"
			class="{ghost} relative {player.shuffle ? on : off}"
			aria-label="Shuffle"
			aria-pressed={player.shuffle}
			onclick={() => player.toggleShuffle()}
		>
			<Shuffle class={icon} />
			{#if refined && player.shuffle}
				<span class={dot} aria-hidden="true"></span>
			{/if}
		</button>

		{#if !playFirst}
			<button type="button" class="{ghost} {off}" aria-label="Previous track" onclick={() => player.previous()}>
				<SkipBack class={skip} />
			</button>
		{/if}

		{#if !playFirst}
			{@render playButton()}
		{/if}

		{#if !playFirst}
			<button type="button" class="{ghost} {off}" aria-label="Next track" onclick={() => player.next()}>
				<SkipForward class={skip} />
			</button>
		{/if}

		<button
			type="button"
			class="{ghost} relative {player.repeat !== 'off' ? on : off}"
			aria-label={repeatLabel}
			title={repeatLabel}
			aria-pressed={player.repeat !== "off"}
			onclick={() => player.cycleRepeat()}
		>
			{#if player.repeat === "one"}
				<Repeat1 class={icon} />
			{:else}
				<Repeat class={icon} />
			{/if}
			{#if refined && player.repeat !== "off"}
				<span class={dot} aria-hidden="true"></span>
			{/if}
		</button>
	</div>
{/snippet}

<!--
  Elapsed, the seek bar, total: the caller's row decides how wide the bar is.
  The waveform takes Studio's times: the total with "−remaining" under it.
  Elapsed carries an invisible second line of the same size, so it sits level
  with the total rather than on the column's centre.
-->
{#snippet seekRow()}
	{#if waveform}
		<span class="{time} flex flex-col items-end leading-none" data-rhythm-quiet>
			<span>{formatTime(player.positionSecs)}</span>
			<span class="invisible mt-0.5 text-(length:--pb-remain)" aria-hidden="true">−0:00</span>
		</span>
		<PlayerWaveform height={waveHeight} accent={adaptive.on("seek")} />
		<span class="{time} flex flex-col items-start leading-none" data-rhythm-quiet>
			<span>{formatTime(player.durationSecs)}</span>
			<span class="mt-0.5 text-(length:--pb-remain) whitespace-nowrap text-muted-foreground/70">
				<span class="sr-only">Remaining </span>−{formatTime(Math.max(player.durationSecs - player.positionSecs, 0))}
			</span>
		</span>
	{:else}
		<span class="{time} text-right" data-rhythm-quiet>{formatTime(player.positionSecs)}</span>
		{@render seekLine()}
		<span class={time} data-rhythm-quiet>{formatTime(player.durationSecs)}</span>
	{/if}
{/snippet}

{#snippet seekLine()}
	{#if refined}
		<PlayerSeek value={player.positionSecs} max={Math.max(player.durationSecs, 1)} label="Seek" fill={seekFill} onScrub={(v) => player.seek(v)} />
	{:else}
		<ScrubBar value={player.positionSecs} max={Math.max(player.durationSecs, 1)} label="Seek" fill={seekFill} onScrub={(v) => player.seek(v)} />
	{/if}
{/snippet}

<!-- Volume and the panels; the caller's wrapper places them. -->
{#snippet volumeGroup()}
	<button type="button" class="{ghost} {off}" aria-label={player.muted ? "Unmute" : "Mute"} onclick={() => player.toggleMute()}>
		{#if volume === 0}
			<VolumeX class={icon} />
		{:else if volume < 0.5}
			<Volume1 class={icon} />
		{:else}
			<Volume2 class={icon} />
		{/if}
	</button>

	<!-- 102px at the default size: the app's volume width (ten percent over Spotify's 93px). -->
	<ScrubBar class="w-(--pb-volume) shrink-0" compact value={volume} max={1} label="Volume" fill={volumeFill} onScrub={(v) => player.setVolume(v)} />

	
{/snippet}

{#snippet panelButtons()}
<button
		type="button"
		class="{ghost} {lyricsOpen ? on : off}"
		aria-label="Lyrics"
		aria-pressed={lyricsOpen}
		aria-controls="right-panel"
		disabled={player.trackId === null}
		onclick={() => rightPanel.toggle("lyrics")}
	>
		<MicVocal class={icon} />
	</button>

	<!-- Current sets queue and its counter a little apart; Refined keeps the group's one gap. -->
	<div class="flex shrink-0 items-center gap-(--pb-gap-in) {refined ? '' : 'ml-2'}">
		<button
			type="button"
			class="{ghost} {queueOpen ? on : off}"
			aria-label="Up next"
			aria-pressed={queueOpen}
			aria-controls="right-panel"
			onclick={() => rightPanel.toggle("queue")}
		>
			<ListMusic class={icon} />
		</button>
		<!-- Refined drops the n/m counter: the queue tab already says where you are. -->
		{#if !refined && player.queue.length > 0}
			<span class="w-12 text-right text-(length:--pb-time) text-muted-foreground tabular-nums" data-rhythm-quiet>
				{player.index + 1}/{player.queue.length}
			</span>
		{/if}
	</div>

	<button
		type="button"
		class="{ghost} relative {eqOpen ? on : off}"
		aria-label="Equalizer"
		title="Equalizer"
		aria-pressed={eqOpen}
		aria-controls="right-panel"
		onclick={() => rightPanel.toggleEqualizer()}
	>
		<SlidersVertical class={icon} />
		{#if refined && equalizer.shaping}
			<span class={dot} aria-hidden="true"></span>
		{/if}
	</button>
{/snippet}

<!-- Only while a timer is set; the time in the bar's tabular time text. -->
{#snippet sleepStatus()}
	{#if sleep.armed}
		<button
			type="button"
			class="flex h-(--pb-ghost) shrink-0 items-center gap-1 rounded-md px-1.5 text-foreground transition-colors duration-quick ease-standard hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
			aria-label={sleepLabel}
			title={sleepLabel}
			onclick={() => rightPanel.focusSleepTimer()}
		>
			<Moon class="size-3.5" />
			{#if sleepTimeShown}
				<span class="text-(length:--pb-time) whitespace-nowrap tabular-nums" data-rhythm-quiet aria-hidden="true">
					{formatCountdown(sleep.secondsLeft)}
				</span>
			{/if}
		</button>
	{/if}
{/snippet}

{#snippet fullscreenButton()}
	<button
		type="button"
		class="{ghost} {off} {refined ? '' : 'ml-1'}"
		aria-label="Fullscreen"
		title="Fullscreen (F)"
		disabled={player.trackId === null}
		onclick={() => fullscreen.enter()}
	>
		<Maximize2 class={icon} />
	</button>
{/snippet}

<!--
  Current: volume, lyrics, queue, fullscreen (today's bar). Refined groups by
  what each control acts on, the same in every layout so muscle memory
  survives a layout change (L18): the panels (lyrics, queue, which open the
  right panel above them), the sound, then fullscreen in the corner.
-->
{#snippet controls()}
	{#if refined}
		<div class="flex shrink-0 items-center gap-(--pb-gap-out)">
			<!-- The status leans on the panels group (the queue it opens) with the inner gap, not the group gap. -->
			<div class="flex shrink-0 items-center gap-(--pb-gap-in)">
				{@render sleepStatus()}
				{@render panelButtons()}
			</div>
			<div class="flex shrink-0 items-center gap-(--pb-gap-in)">{@render volumeGroup()}</div>
			{@render fullscreenButton()}
		</div>
	{:else}
		{@render volumeGroup()}
		{@render sleepStatus()}
		{@render panelButtons()}
		{@render fullscreenButton()}
	{/if}
{/snippet}

<footer
	bind:this={footer}
	class="relative flex h-(--pb-bar) shrink-0 items-center gap-(--pb-gap-out) px-4 {playerBar.layout === 'edge' ? '' : 'border-t border-border/60'}"
	style:--pb-bar="{scale.bar}px"
	style:--pb-cover="{scale.cover}px"
	style:--pb-ghost="{scale.ghost}px"
	style:--pb-icon="{refined ? scale.iconRefined : scale.icon}px"
	style:--pb-glyph="{scale.icon + 4}px"
	style:--pb-skip="{scale.skip}px"
	style:--pb-play="{scale.play}px"
	style:--pb-title="{scale.title}px"
	style:--pb-artist="{scale.artist}px"
	style:--pb-time="{scale.time}px"
	style:--pb-time-box="{scale.timeBox}px"
	style:--pb-volume="{scale.volume}px"
	style:--pb-info="{scale.info}px"
	style:--pb-gap-in="{gaps.in}px"
	style:--pb-gap-out="{gaps.out}px"
	style:--pb-gap-info="{gaps.info}px"
	style:--pb-gap-time="{gaps.time}px"
	style:--pb-dot="{scale.dot}px"
	style:--pb-split="{scale.split}px"
	style:--pb-remain="{scale.remain}px"
>
	<!-- Ambient (S45c): the cover's colour as a faint light from the cover, behind everything, the rhythm bars included. -->
	{#if wash && washX !== null}
		<div
			class="pointer-events-none absolute inset-0 -z-10"
			style:background-image="radial-gradient(ellipse {WASH_REACH}px 180% at {washX}px 50%, color-mix(in oklab, var(--adaptive-glow) var(--adaptive-bar-wash), transparent), transparent)"
			aria-hidden="true"
			data-adaptive-wash
		></div>
	{/if}

	<!-- First, so it sits behind everything; 9% / 16% of the foreground. -->
	{#if playerBar.rhythm !== "off"}
		<RhythmBackdrop strength={playerBar.rhythm === "strong" ? 0.16 : 0.09} />
	{/if}

	{#if playerBar.layout === "inline"}
		<!-- Transport first, so a long or short title never moves it. -->
		{@render transport()}
		<!-- Current's ml-2 widens the row's gap so transport and track read as two groups; Refined's group gap already does. -->
		<div class="flex max-w-(--pb-info) min-w-0 items-center gap-(--pb-gap-info) {refined ? '' : 'ml-2'}">
			{@render trackInfo()}
		</div>
		<!-- The seek takes whatever is left; min-w-56 (a bar of about 130px) so the track info truncates first. -->
		<div class="flex min-w-56 flex-1 items-center gap-(--pb-gap-time)">
			{@render seekRow()}
		</div>
		<div class="flex shrink-0 items-center gap-(--pb-gap-in)">
			{@render controls()}
		</div>
	{:else if playerBar.layout === "edge"}
		<!-- The seek is the top edge itself, in place of the hairline. -->
		<EdgeSeek
			value={player.positionSecs}
			max={Math.max(player.durationSecs, 1)}
			label="Seek"
			handleAtRest={refined}
			fill={seekFill}
			onScrub={(v) => player.seek(v)}
		/>

		<!-- Equal flexible sides keep the track info on the window's centre line. Transport and times are two groups. -->
		<div class="flex flex-1 items-center {refined ? 'gap-(--pb-gap-out)' : 'gap-3'}">
			{@render transport()}
			<!-- The line carries no times of its own; they sit by the transport, small. -->
			<span class="shrink-0 text-(length:--pb-time) whitespace-nowrap text-muted-foreground tabular-nums" data-rhythm-quiet>
				{formatTime(player.positionSecs)} / {formatTime(player.durationSecs)}
			</span>
		</div>
		<div class="flex max-w-(--pb-info) min-w-0 items-center gap-(--pb-gap-info)">
			{@render trackInfo()}
		</div>
		<div class="flex flex-1 items-center justify-end gap-(--pb-gap-in)">
			{@render controls()}
		</div>
	{:else if playerBar.layout === "split"}
		<!--
			Left: a fixed column, so the title's length never moves the transport.
			It is the one part that gives way when the window is narrow (down to
			the cover); the seek keeps its minimum.
		-->
		<div class="flex min-w-(--pb-cover) shrink basis-(--pb-split) items-center gap-(--pb-gap-info)">
			{@render trackInfo()}
		</div>

		<!--
			Centre: transport then the seek between its times, one cluster. No
			min-w-0, so its minimum (with the seek's) pushes on the side columns
			instead of squeezing the bar. The cap keeps the bar from running the
			whole width of a wide window; the cluster then centres.
		-->
		<div class="flex flex-1 items-center justify-center gap-(--pb-gap-out)">
			{@render transport()}
			<!-- 10rem: the narrowest the bar itself may get, on top of both times. -->
			<div
				class="flex max-w-[44rem] min-w-[calc(10rem+2*var(--pb-time-box)+2*var(--pb-gap-time))] flex-1 items-center gap-(--pb-gap-time)"
			>
				{@render seekRow()}
			</div>
		</div>

		<!-- Right: as wide as the left column, so the cluster sits on the window's centre line. -->
		<div class="flex shrink basis-(--pb-split) items-center justify-end gap-(--pb-gap-in)">
			{@render controls()}
		</div>
	{:else}
		<!-- Left: what is playing. -->
		<div class="flex min-w-0 flex-1 items-center gap-(--pb-gap-info)">
			{@render trackInfo()}
		</div>

		<!-- Centre: transport over the seek bar, fixed width so it never moves. -->
		<div class="flex w-[34rem] max-w-[45%] shrink-0 flex-col items-center gap-1">
			{@render transport()}
			<div class="flex w-full items-center gap-(--pb-gap-time)">
				{@render seekRow()}
			</div>
		</div>

		<!-- Right: volume and the panels. -->
		<div class="flex min-w-0 flex-1 items-center justify-end gap-(--pb-gap-in)">
			{@render controls()}
		</div>
	{/if}
</footer>
