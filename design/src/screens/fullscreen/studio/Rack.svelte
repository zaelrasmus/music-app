<script lang="ts">
	import { flushSync, tick } from "svelte";
	import { analyser } from "../../../data/analyser";
	import { player } from "../../../data/player.svelte";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import MetersPanel from "./MetersPanel.svelte";
	import ScopePanel from "./ScopePanel.svelte";
	import SpectrogramPanel from "./SpectrogramPanel.svelte";
	import SpectrumPanel from "./SpectrumPanel.svelte";
	import TempoPanel from "./TempoPanel.svelte";

	/**
	 * The visualizer as a rack of instruments: spectrum, stereo meters,
	 * spectrogram, oscilloscope and tempo. A click (or Enter) on a panel
	 * enlarges it to the whole rack and back, morphing with a view
	 * transition where the browser has one; Esc also returns, and is kept
	 * from the shell so it does not leave fullscreen at the same time.
	 */

	type PanelId = "spectrum" | "meters" | "spectrogram" | "scope" | "tempo";
	const TITLES: Record<PanelId, string> = {
		spectrum: "Spectrum",
		meters: "Meters",
		spectrogram: "Spectrogram",
		scope: "Scope",
		tempo: "Tempo",
	};

	const PANELS: PanelId[] = ["spectrum", "meters", "spectrogram", "scope", "tempo"];

	let expanded = $state<PanelId | null>(null);
	let rack = $state<HTMLElement | null>(null);
	let energy = $state(0);
	let sinceEnergy = 0;

	onFrame((now, dt) => {
		sinceEnergy += dt;
		if (sinceEnergy < 0.2) return;
		sinceEnergy = 0;
		energy = analyser.sample(now).energy;
	});

	function toggle(id: PanelId) {
		const was = expanded;
		const apply = () => {
			expanded = expanded === id ? null : id;
			flushSync();
		};
		if (!reducedMotion.current && typeof document.startViewTransition === "function") {
			document.startViewTransition(apply);
		} else {
			apply();
		}
		// Focus stays on the panel that was toggled.
		if (was === id) tick().then(() => rack?.querySelector<HTMLElement>(`[data-panel="${id}"] button`)?.focus());
	}

	// While a panel is enlarged, Esc restores the rack and stops there.
	$effect(() => {
		if (!expanded) return;
		const id = expanded;
		const onkeydown = (event: KeyboardEvent) => {
			if (event.key !== "Escape") return;
			event.preventDefault();
			event.stopImmediatePropagation();
			toggle(id);
		};
		window.addEventListener("keydown", onkeydown, true);
		return () => window.removeEventListener("keydown", onkeydown, true);
	});
</script>

<div class="flex h-full min-h-0 flex-col">
	<!-- Toolbar -->
	<div class="flex h-12 shrink-0 items-center gap-4 border-y border-border/60 bg-background/35 px-8">
		<span class="font-mono text-[10.5px] tracking-[0.16em] text-foreground uppercase">Rack</span>
		<span
			class="hidden h-[1.375rem] items-center rounded-full border border-border px-2 font-mono text-[10px] tracking-[0.08em] text-muted-foreground uppercase @min-[48rem]/studio:inline-flex"
			title="The desktop engine has no analyser tap yet; the lab simulates the feed."
		>
			Feed · simulated
		</span>
		{#if expanded}
			<span class="truncate text-xs text-muted-foreground">
				{TITLES[expanded]} · click the panel or press <kbd class="font-mono text-foreground">Esc</kbd> to return
			</span>
		{:else}
			<span class="truncate text-xs text-muted-foreground">Click a panel to enlarge it</span>
		{/if}
		<span class="ml-auto flex items-center gap-2 font-mono text-[10.5px] tracking-[0.12em] whitespace-nowrap text-muted-foreground uppercase">
			Signal
			<span class="relative h-1 w-16 overflow-hidden rounded-full bg-muted" aria-hidden="true">
				<span
					class="absolute inset-y-0 left-0 rounded-full bg-[var(--vivid)] transition-[width] duration-base ease-standard"
					style:width="{Math.min(1, energy * 2.2) * 100}%"
				></span>
			</span>
			<span class="w-12 text-foreground">{player.playing ? "Live" : "Idle"}</span>
		</span>
	</div>

	<div
		bind:this={rack}
		class="rack @container/rack grid min-h-0 flex-1 gap-3 px-8 pt-4 pb-5"
		class:solo={expanded !== null}
		data-expanded={expanded}
	>
		{#each PANELS as id (id)}
			<div class="cell grid min-h-0 min-w-0" data-panel={id} style:grid-area={id} hidden={expanded !== null && expanded !== id}>
				{#if id === "spectrum"}
					<SpectrumPanel expanded={expanded === id} onToggle={() => toggle(id)} />
				{:else if id === "meters"}
					<MetersPanel expanded={expanded === id} onToggle={() => toggle(id)} />
				{:else if id === "spectrogram"}
					<SpectrogramPanel expanded={expanded === id} onToggle={() => toggle(id)} />
				{:else if id === "scope"}
					<ScopePanel expanded={expanded === id} onToggle={() => toggle(id)} />
				{:else}
					<TempoPanel expanded={expanded === id} onToggle={() => toggle(id)} />
				{/if}
			</div>
		{/each}
	</div>
</div>

<style>
	.rack {
		grid-template-columns: repeat(4, minmax(0, 1fr));
		grid-template-rows: minmax(0, 1.25fr) minmax(0, 1fr);
		grid-template-areas:
			"spectrum spectrum spectrum meters"
			"spectrogram spectrogram scope tempo";
	}

	@container rack (width < 58rem) {
		.rack {
			grid-template-columns: repeat(3, minmax(0, 1fr));
			grid-template-areas:
				"spectrum spectrum meters"
				"spectrogram scope tempo";
		}
	}

	.rack.solo {
		grid-template-columns: minmax(0, 1fr);
		grid-template-rows: minmax(0, 1fr);
		grid-template-areas: "solo";
	}

	.rack.solo .cell:not([hidden]) {
		grid-area: solo !important;
	}

	.cell[hidden] {
		display: none;
	}

	:global(::view-transition-group(studio-rack-spectrum)),
	:global(::view-transition-group(studio-rack-meters)),
	:global(::view-transition-group(studio-rack-spectrogram)),
	:global(::view-transition-group(studio-rack-scope)),
	:global(::view-transition-group(studio-rack-tempo)) {
		animation-duration: var(--transition-duration-slow);
		animation-timing-function: var(--ease-emphasized);
	}
</style>
