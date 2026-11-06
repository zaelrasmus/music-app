<script lang="ts">
	import Languages from "@lucide/svelte/icons/languages";
	import Minus from "@lucide/svelte/icons/minus";
	import Plus from "@lucide/svelte/icons/plus";
	import TextSearch from "@lucide/svelte/icons/text-search";
	import type { TrackLyrics } from "../../../../data/lyrics";
	import { lyricsTools } from "./lyrics-tools.svelte";

	/**
	 * The Lyrics tab's tools, one compact row after the header of the app's
	 * `lyrics-view.svelte`: Synced / Not synced, the romanised switch, the
	 * offset stepper and "Wrong lyrics?". Fits the panel's 280px minimum, so
	 * the picker entry is an icon with its words in the tooltip.
	 */

	interface Props {
		trackId: number;
		lyrics: TrackLyrics;
		/** Opens "Which one is this?". */
		onSearch: () => void;
	}

	let { trackId, lyrics, onSearch }: Props = $props();

	const synced = $derived(lyrics.kind === "synced");
	const offset = $derived(lyricsTools.offset(trackId));

	/** "+0.3s", "−1.2s", "0.0s": the app's `formatOffset`. */
	function formatOffset(ms: number) {
		const sign = ms > 0 ? "+" : ms < 0 ? "−" : "";
		return `${sign}${(Math.abs(ms) / 1000).toFixed(1)}s`;
	}

	const ghost =
		"grid size-7 shrink-0 place-items-center rounded-md text-muted-foreground transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] hover:text-foreground focus-visible:bg-foreground/[0.06] focus-visible:text-foreground focus-visible:outline-none";
</script>

<div class="flex h-9 shrink-0 items-center gap-1 px-4">
	<!--
	  Says whether these follow the music: without it, lyrics that never move
	  read as the sync being broken rather than absent.
	-->
	{#if lyrics.kind !== "instrumental"}
		<span
			class="rounded-full px-2 py-0.5 text-[10px] font-medium {synced
				? 'bg-foreground/10 text-foreground'
				: 'bg-foreground/[0.04] text-muted-foreground'}"
		>
			{synced ? "Synced" : "Not synced"}
		</span>
	{/if}

	<div class="flex-1"></div>

	<!-- Only offered where there is something to switch to. -->
	{#if lyrics.romanised?.length}
		<button
			type="button"
			class="{ghost} {lyricsTools.romanised ? 'bg-foreground/10 text-foreground' : ''}"
			aria-pressed={lyricsTools.romanised}
			aria-label="Romanised lyrics"
			title="Show the romanised lyrics"
			onclick={() => (lyricsTools.romanised = !lyricsTools.romanised)}
		>
			<Languages class="size-4" />
		</button>
	{/if}

	<!--
	  The offset. A video upload carries an intro the release does not, so
	  lyrics timed against the release run late by a fixed amount; nothing else
	  can fix that. The sign is the app's fullscreen `offset-control.svelte`
	  (LRC): "+" shows them earlier, "−" later, and the value matches the
	  button pressed. A click on the value resets it. `[` and `]` work while
	  this tab is showing.
	-->
	{#if synced}
		<div class="flex items-center text-[11px]" role="group" aria-label="Lyrics timing">
			<button
				type="button"
				class={ghost}
				aria-label="Show the lyrics 0.1 s later"
				title="Lyrics early? Show them 0.1 s later  ( ] )"
				onclick={() => lyricsTools.nudge(trackId, -1)}
			>
				<Minus class="size-3.5" />
			</button>
			<button
				type="button"
				class="h-7 w-11 rounded-md text-center tabular-nums transition-colors duration-quick ease-standard hover:bg-foreground/[0.06] focus-visible:bg-foreground/[0.06] focus-visible:outline-none {offset === 0
					? 'text-muted-foreground'
					: 'text-foreground'}"
				aria-label="Lyrics offset {formatOffset(offset)}. Reset to zero"
				title={offset === 0 ? "Lyrics offset" : "Reset the offset"}
				onclick={() => lyricsTools.resetOffset(trackId)}
			>
				{formatOffset(offset)}
			</button>
			<button
				type="button"
				class={ghost}
				aria-label="Show the lyrics 0.1 s earlier"
				title="Lyrics late? Show them 0.1 s earlier  ( [ )"
				onclick={() => lyricsTools.nudge(trackId, 1)}
			>
				<Plus class="size-3.5" />
			</button>
		</div>
	{/if}

	<!-- Always reachable: a confident match can still be the wrong song. -->
	<button id="lyrics-search" type="button" class={ghost} aria-label="Wrong lyrics?" title="Wrong lyrics? Search for others" onclick={onSearch}>
		<TextSearch class="size-4" />
	</button>
</div>
