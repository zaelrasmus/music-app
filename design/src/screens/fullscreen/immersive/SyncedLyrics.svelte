<script lang="ts">
	import LocateFixed from "@lucide/svelte/icons/locate-fixed";
	import { fade } from "svelte/transition";
	import { analyser } from "../../../data/analyser";
	import { formatTime } from "../../../data/format";
	import { activeLineIndex, lineProgress, type LyricLine } from "../../../data/lyrics";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import GapWave from "./GapWave.svelte";
	import { glass } from "./immersive.svelte";

	/**
	 * Synced lyrics, cinematic: one line at a time in big display type, the
	 * previous line small and faded above it, the next at half strength below.
	 * On a line change every line moves one slot: the old line rises, shrinks
	 * and blurs out, the next one grows into place (reduced motion: the two
	 * compositions cross-fade). The sung line drifts up a few pixels over its
	 * estimated length and glows in the cover's colour: the only motion inside
	 * a line, since timing is per line (no karaoke).
	 *
	 * Gaps (empty lines) are a slow sine (`GapWave`) with "Lyrics resume in".
	 * The wheel browses: following pauses, more lines show, and a "Back to
	 * the current line" pill brings it back. A click on any line seeks to it.
	 */
	interface Props {
		lines: LyricLine[];
		palette: Palette;
	}

	let { lines, palette }: Props = $props();

	/** The song clock in ms, smoother than the player's 250 ms tick. */
	let clockMs = $state(player.positionSecs * 1000);
	onFrame((now) => {
		clockMs = analyser.sample(now).time * 1000;
	});

	const durationMs = $derived(player.durationSecs * 1000);
	const active = $derived(Math.max(activeLineIndex(lines, clockMs), 0));
	const progress = $derived(lineProgress(lines, active, clockMs, durationMs));

	let browsing = $state(false);
	let browseIndex = $state(0);
	let wheelDebt = 0;
	const center = $derived(browsing ? browseIndex : active);

	// A new track starts by following.
	$effect(() => {
		void player.trackId;
		browsing = false;
	});

	/** Heights of the lines at scale 1, measured. */
	let heights = $state<number[]>([]);

	type Role = { scale: number; opacity: number; blur: number };

	function role(d: number): Role {
		if (browsing) {
			const a = Math.abs(d);
			if (a === 0) return { scale: 0.72, opacity: 0.95, blur: 0 };
			if (a === 1) return { scale: 0.5, opacity: 0.55, blur: 0 };
			if (a === 2) return { scale: 0.46, opacity: 0.34, blur: 0.5 };
			if (a === 3) return { scale: 0.44, opacity: 0.16, blur: 1 };
			return { scale: 0.42, opacity: 0, blur: 2 };
		}
		if (d === 0) return { scale: 1, opacity: 1, blur: 0 };
		if (d === -1) return { scale: 0.44, opacity: 0.4, blur: 0 };
		if (d === 1) return { scale: 0.6, opacity: 0.5, blur: 0 };
		if (d === 2) return { scale: 0.5, opacity: 0.14, blur: 2 };
		if (d < -1) return { scale: 0.4, opacity: 0, blur: 10 };
		return { scale: 0.48, opacity: 0, blur: 4 };
	}

	/** Gap between two lines, in px after scaling. */
	const GAP = 26;

	/** Vertical centre offset of every line from the anchor, stacking the scaled heights. */
	const offsets = $derived.by(() => {
		const ys = new Array<number>(lines.length).fill(0);
		const h = (i: number) => (heights[i] ?? 60) * role(i - center).scale;
		let down = h(center) / 2;
		for (let i = center + 1; i < lines.length; i++) {
			ys[i] = down + GAP + h(i) / 2;
			down = ys[i] + h(i) / 2;
		}
		let up = -h(center) / 2;
		for (let i = center - 1; i >= 0; i--) {
			ys[i] = up - GAP - h(i) / 2;
			up = ys[i] - h(i) / 2;
		}
		return ys;
	});

	/** "Lyrics resume in 0:07" while a break plays; nothing after the last line. */
	const resumeIn = $derived.by(() => {
		if (lines[active]?.text !== "") return null;
		const next = lines.slice(active + 1).find((line) => line.text !== "");
		if (!next || next.atMs === null) return null;
		const before = lines.slice(0, active).some((line) => line.text !== "");
		return { label: before ? "Lyrics resume in" : "Lyrics begin in", secs: Math.max(0, (next.atMs - clockMs) / 1000) };
	});

	function wheel(event: WheelEvent) {
		wheelDebt += event.deltaY;
		const steps = Math.trunc(wheelDebt / 70);
		if (steps === 0) return;
		wheelDebt -= steps * 70;
		const from = browsing ? browseIndex : active;
		browseIndex = Math.min(Math.max(from + steps, 0), lines.length - 1);
		browsing = true;
	}

	function seekTo(line: LyricLine) {
		if (line.atMs === null) return;
		player.seek(line.atMs / 1000);
		browsing = false;
	}

	function follow() {
		browsing = false;
		wheelDebt = 0;
	}
</script>

<div class="lyrics absolute inset-0 overflow-hidden" onwheel={wheel} role="presentation">
	{#if reducedMotion.current}
		{#key center}
			<div class="absolute inset-0" in:fade={{ duration: 320 }} out:fade={{ duration: 200 }}>
				{@render stack(true)}
			</div>
		{/key}
	{:else}
		{@render stack(false)}
	{/if}

	{#if browsing}
		<div class="absolute inset-x-0 bottom-[132px] z-10 flex justify-center" transition:fade={{ duration: 200 }}>
			<button
				type="button"
				data-keep-awake
				class="flex h-10 items-center gap-2 rounded-full px-4 text-sm font-medium text-foreground transition-colors duration-quick ease-standard hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {glass}"
				onclick={follow}
			>
				<LocateFixed class="size-4" />
				Back to the current line
			</button>
		</div>
	{/if}
</div>

{#snippet stack(still: boolean)}
	{#each lines as line, i (i)}
		{@const d = i - center}
		{@const r = role(d)}
		{@const sung = i === active}
		{@const big = d === 0 && !browsing}
		{@const visible = r.opacity > 0}
		<button
			type="button"
			bind:offsetHeight={heights[i]}
			class="line absolute top-[44%] left-1/2 w-[min(1100px,84cqw)] origin-center text-center font-bold tracking-[-0.025em] text-balance outline-none focus-visible:ring-2 focus-visible:ring-ring {still
				? ''
				: 'moving'}"
			class:pointer-events-none={!visible}
			style:--o={sung && browsing ? Math.max(r.opacity, 0.9) : r.opacity}
			style:transform="translate(-50%, calc(-50% + {offsets[i] ?? 0}px)) scale({r.scale})"
			style:filter={r.blur > 0 ? `blur(${r.blur}px)` : "none"}
			style:text-shadow={sung && line.text !== "" ? `0 0 42px ${palette.vividAlpha(big ? 0.5 : 0.35)}` : "none"}
			tabindex={visible && Math.abs(d) <= 2 ? 0 : -1}
			aria-hidden={!visible}
			aria-current={sung ? "true" : undefined}
			aria-label={line.text === "" ? `Instrumental break at ${formatTime((line.atMs ?? 0) / 1000)}` : undefined}
			onclick={() => seekTo(line)}
		>
			{#if line.text === ""}
				{#if big}
					<span class="flex flex-col items-center gap-3 py-2">
						<GapWave {palette} progress={progress} />
						<span class="h-5 text-sm font-medium tracking-normal text-muted-foreground tabular-nums">
							{#if resumeIn}{resumeIn.label} {formatTime(resumeIn.secs)}{/if}
						</span>
					</span>
				{:else}
					<!-- A break seen from afar: a small still sine. -->
					<svg viewBox="0 0 120 24" class="mx-auto h-10 w-48" fill="none" aria-hidden="true">
						<path
							d="M2 12 C 14 2, 26 2, 38 12 S 62 22, 74 12 S 98 2, 118 12"
							stroke="currentColor"
							stroke-width="3"
							stroke-linecap="round"
						/>
					</svg>
				{/if}
			{:else}
				<span
					class="block text-[clamp(40px,4.6cqw,72px)] leading-[1.08]"
					style:transform={big && !still ? `translateY(${(0.5 - progress) * 10}px)` : undefined}
				>
					{line.text}
				</span>
			{/if}
		</button>
	{/each}
{/snippet}

<style>
	.lyrics {
		container-type: size;
	}

	.line {
		opacity: var(--o);
	}

	.line:hover {
		opacity: min(1, calc(var(--o) + 0.3));
	}

	.moving {
		transition:
			transform calc(var(--transition-duration-slow) * 2.2) var(--ease-emphasized),
			opacity calc(var(--transition-duration-slow) * 1.6) var(--ease-standard),
			filter calc(var(--transition-duration-slow) * 2) var(--ease-standard),
			text-shadow var(--transition-duration-slow) var(--ease-standard);
	}
</style>
