<script lang="ts">
	import Music from "@lucide/svelte/icons/music";
	import { coverGradient } from "../../data/cover";

	/**
	 * A track's generated cover, after the app's `cover-art.svelte`: the
	 * per-track gradient, and optionally the note glyph on top.
	 */
	interface Props {
		/** Text the gradient derives from: `coverSeed(track)`. */
		seed: string;
		/** Size and radius classes; the caller owns both. */
		class?: string;
		/** The note glyph; off on small tiles, where it is clutter. */
		glyph?: boolean;
	}

	let { seed, class: className = "size-10 rounded-md", glyph = true }: Props = $props();
</script>

<div class="relative shrink-0 overflow-hidden {className}" style:background-image={coverGradient(seed)}>
	{#if glyph}
		<Music class="absolute top-1/2 left-1/2 size-[42%] -translate-x-1/2 -translate-y-1/2 text-white/45" />
	{/if}
</div>
