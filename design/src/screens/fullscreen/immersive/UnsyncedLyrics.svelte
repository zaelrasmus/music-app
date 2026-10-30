<script lang="ts">
	import Info from "@lucide/svelte/icons/info";
	import type { LyricLine } from "../../../data/lyrics";
	import { player } from "../../../data/player.svelte";

	/**
	 * Unsynced lyrics: no timing, so nothing follows. An editorial column in
	 * large type that scrolls on its own, stanzas split where the lyrics leave
	 * an empty line, with a small "Not synced" note up top. Fades at both
	 * edges so the column dissolves into the backdrop.
	 */
	let { lines }: { lines: LyricLine[] } = $props();

	/** Stanzas: runs of lines between empty ones. */
	const stanzas = $derived.by(() => {
		const out: string[][] = [[]];
		for (const line of lines) {
			if (line.text === "") {
				if (out[out.length - 1].length > 0) out.push([]);
			} else out[out.length - 1].push(line.text);
		}
		return out.filter((s) => s.length > 0);
	});
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex: the column scrolls, so it takes focus for the keyboard. -->
<div
	class="scroller absolute inset-0 overflow-y-auto outline-none"
	tabindex="0"
	role="region"
	aria-label="Lyrics, not synced"
>
	<article class="mx-auto flex w-[min(44rem,calc(100%-96px))] flex-col gap-10 pt-[16vh] pb-[40vh]">
		<header class="flex flex-col gap-4">
			<span
				class="flex w-fit items-center gap-1.5 rounded-full border border-border bg-foreground/[0.06] px-2.5 py-1 text-xs font-medium text-muted-foreground"
				title="These lyrics have no timing, so they don't follow the song."
			>
				<Info class="size-3.5" />
				Not synced
			</span>
			{#if player.track}
				<p class="text-sm font-medium tracking-[0.14em] text-muted-foreground uppercase">
					{player.track.title} <span aria-hidden="true">·</span> {player.track.artist}
				</p>
			{/if}
		</header>
		{#each stanzas as stanza, i (i)}
			<p class="text-[clamp(24px,2.4vw,34px)] leading-[1.32] font-semibold tracking-[-0.015em] text-foreground/90">
				{#each stanza as text, j (j)}
					{text}<br />
				{/each}
			</p>
		{/each}
	</article>
</div>

<style>
	.scroller {
		scrollbar-width: none;
		mask-image: linear-gradient(to bottom, transparent, black 14%, black 72%, transparent 92%);
	}
</style>
