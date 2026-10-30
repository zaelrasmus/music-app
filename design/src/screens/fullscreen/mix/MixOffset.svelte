<script lang="ts">
	import Minus from "@lucide/svelte/icons/minus";
	import Plus from "@lucide/svelte/icons/plus";
	import { player } from "../../../data/player.svelte";
	import { formatOffset, lyricOffsets, nudgeOffset, offsetFor } from "./mix.svelte";

	/**
	 * The lyric offset for the playing track, a quiet pill: "−", the value
	 * ("+0.2 s", click to reset to zero), "+". Steps of 0.1 s with the LRC
	 * sign: "+" shows the lyrics earlier (they ran late), "−" later. Only for
	 * synced lyrics; the root places it at the bottom-left of the lyrics pane.
	 * The value stays enabled at zero, so a keyboard reset keeps its focus.
	 */
	const trackId = $derived(player.trackId);
	const offsetMs = $derived(offsetFor(trackId));

	const step =
		"grid h-full w-8 place-items-center rounded-full text-foreground/70 transition-colors duration-quick ease-standard hover:bg-foreground/10 hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none";
</script>

<div
	class="flex h-9 items-center rounded-full border border-foreground/10 bg-foreground/6 p-0.5 text-xs font-medium"
	role="group"
	aria-label="Lyrics timing"
>
	<span class="pr-1 pl-2.5 text-muted-foreground" aria-hidden="true">Timing</span>
	<button
		type="button"
		class={step}
		aria-label="Show the lyrics 0.1 s later"
		title="Lyrics early? Show them 0.1 s later"
		disabled={trackId === null}
		onclick={() => trackId !== null && nudgeOffset(trackId, -1)}
	>
		<Minus class="size-3.5" />
	</button>
	<button
		type="button"
		class="h-full min-w-14 rounded-full px-1.5 text-center tabular-nums transition-colors duration-quick ease-standard hover:bg-foreground/10 focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {offsetMs ===
		0
			? 'text-muted-foreground'
			: 'text-foreground'}"
		aria-label="Lyrics offset {formatOffset(offsetMs)}. Reset to zero"
		title={offsetMs === 0 ? "Lyrics offset" : "Reset the offset"}
		disabled={trackId === null}
		onclick={() => trackId !== null && lyricOffsets.set(trackId, 0)}
	>
		{formatOffset(offsetMs)}
	</button>
	<button
		type="button"
		class={step}
		aria-label="Show the lyrics 0.1 s earlier"
		title="Lyrics late? Show them 0.1 s earlier"
		disabled={trackId === null}
		onclick={() => trackId !== null && nudgeOffset(trackId, 1)}
	>
		<Plus class="size-3.5" />
	</button>
</div>
