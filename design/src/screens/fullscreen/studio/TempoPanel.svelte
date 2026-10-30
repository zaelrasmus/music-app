<script lang="ts">
	import { analyser } from "../../../data/analyser";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import RackPanel from "./RackPanel.svelte";

	/**
	 * Tempo: the BPM in large figures, four lights that step with the beat
	 * (the downbeat in the second hue), the position as bar and beat, and a
	 * 16-cell strip for the phrase. Lit lights decay through the beat; with
	 * reduced motion they simply switch, without the glow.
	 */

	let { expanded, onToggle }: { expanded: boolean; onToggle: () => void } = $props();

	let bpm = $state(0);
	let beatIndex = $state(0);
	let playing = $state(false);
	const lights: HTMLSpanElement[] = $state([]);
	let sweep = $state<HTMLSpanElement | null>(null);

	onFrame((now) => {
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
			const lit = j === current ? (still ? 1 : 0.35 + 0.65 * (1 - f.beatPhase) ** 2) * f.active : 0;
			el.style.setProperty("--lit", lit.toFixed(3));
		}
		if (sweep) sweep.style.transform = `scaleX(${((current + f.beatPhase) / 4) * Math.min(1, f.active * 4)})`;
	});

	const bar = $derived(Math.floor(beatIndex / 4) + 1);
	const beat = $derived((beatIndex % 4) + 1);
	const inPhrase = $derived(beatIndex % 16);
	const phrase = $derived(Math.floor(beatIndex / 16) + 1);
</script>

<RackPanel id="tempo" title="Tempo" meta="4/4" readout={playing ? "Locked" : "Hold"} {expanded} {onToggle}>
	<div class="tempo absolute inset-0 flex flex-col justify-center gap-[clamp(0.5rem,6cqh,1.5rem)] px-5 py-3">
		<div class="flex items-center justify-between gap-4">
			<div class="flex items-baseline gap-2 font-mono leading-none tabular-nums">
				<span class="bpm text-foreground">{bpm}</span>
				<span class="text-[11px] tracking-[0.14em] text-muted-foreground uppercase">BPM</span>
			</div>
			<div class="flex items-center gap-[clamp(0.4rem,2.4cqw,0.875rem)]" aria-hidden="true">
				{#each [0, 1, 2, 3] as j (j)}
					<span bind:this={lights[j]} class="light" class:down={j === 0} class:still={reducedMotion.current}></span>
				{/each}
			</div>
		</div>

		<div class="flex flex-col gap-2">
			<div class="relative h-px w-full bg-border" aria-hidden="true">
				<span bind:this={sweep} class="sweep"></span>
			</div>
			<div class="flex items-center justify-between font-mono text-[11px] text-muted-foreground tabular-nums">
				<span>Bar <span class="text-foreground">{String(bar).padStart(3, "0")}</span> · Beat <span class="text-foreground">{beat}</span></span>
				<span>Phrase {phrase}</span>
			</div>
			<div class="phrase grid grid-cols-16 gap-[3px]" aria-hidden="true">
				{#each Array.from({ length: 16 }, (_, k) => k) as k (k)}
					<span class="cell" class:past={k < inPhrase} class:now={k === inPhrase && playing} class:bar={k % 4 === 0}></span>
				{/each}
			</div>
		</div>
	</div>
</RackPanel>

<style>
	.tempo {
		container-type: size;
	}

	.bpm {
		font-size: clamp(1.75rem, min(16cqw, 30cqh), 5.5rem);
		letter-spacing: -0.04em;
	}

	.light {
		--lit: 0;
		--on: var(--vivid);
		width: clamp(12px, min(7cqw, 14cqh), 26px);
		aspect-ratio: 1;
		border-radius: 999px;
		background: color-mix(in oklch, var(--on) calc(var(--lit) * 100%), oklch(1 0 0 / 0.07));
		box-shadow:
			inset 0 0 0 1px oklch(1 0 0 / 0.1),
			0 0 calc(var(--lit) * 22px) color-mix(in oklch, var(--on) calc(var(--lit) * 80%), transparent);
	}

	.light.down {
		--on: var(--vivid2);
		outline: 1px solid oklch(1 0 0 / 0.18);
		outline-offset: 3px;
	}

	.light.still {
		box-shadow: inset 0 0 0 1px oklch(1 0 0 / 0.1);
		transition: background-color var(--transition-duration-base) var(--ease-standard);
	}

	.sweep {
		position: absolute;
		inset: -1px 0;
		background: linear-gradient(90deg, var(--vivid), var(--vivid2));
		transform-origin: left;
		transform: scaleX(0);
	}

	/* Short panels drop the phrase strip first. */
	@container (height < 8.5rem) {
		.phrase {
			display: none;
		}
	}

	.cell {
		height: 6px;
		border-radius: 1px;
		background: oklch(1 0 0 / 0.07);
	}

	.cell.bar {
		background: oklch(1 0 0 / 0.13);
	}

	.cell.past {
		background: color-mix(in oklch, var(--vivid) 45%, transparent);
	}

	.cell.now {
		background: var(--vivid2);
	}
</style>
