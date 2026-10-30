<script lang="ts">
	import GripVertical from "@lucide/svelte/icons/grip-vertical";
	import ListStart from "@lucide/svelte/icons/list-start";
	import X from "@lucide/svelte/icons/x";
	import { coverSeed } from "../../../data/cover";
	import { formatTime } from "../../../data/format";
	import { player } from "../../../data/player.svelte";
	import type { Track } from "../../../data/tracks";
	import CoverArt from "../../shared/CoverArt.svelte";
	import { drag, nudge } from "./queue-ops.svelte";
	import Tip from "./Tip.svelte";

	/**
	 * One compact row of the "Later" list, or of "Played" (`played`: dimmed,
	 * no editing, a click plays it again). A click plays it; hover or focus
	 * shows play next and remove; drag by the row (the grip shows where), or
	 * Alt+Up / Alt+Down from the keyboard.
	 */
	interface Props {
		track: Track;
		/** Queue index. */
		index: number;
		/** Right column: "in 12:40" for Later, the duration for Played. */
		meta: string;
		played?: boolean;
	}

	let { track, index, meta, played = false }: Props = $props();

	const dropHere = $derived(!played && drag.before === index && drag.from !== index && drag.from !== index - 1);
	const dropAfter = $derived(!played && drag.before === index + 1 && drag.from !== index && drag.from !== index + 1);

	function key(event: KeyboardEvent) {
		if (played || !event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
		event.preventDefault();
		event.stopPropagation();
		void nudge(index, event.key === "ArrowDown" ? 1 : -1);
	}

	const action =
		"group/tip relative grid size-7 place-items-center rounded-full text-muted-foreground transition-colors duration-quick ease-standard hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none disabled:opacity-35";
</script>

<li
	class="group/row relative flex h-12 items-center gap-3 rounded-lg px-2 transition-[background-color,opacity] duration-quick ease-standard hover:bg-foreground/[0.06] focus-within:bg-foreground/[0.06] {played
		? 'opacity-60 hover:opacity-100 focus-within:opacity-100'
		: 'cursor-grab active:cursor-grabbing'}"
	class:opacity-40={drag.from === index}
	draggable={played ? "false" : "true"}
	ondragstart={(e) => !played && drag.start(e, index)}
	ondragover={(e) => !played && drag.over(e, index, "y")}
	ondragend={() => drag.end()}
>
	{#if dropHere}<span class="drop -top-px"></span>{/if}
	{#if dropAfter}<span class="drop -bottom-px"></span>{/if}

	<button
		type="button"
		data-qid={played ? undefined : track.id}
		class="absolute inset-0 rounded-lg focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
		aria-label="Play {track.title} by {track.artist}"
		aria-keyshortcuts={played ? undefined : "Alt+ArrowUp Alt+ArrowDown"}
		onclick={() => player.jumpTo(index)}
		onkeydown={key}
	></button>

	<span class="pointer-events-none relative grid w-4 shrink-0 place-items-center text-muted-foreground">
		{#if !played}
			<GripVertical class="size-3.5 opacity-0 transition-opacity duration-quick group-hover/row:opacity-100" />
		{/if}
	</span>
	<CoverArt seed={coverSeed(track)} glyph={false} class="pointer-events-none size-9 rounded-md" />
	<span class="pointer-events-none flex min-w-0 flex-1 flex-col">
		<span class="truncate text-sm leading-tight font-medium">{track.title}</span>
		<span class="truncate text-xs leading-tight text-muted-foreground">{track.artist}</span>
	</span>

	<span class="pointer-events-none shrink-0 text-xs text-muted-foreground tabular-nums group-focus-within/row:hidden group-hover/row:hidden">
		{meta}
	</span>
	<span class="relative hidden shrink-0 items-center gap-0.5 group-focus-within/row:flex group-hover/row:flex">
		{#if played}
			<span class="text-xs text-muted-foreground tabular-nums">{formatTime(track.durationSecs)}</span>
		{:else}
			<button
				type="button"
				class={action}
				aria-label="Play {track.title} next"
				disabled={index === player.index + 1}
				onclick={() => player.playNext(index)}
			>
				<ListStart class="size-4" />
				<Tip label="Play next" />
			</button>
			<button type="button" class={action} aria-label="Remove {track.title} from the queue" onclick={() => player.removeAt(index)}>
				<X class="size-4" />
				<Tip label="Remove" />
			</button>
		{/if}
	</span>
</li>

<style>
	.drop {
		position: absolute;
		left: 8px;
		right: 8px;
		height: 2px;
		border-radius: 999px;
		background: white;
		box-shadow: 0 0 12px 1px rgb(255 255 255 / 0.5);
		z-index: 1;
	}
</style>
