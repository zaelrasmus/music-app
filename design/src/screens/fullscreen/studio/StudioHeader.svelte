<script lang="ts">
	import Heart from "@lucide/svelte/icons/heart";
	import { onDestroy } from "svelte";
	import { analyser } from "../../../data/analyser";
	import { player } from "../../../data/player.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import { formatClock, liked, techSpecs } from "./studio.svelte";

	/**
	 * The header: a mono status strip (it shares the window controls' strip,
	 * keeping their corner clear), the title in large editorial type with its
	 * heart, "artist · album", and the technical readouts.
	 */

	let { dim }: { dim: boolean } = $props();

	const track = $derived(player.track);
	const specs = $derived(track ? techSpecs(track) : null);
	const isLiked = $derived(track ? liked.has(track.id) : false);

	let bpm = $state(0);
	let led = $state<HTMLSpanElement | null>(null);
	let clock = $state(formatClock(new Date()));
	const clockTimer = setInterval(() => (clock = formatClock(new Date())), 10_000);
	onDestroy(() => clearInterval(clockTimer));

	onFrame((now) => {
		const f = analyser.sample(now);
		if (Math.round(f.bpm) !== bpm) bpm = Math.round(f.bpm);
		if (!led) return;
		// The tempo LED: lit on each beat, fading through it. Steady when motion is reduced.
		const glow = reducedMotion.current ? 0.55 * f.active : Math.max(0.12, (1 - f.beatPhase) ** 3) * f.active;
		led.style.opacity = String(0.25 + 0.75 * glow);
		led.style.boxShadow = reducedMotion.current ? "none" : `0 0 ${4 + 8 * glow}px var(--vivid-glow)`;
	});

	function toggleLike() {
		if (!track) return;
		if (liked.has(track.id)) liked.delete(track.id);
		else liked.add(track.id);
	}

	const queuePosition = $derived(
		player.queue.length > 0
			? `${String(player.index + 1).padStart(3, "0")} / ${String(player.queue.length).padStart(3, "0")}`
			: "—",
	);
</script>

<header class="relative z-10 shrink-0">
	<!-- Status strip. The right 150px stay free for the window controls. -->
	<div
		class="flex h-[max(var(--lab-titlebar-height,0px),2.25rem)] items-center gap-6 border-b border-border/60 pr-[150px] pl-8 font-mono text-[10.5px] tracking-[0.16em] whitespace-nowrap text-muted-foreground uppercase transition-opacity duration-slow ease-standard"
		class:opacity-40={dim}
	>
		<span class="flex items-center gap-2 text-foreground">
			<span
				class="size-1.5 rounded-full transition-colors duration-base {player.playing ? 'bg-[var(--vivid)]' : 'bg-muted-foreground'}"
				aria-hidden="true"
			></span>
			{player.playing ? "Playing" : "Paused"}
		</span>
		<span class="truncate">From {player.contextName}</span>
		<span class="hidden @min-[52rem]/studio:inline">Queue {queuePosition}</span>
		<span class="hidden @min-[64rem]/studio:inline">
			Shuffle {player.shuffle ? "on" : "off"} · Repeat {player.repeat}
		</span>
		<span class="ml-auto tabular-nums">{clock}</span>
	</div>

	<div class="flex flex-col gap-3 px-8 pt-[clamp(0.75rem,2.6cqh,1.75rem)] pb-[clamp(0.75rem,2.2cqh,1.5rem)]">
		<div class="flex min-w-0 items-center gap-4">
			<h1 class="title min-w-0 truncate font-semibold text-foreground">
				{track?.title ?? "Nothing playing"}
			</h1>
			{#if track}
				<button
					type="button"
					class="grid size-10 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {isLiked
						? 'text-[var(--vivid)]'
						: 'text-muted-foreground hover:text-foreground'}"
					aria-label={isLiked ? "Remove from Liked" : "Add to Liked"}
					aria-pressed={isLiked}
					onclick={toggleLike}
				>
					<Heart class="studio-heart size-6 {isLiked ? 'fill-current' : ''}" data-liked={isLiked} />
				</button>
			{/if}
		</div>

		<div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2">
			<p class="min-w-0 truncate text-[clamp(0.95rem,1.4cqw,1.2rem)] text-muted-foreground">
				{#if track}
					<span class="text-foreground/90">{track.artist}</span>
					<span class="px-1.5" aria-hidden="true">·</span>
					<span>{track.album}</span>
				{/if}
			</p>

			{#if specs}
				<ul class="flex shrink-0 flex-wrap items-center gap-2" aria-label="Technical details">
					<li class="chip">
						<span class="chip-label">Format</span>
						<span>{specs.codec} {specs.detail}</span>
					</li>
					<li class="chip">
						<span class="chip-label">Loudness</span>
						<span>{specs.lufs.toFixed(1).replace("-", "−")} LUFS</span>
					</li>
					<li class="chip">
						<span class="chip-label">Tempo</span>
						<span class="tabular-nums">{bpm} BPM</span>
						<span bind:this={led} class="size-1.5 rounded-full bg-[var(--vivid)]" aria-hidden="true"></span>
					</li>
				</ul>
			{/if}
		</div>
	</div>
</header>

<style>
	.title {
		font-size: clamp(2rem, min(4.4cqw, 8cqh), 4.75rem);
		line-height: 1.02;
		letter-spacing: -0.035em;
		padding-bottom: 0.06em;
	}

	.chip {
		display: inline-flex;
		height: 1.75rem;
		align-items: center;
		gap: 0.5rem;
		border-radius: calc(var(--radius) * 0.6);
		border: 1px solid var(--border);
		background: color-mix(in oklch, var(--background) 55%, transparent);
		padding-inline: 0.625rem;
		font-family: var(--font-mono);
		font-size: 11px;
		color: var(--foreground);
		white-space: nowrap;
	}

	.chip-label {
		font-size: 9.5px;
		letter-spacing: 0.14em;
		text-transform: uppercase;
		color: var(--muted-foreground);
	}

	:global(.studio-heart[data-liked="true"]) {
		animation: like var(--transition-duration-slow) var(--ease-emphasized);
	}

	@keyframes like {
		40% {
			transform: scale(1.25);
		}
	}

	@media (prefers-reduced-motion: reduce) {
		:global(.studio-heart[data-liked="true"]) {
			animation: none;
		}
	}
</style>
