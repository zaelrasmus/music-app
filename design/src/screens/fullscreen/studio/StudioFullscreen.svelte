<script lang="ts">
	import { cubicOut } from "svelte/easing";
	import { coverSeed } from "../../../data/cover";
	import { paletteFor } from "../../../data/palette";
	import { player } from "../../../data/player.svelte";
	import { fullscreen } from "../fullscreen.svelte";
	import { reducedMotion } from "../shared/motion.svelte";
	import LyricSheet from "./LyricSheet.svelte";
	import QueueTable from "./QueueTable.svelte";
	import Rack from "./Rack.svelte";
	import StudioHeader from "./StudioHeader.svelte";
	import StudioRail from "./StudioRail.svelte";
	import StudioTransport from "./StudioTransport.svelte";

	/*
	 * Direction 03 "Studio": the instrument panel, for people who like to see
	 * the details. A rail of labelled mode tabs on the left, an editorial
	 * header with technical readouts, the mode's panel, and a full-width
	 * transport whose seek is the track's waveform.
	 *
	 * Always drawn in the dark theme (`data-theme="dark"` scopes the tokens):
	 * the backdrop is a dark tint of the cover in both lab themes, so light
	 * tokens would fail contrast on it.
	 */

	let { idle }: { idle: boolean } = $props();

	/** Unique per instance: tab and panel ids. */
	const uid = $props.id();
	const palette = $derived(paletteFor(player.track ? coverSeed(player.track) : ""));
	/** Chrome that dims while you watch. The queue is a working view: never dimmed. */
	const dim = $derived(idle && fullscreen.mode !== "queue");

	/** A short rise on mode change; a plain fade when motion is reduced. */
	function swap(_node: Element) {
		const still = reducedMotion.current;
		return {
			duration: 200,
			easing: cubicOut,
			css: (t: number) => (still ? `opacity: ${t}` : `opacity: ${t}; transform: translateY(${(1 - t) * 8}px)`),
		};
	}
</script>

<div
	data-theme="dark"
	class="studio relative isolate grid h-full w-full overflow-hidden bg-background text-foreground"
	style:--vivid={palette.vivid}
	style:--vivid2={palette.vivid2}
	style:--mid={palette.mid}
	style:--deep={palette.deep}
	style:--deep2={palette.deep2}
	style:--vivid-soft={palette.vividAlpha(0.16)}
	style:--vivid-glow={palette.vividAlpha(0.55)}
>
	<div class="backdrop pointer-events-none absolute inset-0 -z-10" aria-hidden="true"></div>

	<StudioRail {uid} {dim} />

	<div class="flex min-h-0 min-w-0 flex-col">
		<StudioHeader {dim} />
		<div
			id="{uid}-panel"
			role="tabpanel"
			aria-labelledby="{uid}-tab-{fullscreen.mode}"
			class="relative grid min-h-0 flex-1 overflow-hidden"
		>
			{#key fullscreen.mode}
				<div class="col-start-1 row-start-1 min-h-0 min-w-0" in:swap>
					{#if fullscreen.mode === "lyrics"}
						<LyricSheet />
					{:else if fullscreen.mode === "queue"}
						<QueueTable />
					{:else}
						<Rack />
					{/if}
				</div>
			{/key}
		</div>
	</div>

	<StudioTransport {dim} />
</div>

<style>
	.studio {
		container: studio / size;
		grid-template-columns: 5.5rem minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr) auto;
	}

	.studio > :global(footer) {
		grid-column: 1 / -1;
	}

	/* Opaque: the theme background, washed with the cover's two dark tints from
	   opposite corners, and a faint dot grid like a panel's silkscreen. */
	.backdrop {
		background:
			radial-gradient(70% 80% at 0% 0%, color-mix(in oklch, var(--deep) 90%, transparent), transparent 72%),
			radial-gradient(60% 70% at 100% 100%, color-mix(in oklch, var(--deep2) 75%, transparent), transparent 70%),
			var(--background);
		transition: background var(--transition-duration-slow) var(--ease-standard);
	}

	.backdrop::after {
		content: "";
		position: absolute;
		inset: 0;
		background-image: radial-gradient(circle at 1px 1px, oklch(1 0 0 / 0.07) 1px, transparent 1.6px);
		background-size: 22px 22px;
		mask-image: radial-gradient(120% 90% at 30% 20%, black 20%, transparent 85%);
	}
</style>
