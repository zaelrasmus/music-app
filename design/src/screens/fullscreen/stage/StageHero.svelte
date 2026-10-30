<script lang="ts">
	import Heart from "@lucide/svelte/icons/heart";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import { analyser } from "../../../data/analyser";
	import { coverSeed } from "../../../data/cover";
	import type { Palette } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import { liked, toggleLike } from "./stage.svelte";

	/**
	 * Cover, title with the heart, and artist. In the split layout the cover is
	 * a rounded square and the text sits left under it; centred (visualizer)
	 * the cover grows into a disc that turns slowly while the music plays, with
	 * a fixed sheen and faint grooves over it, and the text centres under it.
	 * `disc` is the cover's box, for the halo to draw around.
	 */
	interface Props {
		palette: Palette;
		centred: boolean;
		disc?: HTMLElement | null;
	}

	let { palette, centred, disc = $bindable(null) }: Props = $props();

	let art = $state<HTMLDivElement | null>(null);
	let angle = 0;
	let pulse = 0;
	/** Bumps the heart once per like, for its pop. */
	let pops = $state(0);

	const track = $derived(player.track);
	const isLiked = $derived(track ? liked.has(track.id) : false);

	onFrame((now, dt) => {
		if (!art) return;
		const f = analyser.sample(now);
		if (centred && !reducedMotion.current) {
			// One turn a minute at full play; slows to rest when paused.
			angle = (angle + dt * 6 * f.active) % 360;
			pulse += (f.beat * 0.012 - pulse) * Math.min(1, dt * 14);
		} else {
			// Back to upright by the shortest way, then stop.
			const target = angle > 180 ? 360 : 0;
			angle += (target - angle) * Math.min(1, dt * 5);
			if (Math.abs(target - angle) < 0.05) angle = 0;
			pulse += (0 - pulse) * Math.min(1, dt * 8);
		}
		art.style.transform = angle === 0 && pulse < 0.0005 ? "" : `rotate(${angle}deg) scale(${1 + pulse})`;
	});

	function like() {
		if (!track) return;
		toggleLike(track.id);
		if (liked.has(track.id)) pops += 1;
	}
</script>

<div class="flex w-full flex-col {centred ? 'items-center' : 'items-start'}">
	<div
		bind:this={disc}
		data-flip="scale"
		class="relative shrink-0"
		style:width="var(--stage-cover)"
		style:height="var(--stage-cover)"
	>
		<!-- Coloured shadow under the art: the cover lit from below. -->
		<div
			class="absolute inset-[6%] translate-y-[6%] blur-2xl transition-[border-radius,opacity] duration-slow ease-standard {centred
				? 'rounded-full opacity-60'
				: 'rounded-3xl opacity-80'}"
			style:background={palette.vividAlpha(0.32)}
			aria-hidden="true"
		></div>
		<div
			class="relative size-full overflow-hidden shadow-[0_24px_60px_-12px_oklch(0_0_0/0.65)] transition-[border-radius] duration-[calc(var(--transition-duration-slow)*2)] ease-emphasized {centred
				? 'rounded-[50%]'
				: 'rounded-[calc(var(--stage-cover)*0.045)]'}"
		>
			<div bind:this={art} class="size-full will-change-transform">
				{#if track}
					<CoverArt seed={coverSeed(track)} class="size-full" />
				{:else}
					<div class="grid size-full place-items-center bg-muted">
						<ListMusic class="size-1/4 text-muted-foreground" />
					</div>
				{/if}
			</div>
			<!-- Disc finish: grooves and a fixed sheen; only in the centred layout. -->
			<div
				class="disc-finish pointer-events-none absolute inset-0 transition-opacity duration-slow ease-standard {centred
					? 'opacity-100'
					: 'opacity-0'}"
				aria-hidden="true"
			></div>
			<div class="pointer-events-none absolute inset-0 rounded-[inherit] ring-1 ring-foreground/10 ring-inset" aria-hidden="true"></div>
		</div>
	</div>

	{#if track}
		<div
			data-flip="scale"
			class="flex max-w-full items-center gap-2 {centred ? 'mt-[calc(var(--stage-cover)*0.22)]' : 'mt-[clamp(1.25rem,3.2cqh,2.25rem)]'}"
		>
			<h2
				class="truncate font-bold tracking-tight {centred
					? 'text-[clamp(1.5rem,2.3cqw,2.125rem)]'
					: 'text-[clamp(1.375rem,1.9cqw,1.875rem)]'} leading-tight"
			>
				{track.title}
			</h2>
			<button
				type="button"
				class="group/heart grid size-9 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {isLiked
					? 'text-foreground'
					: 'text-foreground/60 hover:text-foreground'}"
				aria-label={isLiked ? `Remove ${track.title} from your likes` : `Like ${track.title}`}
				aria-pressed={isLiked}
				title={isLiked ? "Liked" : "Like"}
				onclick={like}
			>
				{#key pops}
					<Heart class="size-[22px] {isLiked ? 'fill-current' : ''} {isLiked && !reducedMotion.current ? 'stage-heart-pop' : ''}" />
				{/key}
			</button>
		</div>
		<p
			data-flip
			class="mt-0.5 max-w-full truncate text-muted-foreground {centred ? 'text-lg' : 'text-base'}"
		>
			{track.artist}<span class="text-muted-foreground/70">{" · "}{track.album}</span>
		</p>
	{:else}
		<p class="mt-6 text-xl font-semibold text-muted-foreground">Nothing playing</p>
	{/if}
</div>

<style>
	.disc-finish {
		border-radius: inherit;
		background:
			conic-gradient(
				from 200deg,
				oklch(1 0 0 / 0) 0deg,
				oklch(1 0 0 / 0.14) 30deg,
				oklch(1 0 0 / 0) 70deg,
				oklch(1 0 0 / 0) 180deg,
				oklch(1 0 0 / 0.1) 215deg,
				oklch(1 0 0 / 0) 250deg
			),
			repeating-radial-gradient(circle at 50% 50%, oklch(0 0 0 / 0.07) 0 1px, transparent 1.5px 4px);
		mix-blend-mode: soft-light;
	}

	:global(.stage-heart-pop) {
		animation: stage-heart-pop var(--transition-duration-slow) var(--ease-emphasized);
	}

	@keyframes -global-stage-heart-pop {
		0% {
			transform: scale(0.6);
		}
		60% {
			transform: scale(1.18);
		}
		100% {
			transform: scale(1);
		}
	}
</style>
