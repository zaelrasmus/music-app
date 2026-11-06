<script lang="ts">
	import { analyser } from "../../../../data/analyser";
	import { reducedMotion } from "../../../fullscreen/shared/motion.svelte";
	import { onSoundFrame } from "./sound.svelte";

	/**
	 * Tempo, Studio's `TempoPanel` for a narrow column: the BPM in large
	 * figures, four lights stepping with the beat, the position as bar.beat and
	 * a 16-cell phrase strip. No rack frame, sweep line or "Locked" readout: in
	 * the panel the lights carry the beat on their own.
	 *
	 * Lit lights decay through the beat; with reduced motion they switch on
	 * and off without the decay. The downbeat keeps a ring around its light, so
	 * it reads in Mono too, where both hues are the same foreground. Everything
	 * fades with the feed's `active`, so a pause settles the lights.
	 *
	 * Colours come from the tab (`--sound-on`, `--sound-on2`, `--sound-glow`).
	 */

	let bpm = $state(0);
	let beatIndex = $state(0);
	let playing = $state(false);
	const lights: HTMLSpanElement[] = $state([]);

	onSoundFrame((now) => {
		const f = analyser.sample(now);
		const still = reducedMotion.current;
		if (Math.round(f.bpm) !== bpm) bpm = Math.round(f.bpm);
		if (f.beatIndex !== beatIndex) beatIndex = f.beatIndex;
		const on = f.active > 0.05;
		if (on !== playing) playing = on;

		const current = f.beatIndex % 4;
		for (let j = 0; j < 4; j++) {
			const el = lights[j];
			if (!el) continue;
			const lit = j !== current ? 0 : still ? (on ? 1 : 0) : (0.3 + 0.7 * (1 - f.beatPhase) ** 2) * f.active;
			el.style.setProperty("--lit", lit.toFixed(3));
		}
	});

	const bar = $derived(Math.floor(beatIndex / 4) + 1);
	const beat = $derived((beatIndex % 4) + 1);
	const inPhrase = $derived(beatIndex % 16);
	const phrase = $derived(Math.floor(beatIndex / 16) + 1);
</script>

<div class="flex flex-col gap-4">
	<div class="flex items-center justify-between gap-4">
		<p class="flex items-baseline gap-1.5 leading-none tabular-nums">
			<span class="text-[40px] font-semibold tracking-[-0.03em]">{bpm}</span>
			<span class="text-[10px] font-medium tracking-[0.12em] text-muted-foreground uppercase">BPM</span>
		</p>
		<div class="flex items-center gap-2.5" aria-hidden="true">
			{#each [0, 1, 2, 3] as j (j)}
				<span bind:this={lights[j]} class="light" class:down={j === 0} class:still={reducedMotion.current}></span>
			{/each}
		</div>
	</div>

	<div class="flex flex-col gap-2">
		<div class="grid grid-cols-16 gap-[3px]" aria-hidden="true">
			{#each Array.from({ length: 16 }, (_, k) => k) as k (k)}
				<span class="cell" class:past={k < inPhrase} class:now={k === inPhrase && playing} class:bar={k % 4 === 0}></span>
			{/each}
		</div>
		<p class="flex items-center justify-between text-[11px] text-muted-foreground tabular-nums">
			<span class="text-foreground" title="Bar and beat">{bar}.{beat}</span>
			<span>Phrase {phrase}</span>
		</p>
	</div>
</div>

<style>
	.light {
		--lit: 0;
		--on: var(--sound-on);
		width: 14px;
		aspect-ratio: 1;
		border-radius: 999px;
		/* sRGB, not oklch: the greys carry hue 0, and oklch would swing a half-lit light through red. */
		background: color-mix(in srgb, var(--on) calc(var(--lit) * 100%), color-mix(in srgb, var(--foreground) 9%, transparent));
		box-shadow: 0 0 calc(var(--lit) * var(--sound-glow) * 1px) color-mix(in srgb, var(--on) calc(var(--lit) * 70%), transparent);
	}

	/* The downbeat: the second hue (Cover) and a ring that reads in Mono too. */
	.light.down {
		--on: var(--sound-on2);
		outline: 1px solid color-mix(in srgb, var(--foreground) 22%, transparent);
		outline-offset: 3px;
	}

	.light.still {
		box-shadow: none;
		transition: background-color var(--transition-duration-quick) var(--ease-standard);
	}

	.cell {
		height: 6px;
		border-radius: 2px;
		background: color-mix(in srgb, var(--foreground) 7%, transparent);
	}

	.cell.bar {
		background: color-mix(in srgb, var(--foreground) 13%, transparent);
	}

	.cell.past {
		background: color-mix(in srgb, var(--sound-on) 45%, transparent);
	}

	.cell.now {
		background: var(--sound-on2);
	}
</style>
