<script lang="ts">
	import Heart from "@lucide/svelte/icons/heart";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import { coverSeed } from "../../../data/cover";
	import { player } from "../../../data/player.svelte";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import { liked, toggleLike } from "./mix.svelte";

	/**
	 * Cover, title with the heart, and artist. In the split layout the cover is
	 * a rounded square and the text sits left under it; centred (visualizer)
	 * it rounds into a plain circle (no spin, no finish) for the bars to stand
	 * around, and the text centres under it. `disc` is the cover's box, for
	 * the halo to draw around.
	 */
	interface Props {
		centred: boolean;
		disc?: HTMLElement | null;
	}

	let { centred, disc = $bindable(null) }: Props = $props();

	/** Bumps the heart once per like, for its pop. */
	let pops = $state(0);

	const track = $derived(player.track);
	const isLiked = $derived(track ? liked.has(track.id) : false);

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
		class="relative shrink-0 overflow-hidden shadow-[0_24px_60px_-12px_oklch(0_0_0/0.65)] transition-[border-radius] duration-[calc(var(--transition-duration-slow)*2)] ease-emphasized {centred
			? 'rounded-[50%]'
			: 'rounded-[calc(var(--mix-cover)*0.045)]'}"
		style:width="var(--mix-cover)"
		style:height="var(--mix-cover)"
	>
		{#if track}
			<CoverArt seed={coverSeed(track)} class="size-full" />
		{:else}
			<div class="grid size-full place-items-center bg-muted">
				<ListMusic class="size-1/4 text-muted-foreground" />
			</div>
		{/if}
		<div class="pointer-events-none absolute inset-0 rounded-[inherit] ring-1 ring-foreground/10 ring-inset" aria-hidden="true"></div>
	</div>

	{#if track}
		<div
			data-flip="scale"
			class="flex max-w-full items-center gap-2 {centred ? 'mt-[calc(var(--mix-cover)*0.22)]' : 'mt-[clamp(1.25rem,3.2cqh,2.25rem)]'}"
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
				class="grid size-9 shrink-0 place-items-center rounded-full transition-colors duration-quick ease-standard hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {isLiked
					? 'text-foreground'
					: 'text-foreground/60 hover:text-foreground'}"
				aria-label={isLiked ? `Remove ${track.title} from your likes` : `Like ${track.title}`}
				aria-pressed={isLiked}
				title={isLiked ? "Liked" : "Like"}
				onclick={like}
			>
				{#key pops}
					<Heart class="size-[22px] {isLiked ? 'fill-current' : ''} {isLiked && !reducedMotion.current ? 'mix-heart-pop' : ''}" />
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
	:global(.mix-heart-pop) {
		animation: mix-heart-pop var(--transition-duration-slow) var(--ease-emphasized);
	}

	@keyframes -global-mix-heart-pop {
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
