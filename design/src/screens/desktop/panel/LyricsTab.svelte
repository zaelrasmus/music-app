<script lang="ts">
	import ArrowDown from "@lucide/svelte/icons/arrow-down";
	import TimerOff from "@lucide/svelte/icons/timer-off";
	import { activeLineIndex, lyricsForCandidate, panelLyricsFor, type LyricLine } from "../../../data/lyrics";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../../fullscreen/fullscreen.svelte";
	import { reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import LyricsPicker from "./lyrics/LyricsPicker.svelte";
	import { adaptive } from "../adaptive.svelte";
	import LyricsToolbar from "./lyrics/LyricsToolbar.svelte";
	import { lyricsTools } from "./lyrics/lyrics-tools.svelte";
	import { rightPanel } from "./right-panel.svelte";

	/**
	 * The panel's Lyrics tab, standing in for the app's full-content lyrics
	 * screen (`src/components/lyrics-view.svelte`, S8) with all of its tools:
	 * Synced / Not synced, romanised, the offset (also `[` `]`), "Back to the
	 * current line" and "Which one is this?" as a sub-view.
	 *
	 * The song is a quiet column, the line being sung bright and kept in view
	 * (the fullscreen's `activeLineIndex`, by import, shifted by the offset).
	 * A click on a synced line seeks there. Scrolling by hand (wheel, drag,
	 * keys) stops the follow until "Back to the current line" or a new track:
	 * whoever scrolled away is reading, and a timer cannot know when they are
	 * done. Unsynced lyrics are a static page; instrumental tracks say so.
	 *
	 * Backdrop (`rightPanel.lyricsBackdrop`, L15): Cover and Mono are drawn by
	 * the panel behind everything; Spotlight is drawn here, a soft band of the
	 * foreground centred on the sung line wherever it is (early in a song the
	 * column cannot scroll it down to `FOLLOW_AT` yet), moving with it, lit only
	 * while the follow holds the line. Every backdrop fades the column's
	 * top and bottom edges, so lines dissolve instead of being cut.
	 *
	 * Adaptive colour on the lyrics (S45b) lights the Spotlight in the
	 * playing cover's colour (`--adaptive`, a little stronger than the white
	 * light so the hue reads); the lines keep their greys. Cover, Mono and
	 * Plain are left as they are: Cover already is the cover.
	 */

	/** Where the sung line is kept, as a share of the column's height. */
	const FOLLOW_AT = 0.4;

	/** Keys that scroll the column; pressing one is a manual scroll. */
	const SCROLL_KEYS = new Set(["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " "]);

	const track = $derived(player.track);
	const picked = $derived(track ? lyricsTools.picked(track.id) : undefined);
	const lyrics = $derived(track ? (picked ? lyricsForCandidate(picked) : panelLyricsFor(track)) : null);
	const synced = $derived(lyrics?.kind === "synced");
	/** Romanised lines share the originals' timestamps, so switching never moves the highlight. */
	const lines = $derived<LyricLine[]>(
		lyrics ? (lyricsTools.romanised && lyrics.romanised?.length ? lyrics.romanised : lyrics.lines) : [],
	);
	const offset = $derived(track ? lyricsTools.offset(track.id) : 0);
	const active = $derived(synced ? activeLineIndex(lines, player.positionSecs * 1000 + offset) : -1);

	let scroller = $state<HTMLElement | null>(null);
	/** The box the scroller fills, for Spotlight's position. */
	let column = $state<HTMLElement | null>(null);

	/** Spotlight's centre, in px from the column's top; null when there is no line to light. */
	let spotY = $state<number | null>(null);
	/** Spotlight's height: about three lines. */
	const SPOT_HEIGHT = 170;
	/** The Spotlight's light at its centre: white, or the adaptive colour (S45b). */
	const spotInk = $derived(
		adaptive.on("lyrics") ? "color-mix(in oklab, var(--adaptive) 14%, transparent)" : "color-mix(in oklab, var(--foreground) 9%, transparent)",
	);

	function measureSpot() {
		if (!scroller || !column || rightPanel.lyricsBackdrop !== "spotlight") return;
		const line = scroller.querySelector<HTMLElement>(`[data-line="${Math.max(active, 0)}"]`);
		if (!line) {
			spotY = null;
			return;
		}
		const r = line.getBoundingClientRect();
		spotY = r.top - column.getBoundingClientRect().top + r.height / 2;
	}

	$effect(() => {
		const node = scroller;
		if (!node) return;
		node.addEventListener("scroll", measureSpot, { passive: true });
		const observer = new ResizeObserver(measureSpot);
		observer.observe(node);
		return () => {
			node.removeEventListener("scroll", measureSpot);
			observer.disconnect();
		};
	});

	// A new sung line, new lines, or the backdrop switched on: measure again.
	$effect(() => {
		void active;
		void lines;
		void rightPanel.lyricsBackdrop;
		requestAnimationFrame(measureSpot);
	});

	function manual() {
		if (synced) lyricsTools.scrolledManually();
	}

	function onScrollKey(event: KeyboardEvent) {
		if (SCROLL_KEYS.has(event.key)) manual();
	}

	// Listened for by hand: on the region element itself they would read as a
	// non-interactive element taking input, though they only watch it.
	$effect(() => {
		const node = scroller;
		if (!node) return;
		const pointer = () => manual();
		node.addEventListener("wheel", pointer, { passive: true });
		node.addEventListener("pointerdown", pointer);
		node.addEventListener("touchmove", pointer, { passive: true });
		node.addEventListener("keydown", onScrollKey);
		return () => {
			node.removeEventListener("wheel", pointer);
			node.removeEventListener("pointerdown", pointer);
			node.removeEventListener("touchmove", pointer);
			node.removeEventListener("keydown", onScrollKey);
		};
	});

	/** Where a line is in this recording, once the offset applies (the app's `audioTimeOf`). */
	function seekTo(line: LyricLine) {
		if (line.atMs === null) return;
		lyricsTools.resumeFollowing();
		player.seek(Math.max(0, line.atMs - offset) / 1000);
	}

	function openPicker() {
		lyricsTools.openPicker();
	}

	/** Back from the picker: focus returns to the button that opened it. */
	function closePicker() {
		lyricsTools.closePicker();
		requestAnimationFrame(() => document.getElementById("lyrics-search")?.focus());
	}

	/** `[` earlier, `]` later, while this tab is showing; never while typing or in the lab's own chrome. */
	function onkeydown(event: KeyboardEvent) {
		if (event.key !== "[" && event.key !== "]") return;
		if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey) return;
		if (!track || !synced || lyricsTools.pickerOpen || fullscreen.open || !rightPanel.showing("lyrics")) return;
		const target = event.target as HTMLElement | null;
		if (target?.closest?.("input, textarea, select, [contenteditable], [data-lab-chrome]")) return;
		event.preventDefault();
		lyricsTools.nudge(track.id, event.key === "[" ? 1 : -1);
	}

	$effect(() => {
		if (!synced || !lyricsTools.following || !scroller) return;
		// Read so a new set of lines (a pick, the romanised switch) re-centres too.
		void lines;
		const line = scroller.querySelector<HTMLElement>(`[data-line="${Math.max(active, 0)}"]`);
		if (!line) return;
		// Keep the sung line a little above the middle; centred by hand rather than
		// `scrollIntoView`, which would also scroll the panel's ancestors. Our own
		// scroll fires `scroll` too, so a manual one is read from wheel, pointer
		// and keys instead.
		const target = line.offsetTop - scroller.clientHeight * FOLLOW_AT + line.offsetHeight / 2;
		scroller.scrollTo({ top: Math.max(target, 0), behavior: reducedMotion.current ? "auto" : "smooth" });
	});
</script>

<svelte:window {onkeydown} />

<div class="relative flex h-full flex-col">
	{#if !track || !lyrics}
		<p class="py-6 text-center text-[13px] text-muted-foreground">Nothing playing.</p>
	{:else if lyricsTools.pickerOpen}
		<LyricsPicker {track} onBack={closePicker} onPick={(candidate) => lyricsTools.pick(track.id, candidate)} />
	{:else}
		<LyricsToolbar trackId={track.id} {lyrics} onSearch={openPicker} />

		<!--
		  No `tabindex`: synced lines are buttons, so tabbing walks the lyrics and
		  scrolls them; the region itself would be a stop that lands nowhere.
		-->
		<div bind:this={column} class="relative min-h-0 flex-1">
		<!-- Spotlight: a soft band of light on the sung line. Off while reading ahead. -->
		{#if rightPanel.lyricsBackdrop === "spotlight" && spotY !== null}
			<div
				class="pointer-events-none absolute inset-x-0 motion-safe:transition-[top,opacity] motion-safe:duration-slow motion-safe:ease-standard"
				style:top="{spotY - SPOT_HEIGHT / 2}px"
				style:height="{SPOT_HEIGHT}px"
				style:background-image="radial-gradient(ellipse 60% 50% at 50% 50%, {spotInk}, transparent)"
				style:opacity={synced && lyricsTools.following && active >= 0 ? 1 : 0}
				aria-hidden="true"
			></div>
		{/if}
		<div
			bind:this={scroller}
			class="relative h-full overflow-y-auto px-5 pt-2 pb-16"
			style:mask-image="linear-gradient(to bottom, transparent, black 20px, black calc(100% - 56px), transparent)"
			role="region"
			aria-label="Lyrics"
		>
			{#if lyrics.kind === "instrumental"}
				<div class="flex flex-col items-center gap-1 py-10 text-center">
					<p class="text-[15px] font-semibold">Instrumental</p>
					<p class="text-[13px] text-muted-foreground">This track has no words.</p>
				</div>
			{:else}
				{#if !synced}
					<!-- Plain lyrics are a good outcome; the notice says what they cannot do and what might fix it. -->
					<div class="mb-4 flex flex-col gap-1 rounded-md bg-foreground/[0.04] px-3 py-2 text-xs">
						<span class="flex items-center gap-1.5">
							<TimerOff class="size-3.5 shrink-0 text-muted-foreground" />
							These lyrics have no timings.
						</span>
						<button
							type="button"
							class="self-start text-foreground underline underline-offset-2 hover:no-underline"
							onclick={openPicker}
						>
							Look for a synced version
						</button>
					</div>
				{/if}
				<ol class="relative flex flex-col gap-2.5">
					{#each lines as line, i (i)}
						{@const state = !synced ? "static" : i === active ? "active" : i < active ? "past" : "next"}
						<li data-line={i}>
							{#if line.text === ""}
								<!-- An instrumental gap: a quiet mark, not a skipped line. -->
								<span
									class="block py-0.5 text-[15px] leading-snug transition-colors duration-quick ease-standard {state === 'active'
										? 'text-foreground'
										: 'text-muted-foreground/50'}"
									aria-label="Instrumental break">♪</span
								>
							{:else if synced}
								<button
									type="button"
									class="block w-full rounded text-left text-[17px] leading-snug font-semibold transition-colors duration-base ease-standard hover:text-foreground focus-visible:text-foreground focus-visible:outline-none {state ===
									'active'
										? 'text-foreground'
										: state === 'past'
											? 'text-muted-foreground/60'
											: 'text-muted-foreground'}"
									aria-current={state === "active" ? "true" : undefined}
									onclick={() => seekTo(line)}
								>
									{line.text}
								</button>
							{:else}
								<p class="text-[15px] leading-snug">{line.text}</p>
							{/if}
						</li>
					{/each}
				</ol>
			{/if}
			<p class="mt-8 text-[11px] text-muted-foreground">Lyrics from {lyrics.origin}</p>
		</div>
		</div>

		{#if synced && !lyricsTools.following}
			<div class="pointer-events-none absolute inset-x-0 bottom-4 flex justify-center">
				<button
					type="button"
					class="pointer-events-auto flex items-center gap-1.5 rounded-full bg-foreground px-3 py-1.5 text-xs font-medium text-background shadow-lg transition-transform duration-quick ease-standard hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none"
					onclick={() => lyricsTools.resumeFollowing()}
				>
					<ArrowDown class="size-3.5" />
					Back to the current line
				</button>
			</div>
		{/if}
	{/if}
</div>
