<script lang="ts">
	import ArrowDown from "@lucide/svelte/icons/arrow-down";
	import ArrowUp from "@lucide/svelte/icons/arrow-up";
	import Info from "@lucide/svelte/icons/info";
	import { tick, untrack } from "svelte";
	import { fade } from "svelte/transition";
	import { analyser } from "../../../data/analyser";
	import { formatTime } from "../../../data/format";
	import { activeLineIndex, lineProgress, lyricsFor } from "../../../data/lyrics";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import MixGap from "./MixGap.svelte";
	import MixInstrumental from "./MixInstrumental.svelte";
	import { offsetFor, tokenDuration, tokenEasingFn } from "./mix.svelte";

	/**
	 * The lyrics pane.
	 * - Synced: every line is a button (hover shows its time, click seeks). The
	 *   active line is full size, bold and bright, brightening left to right
	 *   with `lineProgress` (an estimate: LRC has no word timing); the others
	 *   are smaller, past ones dimmer than upcoming, blurred by distance
	 *   (0 / 1 / 2 / 3 px). The list scrolls with an eased tween to keep the
	 *   active line at 40% of the pane. Gaps are three dots (MixGap).
	 * - Manual scroll (wheel, touch, keys) stops following, sharpens every
	 *   line for reading and shows "Back to the current line".
	 * - Unsynced: a static, readable page with a "Not synced" note.
	 * - Instrumental: MixInstrumental.
	 * Synced lines follow the lyric clock, the song's position plus the
	 * track's offset (`offsetFor`, set by MixOffset); hover times and seeks
	 * convert back to the song's time.
	 */
	let { palette }: { palette: Palette } = $props();

	const lyrics = $derived(
		player.track ? lyricsFor(player.track, fullscreen.lyricsState === "auto" ? undefined : fullscreen.lyricsState) : null,
	);
	const synced = $derived(lyrics?.kind === "synced");
	const lines = $derived(lyrics?.lines ?? []);
	const offsetMs = $derived(offsetFor(player.trackId));
	const active = $derived(synced ? activeLineIndex(lines, player.positionSecs * 1000 + offsetMs) : -1);

	let scroller = $state<HTMLDivElement | null>(null);
	let following = $state(true);
	/** Where the active line is while browsing, for the return button's arrow. */
	let activeAbove = $state(false);

	let tween: { from: number; to: number; start: number; duration: number } | null = null;
	const ease = tokenEasingFn("emphasized");

	function targetFor(index: number): number | null {
		if (!scroller) return null;
		const line = scroller.querySelector<HTMLElement>(`[data-line="${index}"]`);
		if (!line) return null;
		const top = line.offsetTop + line.offsetHeight / 2 - scroller.clientHeight * 0.4;
		return Math.max(0, Math.min(top, scroller.scrollHeight - scroller.clientHeight));
	}

	function follow(animate: boolean) {
		if (!scroller || active < 0) return;
		const to = targetFor(active);
		if (to === null) return;
		if (!animate || reducedMotion.current) {
			tween = null;
			scroller.scrollTop = to;
			return;
		}
		tween = { from: scroller.scrollTop, to, start: performance.now(), duration: tokenDuration("slow") * 2.5 };
	}

	// A new line: glide to it. A new track or lyrics state: start over at once.
	$effect(() => {
		void active;
		if (untrack(() => following)) untrack(() => follow(true));
	});

	$effect(() => {
		void lyrics;
		untrack(() => {
			following = true;
			tween = null;
			tick().then(() => {
				tween = null;
				if (scroller && !synced) scroller.scrollTop = 0;
				else follow(false);
			});
		});
	});

	$effect(() => {
		if (!scroller) return;
		const observer = new ResizeObserver(() => {
			if (following) follow(false);
		});
		observer.observe(scroller);
		return () => observer.disconnect();
	});

	onFrame((now) => {
		if (!scroller) return;
		if (tween && synced) {
			const k = Math.min(1, (now - tween.start) / tween.duration);
			scroller.scrollTop = tween.from + (tween.to - tween.from) * ease(k);
			if (k >= 1) tween = null;
		}
		if (!synced || active < 0) return;
		// The analyser's clock is smoother than the player's 250 ms tick.
		const f = analyser.sample(now);
		const ms = (player.playing ? f.time : player.positionSecs) * 1000 + offsetMs;
		const p = lineProgress(lines, active, ms, player.durationSecs * 1000 + offsetMs);
		scroller.style.setProperty("--mix-line-p", p.toFixed(4));
	});

	function browse() {
		if (!synced) return;
		tween = null;
		following = false;
	}

	function onkeydown(event: KeyboardEvent) {
		if (["PageUp", "PageDown", "Home", "End", "ArrowUp", "ArrowDown"].includes(event.key)) browse();
	}

	function onscroll() {
		if (following || !scroller) return;
		const to = targetFor(active);
		if (to !== null) activeAbove = to < scroller.scrollTop;
	}

	function back() {
		following = true;
		follow(true);
	}

	/** A line's time in the song, seconds. */
	function songSecs(atMs: number | null): number {
		return Math.max(0, (atMs ?? 0) - offsetMs) / 1000;
	}

	function seekTo(atMs: number | null) {
		if (atMs === null) return;
		player.seek(songSecs(atMs));
		following = true;
		tick().then(() => follow(true));
	}

	function blurFor(index: number): number {
		if (!following) return 0;
		return Math.min(3, Math.abs(index - active));
	}

	const mask =
		"linear-gradient(to bottom, transparent 0, black 14%, black 80%, transparent 100%)";
</script>

<div class="relative h-full w-full">
	{#if !lyrics}
		<div class="grid h-full place-items-center text-muted-foreground">Nothing playing</div>
	{:else if lyrics.kind === "instrumental"}
		<MixInstrumental />
	{:else}
		<!-- A scroll region: wheel, touch and paging keys only mark that the reader took over. -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div
			bind:this={scroller}
			class="no-scrollbar relative h-full overflow-y-auto overscroll-contain outline-none"
			style:mask-image={mask}
			role="region"
			aria-label="Lyrics"
			tabindex="-1"
			onwheel={browse}
			ontouchmove={browse}
			{onkeydown}
			{onscroll}
		>
			{#if synced}
				<ol class="pt-[40cqh]">
					{#each lines as line, i (i)}
						{@const isActive = i === active}
						{@const past = i < active}
						<li>
							<button
								type="button"
								data-line={i}
								class="group/line relative block w-full origin-left rounded-xl py-[0.28em] text-left text-[clamp(2.25rem,3.1cqw,3rem)] leading-[1.18] font-bold tracking-tight transition-[opacity,scale,filter] duration-slow ease-standard focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring/70 hover:opacity-100! hover:blur-none! focus-visible:opacity-100! focus-visible:blur-none!"
								class:line-active={isActive}
								style:scale={isActive ? 1 : 0.84}
								style:opacity={isActive ? 1 : !following ? 0.62 : past ? 0.3 : 0.5}
								style:filter={isActive
									? `drop-shadow(0 0 28px ${palette.vividAlpha(0.32)})`
									: `blur(${blurFor(i)}px)`}
								aria-current={isActive ? "true" : undefined}
								aria-label={line.text === "" ? `Instrumental break at ${formatTime(songSecs(line.atMs))}` : undefined}
								onclick={() => seekTo(line.atMs)}
							>
								<!-- Its time, shown on hover or focus, in the gutter left of the line. -->
								<span
									class="pointer-events-none absolute top-1/2 right-full mr-3 -translate-y-1/2 rounded-md bg-foreground/12 px-1.5 py-0.5 text-xs font-semibold text-foreground tabular-nums opacity-0 transition-opacity duration-quick ease-standard group-hover/line:opacity-100 group-focus-visible/line:opacity-100"
									aria-hidden="true"
								>
									{formatTime(songSecs(line.atMs))}
								</span>
								{#if line.text === ""}
									<MixGap active={isActive} still={reducedMotion.current || !player.playing} />
								{:else}
									<span class="sung">{line.text}</span>
								{/if}
							</button>
						</li>
					{/each}
				</ol>
			{:else}
				<div class="pt-[max(8cqh,4.5rem)]">
					<p class="mb-8 inline-flex items-center gap-2 rounded-full border border-foreground/12 bg-foreground/6 px-3 py-1 text-xs font-medium text-muted-foreground">
						<Info class="size-3.5" />
						Not synced · these lyrics have no timing, so they don't follow the song
					</p>
					{#each lines as line, i (i)}
						{#if line.text === ""}
							<div class="h-[1.1em] text-[clamp(1.375rem,2cqw,1.875rem)]" aria-hidden="true"></div>
						{:else}
							<p class="text-[clamp(1.375rem,2cqw,1.875rem)] leading-snug font-semibold tracking-tight text-foreground/90">
								{line.text}
							</p>
						{/if}
					{/each}
				</div>
			{/if}
			<p class="mt-10 text-xs font-medium text-muted-foreground">Lyrics from {lyrics.origin}</p>
			<!-- Room for the last line to reach the follow point; less on a static page. -->
			<div class={synced ? "h-[50cqh]" : "h-[18cqh]"} aria-hidden="true"></div>
		</div>

		{#if !following}
			<button
				type="button"
				class="absolute bottom-4 left-1/2 inline-flex h-9 -translate-x-1/2 items-center gap-2 rounded-full bg-foreground px-4 text-sm font-semibold text-background shadow-[0_10px_30px_-8px_oklch(0_0_0/0.7)] transition-[scale] duration-quick ease-standard hover:scale-[1.03] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-transparent focus-visible:outline-none"
				transition:fade={{ duration: tokenDuration("quick") }}
				onclick={back}
			>
				{#if activeAbove}<ArrowUp class="size-4" />{:else}<ArrowDown class="size-4" />{/if}
				Back to the current line
			</button>
		{/if}
	{/if}
</div>

<style>
	.no-scrollbar {
		scrollbar-width: none;
	}

	/* The sung part of the active line: full white, the rest a step softer. */
	.line-active .sung {
		color: transparent;
		background-image: linear-gradient(
			90deg,
			var(--foreground) 0%,
			var(--foreground) calc(var(--mix-line-p, 0) * 100%),
			color-mix(in oklab, var(--foreground) 66%, transparent) calc(var(--mix-line-p, 0) * 100% + 14%)
		);
		-webkit-background-clip: text;
		background-clip: text;
	}
</style>
