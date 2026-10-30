<script lang="ts">
	import { analyser } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import { activeLineIndex, lyricsFor } from "../../../data/lyrics";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { fitCanvas, onFrame } from "../shared/motion.svelte";
	import { lyricOffsets, waveformPeaks } from "./studio.svelte";

	/**
	 * The seek bar as the track's waveform: mirrored peaks around a baseline,
	 * the played part in the cover's colours, a smooth playhead. Hovering
	 * previews the span to the pointer and shows the time there, with the
	 * lyric line sung at that moment. Dots under it mark where lyric lines
	 * start. A slider for the keyboard: arrows 5 s (Shift 15 s), Home / End.
	 */

	const STEP = 3;
	const BAR = 2;
	const WAVE_H = 46;

	let canvas = $state<HTMLCanvasElement | null>(null);
	let box = $state<HTMLDivElement | null>(null);
	let hoverX = $state<number | null>(null);
	let width = $state(0);
	let dragging = $state(false);

	const track = $derived(player.track);
	const palette = $derived(paletteFor(track ? coverSeed(track) : ""));
	const lyrics = $derived(
		track ? lyricsFor(track, fullscreen.lyricsState === "auto" ? undefined : fullscreen.lyricsState) : null,
	);
	const offsetMs = $derived(track ? (lyricOffsets.get(track.id) ?? 0) : 0);
	/** Audio times (s) where synced lines start, gaps excluded. */
	const lineStarts = $derived(
		lyrics?.kind === "synced"
			? lyrics.lines.filter((l) => l.text !== "" && l.atMs !== null).map((l) => Math.max(0, (l.atMs as number) - offsetMs) / 1000)
			: [],
	);

	let peaks: Float32Array = new Float32Array(0);
	let peaksKey = "";

	const hoverSecs = $derived(hoverX === null || width === 0 ? null : (hoverX / width) * player.durationSecs);
	const hoverLine = $derived.by(() => {
		if (hoverSecs === null || lyrics?.kind !== "synced") return null;
		const i = activeLineIndex(lyrics.lines, hoverSecs * 1000 + offsetMs);
		const text = lyrics.lines[i]?.text;
		return i < 0 ? null : text === "" ? "Instrumental" : text;
	});

	onFrame((now) => {
		if (!canvas) return;
		const fit = fitCanvas(canvas);
		if (!fit) return;
		const { ctx, width: w, height: h } = fit;
		width = w;
		ctx.clearRect(0, 0, w, h);
		if (!track) return;

		const count = Math.max(1, Math.floor(w / STEP));
		const key = `${track.id}:${count}`;
		if (key !== peaksKey) {
			peaks = waveformPeaks(track, count);
			peaksKey = key;
		}

		const f = analyser.sample(now);
		// The analyser's clock is smoother than the player's 250 ms tick.
		const secs = dragging || Math.abs(f.time - player.positionSecs) > 0.6 ? player.positionSecs : f.time;
		const playX = (secs / Math.max(player.durationSecs, 1)) * w;
		const base = Math.round(WAVE_H * 0.68);

		const played = ctx.createLinearGradient(0, 0, w, 0);
		played.addColorStop(0, palette.vivid);
		played.addColorStop(1, palette.vivid2);

		for (let i = 0; i < count; i++) {
			const x = i * STEP;
			const p = peaks[i];
			const up = Math.max(1, p * (base - 3));
			const down = Math.max(1, p * (WAVE_H - base - 2));
			const isPlayed = x + BAR <= playX;
			let style: string | CanvasGradient = "oklch(1 0 0 / 0.26)";
			if (isPlayed) style = played;
			if (hoverX !== null) {
				const inPreview = hoverX > playX ? x > playX && x < hoverX : x >= hoverX && x < playX;
				if (inPreview) style = hoverX > playX ? "oklch(1 0 0 / 0.5)" : palette.vividAlpha(0.45);
			}
			ctx.fillStyle = style;
			ctx.fillRect(x, base - up, BAR, up);
			ctx.globalAlpha = 0.42;
			ctx.fillRect(x, base + 1, BAR, down);
			ctx.globalAlpha = 1;
		}

		// Lyric line starts.
		for (const at of lineStarts) {
			const x = (at / Math.max(player.durationSecs, 1)) * w;
			ctx.fillStyle = x <= playX ? palette.vividAlpha(0.9) : "oklch(1 0 0 / 0.32)";
			ctx.fillRect(Math.round(x), h - 3, 1.5, 3);
		}

		// Playhead.
		ctx.save();
		ctx.shadowColor = palette.vividAlpha(0.9);
		ctx.shadowBlur = 8;
		ctx.fillStyle = "oklch(0.98 0 0)";
		ctx.fillRect(Math.round(playX) - 1, 0, 2, WAVE_H);
		ctx.restore();

		if (hoverX !== null) {
			ctx.fillStyle = "oklch(1 0 0 / 0.55)";
			ctx.fillRect(Math.round(hoverX), 0, 1, WAVE_H);
		}
	});

	function secsAt(clientX: number): number {
		if (!box) return 0;
		const rect = box.getBoundingClientRect();
		return Math.min(Math.max((clientX - rect.left) / rect.width, 0), 1) * player.durationSecs;
	}

	function down(event: PointerEvent) {
		box?.setPointerCapture(event.pointerId);
		dragging = true;
		player.seek(secsAt(event.clientX));
		event.preventDefault();
	}

	function move(event: PointerEvent) {
		if (!box) return;
		const rect = box.getBoundingClientRect();
		hoverX = Math.min(Math.max(event.clientX - rect.left, 0), rect.width);
		if (dragging) player.seek(secsAt(event.clientX));
	}

	function up(event: PointerEvent) {
		if (!dragging) return;
		box?.releasePointerCapture(event.pointerId);
		dragging = false;
		player.seek(secsAt(event.clientX));
	}

	function key(event: KeyboardEvent) {
		const step = event.shiftKey ? 15 : 5;
		let next: number | null = null;
		if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = player.positionSecs - step;
		else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = player.positionSecs + step;
		else if (event.key === "PageDown") next = player.positionSecs - 30;
		else if (event.key === "PageUp") next = player.positionSecs + 30;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = player.durationSecs;
		if (next === null) return;
		event.preventDefault();
		player.seek(next);
	}
</script>

<div
	bind:this={box}
	role="slider"
	tabindex="0"
	aria-label="Seek"
	aria-valuemin={0}
	aria-valuemax={Math.round(player.durationSecs)}
	aria-valuenow={Math.round(player.positionSecs)}
	aria-valuetext="{formatTime(player.positionSecs)} of {formatTime(player.durationSecs)}"
	class="group relative h-[52px] min-w-0 flex-1 cursor-pointer touch-none rounded-sm focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-4 focus-visible:ring-offset-background focus-visible:outline-none"
	data-keep-awake
	onpointerdown={down}
	onpointermove={move}
	onpointerup={up}
	onpointercancel={up}
	onpointerleave={() => {
		if (!dragging) hoverX = null;
	}}
	onkeydown={key}
>
	<canvas bind:this={canvas} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>

	{#if hoverX !== null && hoverSecs !== null}
		<div
			class="pointer-events-none absolute bottom-full mb-2 flex max-w-[18rem] -translate-x-1/2 items-center gap-2 rounded-md border border-border bg-popover/95 px-2 py-1 text-xs whitespace-nowrap shadow-lg"
			style:left="clamp(3rem, {hoverX}px, calc(100% - 3rem))"
		>
			<span class="font-mono text-foreground tabular-nums">{formatTime(hoverSecs)}</span>
			{#if hoverLine}
				<span class="truncate text-muted-foreground">{hoverLine}</span>
			{/if}
		</div>
	{/if}
</div>
