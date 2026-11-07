<script lang="ts">
	import { analyser } from "../../../data/analyser";
	import { formatTime } from "../../../data/format";
	import { activeLineIndex, lyricsFor } from "../../../data/lyrics";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../../fullscreen/fullscreen.svelte";
	import { fitCanvas, onFrame, reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import { lyricOffsets, waveformPeaks } from "../../fullscreen/studio/studio.svelte";

	/**
	 * The player bar's waveform seek (S21): Studio's `WaveformSeek`, redrawn
	 * for the bar. Same peaks (imported, so a track looks the same in both),
	 * mirrored around a baseline, smooth playhead, hover preview with the time
	 * and the lyric line sung there, the same slider keys.
	 *
	 * What changes is the colour: monochrome (S2). The played part is the
	 * foreground, the rest the muted foreground, faded; no cover palette and
	 * no glow. The colours are read from the theme's CSS variables on each
	 * frame, so the light theme gets dark bars without a second code path.
	 *
	 * The height comes from the bar's scale; bars get thinner and closer as it
	 * shrinks, and the lyric start ticks are dropped below `TICKS_MIN`, where
	 * a 2px tick under 20px of peaks reads as noise rather than a mark.
	 *
	 * `accent` (adaptive colour, S45b): the played part and its ticks take
	 * `--adaptive`, read on each frame like the theme's colours, so its
	 * crossfade on a song change shows here too. The playhead stays the
	 * foreground.
	 */

	let { height, accent = false }: { height: number; accent?: boolean } = $props();

	const TICKS_MIN = 24;
	/** Thin bars at small heights keep the peaks' shape readable instead of a solid block. */
	const step = $derived(height < TICKS_MIN ? 2 : 3);
	const bar = $derived(height < TICKS_MIN ? 1 : 2);

	let canvas = $state<HTMLCanvasElement | null>(null);
	let box = $state<HTMLDivElement | null>(null);
	let hoverX = $state<number | null>(null);
	let width = $state(0);
	let dragging = $state(false);

	const track = $derived(player.track);
	// As Studio reads them, so the hover line and the ticks agree with the fullscreen.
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

		const css = getComputedStyle(canvas);
		const fg = css.getPropertyValue("--foreground").trim() || "white";
		const muted = css.getPropertyValue("--muted-foreground").trim() || "gray";
		const played = (accent && css.getPropertyValue("--adaptive").trim()) || fg;

		const count = Math.max(1, Math.floor(w / step));
		const key = `${track.id}:${count}`;
		if (key !== peaksKey) {
			peaks = waveformPeaks(track, count);
			peaksKey = key;
		}

		// The analyser's clock glides between the player's 250 ms ticks; with
		// reduced motion the playhead steps with the ticks instead.
		const f = analyser.sample(now);
		const smooth = !reducedMotion.current && !dragging && Math.abs(f.time - player.positionSecs) <= 0.6;
		const secs = smooth ? f.time : player.positionSecs;
		const playX = (secs / Math.max(player.durationSecs, 1)) * w;
		// Room for the ticks below the reflection only where they are drawn.
		const ticks = h >= TICKS_MIN;
		const waveH = ticks ? h - 3 : h;
		const base = Math.round(waveH * 0.66);

		for (let i = 0; i < count; i++) {
			const x = i * step;
			const p = peaks[i];
			const up = Math.max(1, p * (base - 1));
			const down = Math.max(1, p * (waveH - base - 1));
			const isPlayed = x + bar <= playX;
			let color = isPlayed ? played : muted;
			let alpha = isPlayed ? 1 : 0.4;
			if (hoverX !== null) {
				// The span the click would jump over: ahead brightens the muted part, behind fades the played part.
				const inPreview = hoverX > playX ? x > playX && x < hoverX : x >= hoverX && x < playX;
				if (inPreview) {
					color = hoverX > playX ? muted : played;
					alpha = hoverX > playX ? 0.85 : 0.5;
				}
			}
			ctx.fillStyle = color;
			ctx.globalAlpha = alpha;
			ctx.fillRect(x, base - up, bar, up);
			ctx.globalAlpha = alpha * 0.42;
			ctx.fillRect(x, base + 1, bar, down);
		}

		if (ticks) {
			for (const at of lineStarts) {
				const x = (at / Math.max(player.durationSecs, 1)) * w;
				ctx.fillStyle = x <= playX ? played : muted;
				ctx.globalAlpha = x <= playX ? 0.7 : 0.5;
				ctx.fillRect(Math.round(x), h - 2, 1, 2);
			}
		}

		ctx.globalAlpha = 1;
		ctx.fillStyle = fg;
		ctx.fillRect(Math.round(playX) - 1, 0, 2, waveH);

		if (hoverX !== null) {
			ctx.globalAlpha = 0.55;
			ctx.fillRect(Math.round(hoverX), 0, 1, waveH);
			ctx.globalAlpha = 1;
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
		const jump = event.shiftKey ? 15 : 5;
		let next: number | null = null;
		if (event.key === "ArrowLeft" || event.key === "ArrowDown") next = player.positionSecs - jump;
		else if (event.key === "ArrowRight" || event.key === "ArrowUp") next = player.positionSecs + jump;
		else if (event.key === "PageDown") next = player.positionSecs - 30;
		else if (event.key === "PageUp") next = player.positionSecs + 30;
		else if (event.key === "Home") next = 0;
		else if (event.key === "End") next = player.durationSecs;
		if (next === null) return;
		event.preventDefault();
		player.seek(Math.min(Math.max(next, 0), player.durationSecs));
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
	class="relative min-w-0 flex-1 cursor-pointer touch-none rounded-sm focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background focus-visible:outline-none"
	style:height="{height}px"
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

	<!-- Above the bar, over the view: z-20 so the main view's own layers never cover it. -->
	{#if hoverX !== null && hoverSecs !== null}
		<div
			class="pointer-events-none absolute bottom-full z-20 mb-2 flex max-w-[18rem] -translate-x-1/2 items-center gap-2 rounded-md border border-border bg-popover/95 px-2 py-1 text-xs whitespace-nowrap shadow-lg"
			style:left="clamp(3rem, {hoverX}px, calc(100% - 3rem))"
		>
			<span class="font-mono text-foreground tabular-nums">{formatTime(hoverSecs)}</span>
			{#if hoverLine}
				<span class="truncate text-muted-foreground">{hoverLine}</span>
			{/if}
		</div>
	{/if}
</div>
