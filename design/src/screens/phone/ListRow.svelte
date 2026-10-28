<script lang="ts">
	import EllipsisVertical from "@lucide/svelte/icons/ellipsis-vertical";
	import type { Snippet } from "svelte";

	/**
	 * The row every Android list draws (`ListRow` in `TrackRows.kt`): leading
	 * artwork, two lines of text, an optional trailing figure, then the menu
	 * button. The whole row is the tap target; pressed, not hovered.
	 */
	interface Props {
		title: string;
		subtitle?: string | null;
		trailing?: string | null;
		onclick: () => void;
		leading: Snippet;
	}

	let { title, subtitle = null, trailing = null, onclick, leading }: Props = $props();
</script>

<div
	class="flex w-full items-center gap-3 py-1.5 pl-4 transition-colors duration-quick ease-standard active:bg-foreground/10"
	role="button"
	tabindex="0"
	{onclick}
	onkeydown={(e) => {
		if (e.key === "Enter" || e.key === " ") onclick();
	}}
>
	{@render leading()}
	<div class="flex min-w-0 flex-1 flex-col">
		<span class="truncate text-base">{title}</span>
		{#if subtitle}
			<span class="truncate text-xs text-muted-foreground">{subtitle}</span>
		{/if}
	</div>
	{#if trailing}
		<span class="shrink-0 text-xs text-muted-foreground tabular-nums">{trailing}</span>
	{/if}
	<button
		type="button"
		class="grid size-12 shrink-0 place-items-center rounded-full text-muted-foreground transition-colors duration-quick ease-standard active:bg-foreground/10"
		aria-label="More options for {title}"
		onclick={(e) => e.stopPropagation()}
	>
		<EllipsisVertical class="size-5" />
	</button>
</div>
