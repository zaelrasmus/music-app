<script lang="ts">
	import X from "@lucide/svelte/icons/x";
	import { tick } from "svelte";
	import {
		bandLabel,
		CENTRES,
		equalizer,
		GAIN_STEP_DB,
		MAX_GAIN_DB,
		PRESET_NAME_MAX,
		PRESETS,
		SIMPLE_GROUPS,
		type Preset,
		type SimpleGroup,
	} from "../../../../data/equalizer.svelte";
	import { reducedMotion } from "../../../fullscreen/shared/motion.svelte";
	import { rightPanel, scrollWithinPanel } from "../right-panel.svelte";
	import SoundSpectrum from "./SoundSpectrum.svelte";
	import SoundSwitch from "./SoundSwitch.svelte";

	/**
	 * The Equalizer section of the Sound stack (S27a, S27d): the app's ten
	 * bands, presets and ±12 dB, with the interaction redrawn for a panel you
	 * keep open beside the music (L28), not Settings' row of vertical sliders.
	 *
	 * Two layers over the same ten gains (S28b), "Simple / Detailed" in the
	 * heading, remembered (`equalizer.detailed`):
	 *
	 * - Simple (default), for listeners who do not think in hertz: the presets,
	 *   the graph read-only, and three sliders, Bass, Voice and Treble, each
	 *   moving a group of bands by fixed weights (`SIMPLE_GROUPS`). A slider
	 *   shows the level read back from its bands, so after a preset or a
	 *   Detailed edit it already sits where the curve is. Click or drag sets
	 *   it (absolute, as any horizontal slider); double-click puts it back to
	 *   0; keys: arrows ±0.5 dB, PageUp/PageDown ±3 dB, Home 0 dB.
	 * - Detailed: the curve is the control. Each of its ten points sits on a
	 *   faint vertical fader track (+12 to −12 dB), so they read as ten
	 *   faders joined by one line. Each point is a slider; dragging is
	 *   relative (a click alone never changes a band) over its whole column,
	 *   so the 10px dot need not be hit exactly; double-click puts it back to
	 *   0. Keys: Up/Right +0.5 dB, Down/Left −0.5 dB, PageUp/PageDown ±3 dB,
	 *   Home 0 dB.
	 *
	 * One graph in both (S28c): the live spectrum with peak caps
	 * (`SoundSpectrum`, on the band axis, so a moved band bends the bars right
	 * under it) with the curve over it. The Sound stack has no other spectrum.
	 *
	 * - Preset chips preview before they apply: hover or focus draws the
	 *   preset as a dashed ghost over the curve; a click applies it. Saved
	 *   curves follow the built-ins, each with a small remove ×.
	 * - "Compare" is held, not toggled: the curve is skipped while the button
	 *   is down (pointer, or Space/Enter held) and back on release, so an A/B
	 *   never leaves the EQ off by mistake.
	 * - A boost above `HEADROOM_DB` gets one line saying the overall level is
	 *   lowered to make room (the real pre-gain is the core's, REPLICATION.md).
	 *
	 * Off, the curve and chips go muted but stay editable: shaping a curve
	 * before switching it on is normal. Monochrome (S2); the lab's Cover
	 * colour tints the curve line, points and Simple sliders only
	 * (`--sound-on`, set by SoundSections). The spectrum draws only while the
	 * Sound content is on screen, settles on pause, and is left out with
	 * reduced motion.
	 */

	/** Room above +12 and below −12 for the dots and the readout. */
	const PAD = 10;
	/** Simple's graph is a picture of the effect, not a control: shorter than Detailed's 112px. */
	const SIMPLE_HEIGHT = 80;
	const DETAILED_HEIGHT = 112;
	/** How long Details' Sound section takes to unfold before the scroll target is final. */
	const SETTLE_MS = 220;

	const uid = $props.id();

	const layers = [
		{ detailed: false, label: "Simple" },
		{ detailed: true, label: "Detailed" },
	];

	let section = $state<HTMLElement | null>(null);
	let width = $state(0);
	let height = $state(0);

	/** The preset under the pointer or focus, drawn as a ghost; never applied by itself. */
	let preview = $state<Preset | null>(null);
	/** The band hovered, focused or dragged, for the readout. */
	let hot = $state<number | null>(null);
	let dragging = $state<{ band: number; y: number; gain: number } | null>(null);
	/** The label of the Simple slider being dragged (a label, since `$state` would proxy the group object). */
	let sliding = $state<string | null>(null);

	let naming = $state(false);
	let name = $state("");
	let nameInput = $state<HTMLInputElement | null>(null);

	const on = $derived(equalizer.enabled);
	const muted = $derived(!on || equalizer.bypassed);
	const customs = $derived(equalizer.customPresets);
	const detailed = $derived(equalizer.detailed);

	function x(i: number): number {
		return ((i + 0.5) / CENTRES.length) * width;
	}

	function y(db: number): number {
		const mid = height / 2;
		return mid - (db / MAX_GAIN_DB) * (mid - PAD);
	}

	/** dB per pixel of vertical drag: the full range over the drawable height. */
	const dbPerPx = $derived(height > 2 * PAD ? (2 * MAX_GAIN_DB) / (height - 2 * PAD) : 0);

	/**
	 * A monotone cubic through the points (Fritsch-Carlson), flat out to both
	 * edges: smooth like a filter response, but never overshooting a point,
	 * so the line never shows a boost no band has.
	 */
	function curvePath(gains: readonly number[]): string {
		if (width === 0 || height === 0) return "";
		const px = gains.map((_, i) => x(i));
		const py = gains.map((g) => y(g));
		const n = px.length;
		const slope = px.slice(0, -1).map((_, i) => (py[i + 1] - py[i]) / (px[i + 1] - px[i]));
		const tangent = px.map((_, i) => {
			if (i === 0) return slope[0];
			if (i === n - 1) return slope[n - 2];
			const a = slope[i - 1];
			const b = slope[i];
			return a * b <= 0 ? 0 : (2 * a * b) / (a + b);
		});
		let d = `M0,${py[0]} L${px[0]},${py[0]}`;
		for (let i = 0; i < n - 1; i++) {
			const h = (px[i + 1] - px[i]) / 3;
			d += ` C${px[i] + h},${py[i] + tangent[i] * h} ${px[i + 1] - h},${py[i + 1] - tangent[i + 1] * h} ${px[i + 1]},${py[i + 1]}`;
		}
		return `${d} L${width},${py[n - 1]}`;
	}

	const curve = $derived(curvePath(equalizer.gains));
	/** The same line closed along the zero line, for a faint fill that shows boost against cut. */
	const area = $derived(curve ? `${curve} L${width},${y(0)} L0,${y(0)} Z` : "");
	const ghost = $derived(
		preview && preview.gains.some((g, i) => g !== equalizer.gains[i]) ? curvePath(preview.gains) : "",
	);

	/** The exact centre for screen readers and the readout ("31.5 Hz", "1 kHz"); the axis keeps the app's short labels. */
	function hzText(hz: number): string {
		return hz >= 1000 ? `${hz / 1000} kHz` : `${hz} Hz`;
	}

	function dbText(db: number): string {
		if (db === 0) return "0 dB";
		return `${db > 0 ? "+" : "−"}${Math.abs(db)} dB`;
	}

	// ── Bands ────────────────────────────────────────────────────────────

	function bandKey(event: KeyboardEvent, band: number) {
		const gain = equalizer.gains[band];
		const step: Record<string, number> = {
			ArrowUp: GAIN_STEP_DB,
			ArrowRight: GAIN_STEP_DB,
			ArrowDown: -GAIN_STEP_DB,
			ArrowLeft: -GAIN_STEP_DB,
			PageUp: 3,
			PageDown: -3,
		};
		if (event.key === "Home") equalizer.setBand(band, 0);
		else if (event.key in step) equalizer.setBand(band, gain + step[event.key]);
		else return;
		event.preventDefault();
	}

	function bandDown(event: PointerEvent, band: number) {
		if (event.button !== 0) return;
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		(event.currentTarget as HTMLElement).focus();
		dragging = { band, y: event.clientY, gain: equalizer.gains[band] };
		event.preventDefault();
	}

	function bandMove(event: PointerEvent) {
		if (!dragging) return;
		equalizer.setBand(dragging.band, dragging.gain - (event.clientY - dragging.y) * dbPerPx);
	}

	function bandUp() {
		dragging = null;
	}

	// ── Compare (held) ───────────────────────────────────────────────────

	function hold(down: boolean) {
		equalizer.bypassed = down && equalizer.shaping;
	}

	function compareKey(event: KeyboardEvent, down: boolean) {
		if (event.key !== " " && event.key !== "Enter") return;
		event.preventDefault();
		if (down && event.repeat) return;
		hold(down);
	}

	// ── Save as preset ───────────────────────────────────────────────────

	async function startNaming() {
		naming = true;
		name = "";
		await tick();
		nameInput?.focus();
	}

	async function saveName() {
		const saved = equalizer.savePreset(name);
		naming = false;
		if (!saved) return;
		await tick();
		// The new chip, now selected, takes the focus the field had.
		section?.querySelector<HTMLElement>(`[data-preset="${CSS.escape(saved)}"]`)?.focus();
	}

	function nameKey(event: KeyboardEvent) {
		if (event.key === "Enter") {
			event.preventDefault();
			void saveName();
		} else if (event.key === "Escape") {
			event.preventDefault();
			event.stopPropagation();
			naming = false;
		}
	}

	// ── Scroll request from the player bar's EQ button ──────────────────

	$effect(() => {
		if (!section || !rightPanel.takeEqualizerRequest()) return;
		const target = section;
		// Waits out Details' unfold and the panel's own open, so the target has its final place.
		const timer = setTimeout(() => scrollWithinPanel(target, "start", !reducedMotion.current), SETTLE_MS);
		return () => clearTimeout(timer);
	});

	// ── Simple sliders ───────────────────────────────────────────────────

	/** Where a group's level sits along its slider, 0 to 100 (−12 to +12 dB). */
	function place(db: number): number {
		return ((db + MAX_GAIN_DB) / (2 * MAX_GAIN_DB)) * 100;
	}

	function groupKey(event: KeyboardEvent, group: SimpleGroup) {
		const value = equalizer.groupGain(group);
		const step: Record<string, number> = {
			ArrowUp: GAIN_STEP_DB,
			ArrowRight: GAIN_STEP_DB,
			ArrowDown: -GAIN_STEP_DB,
			ArrowLeft: -GAIN_STEP_DB,
			PageUp: 3,
			PageDown: -3,
		};
		if (event.key === "Home") equalizer.setGroup(group, 0);
		else if (event.key in step) equalizer.setGroup(group, value + step[event.key]);
		else return;
		event.preventDefault();
	}

	/** The level under the pointer: the track's full width is the full range. */
	function groupAt(event: PointerEvent, el: HTMLElement): number {
		const rect = el.getBoundingClientRect();
		const at = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
		return at * 2 * MAX_GAIN_DB - MAX_GAIN_DB;
	}

	function groupDown(event: PointerEvent, group: SimpleGroup) {
		if (event.button !== 0) return;
		const el = event.currentTarget as HTMLElement;
		el.setPointerCapture(event.pointerId);
		el.focus();
		sliding = group.label;
		equalizer.setGroup(group, groupAt(event, el));
		event.preventDefault();
	}

	function groupMove(event: PointerEvent, group: SimpleGroup) {
		if (sliding !== group.label) return;
		equalizer.setGroup(group, groupAt(event, event.currentTarget as HTMLElement));
	}
</script>

{#snippet chip(preset: Preset, custom: boolean)}
	{@const selected = equalizer.activePreset === preset.name}
	<span class="chip" data-selected={selected}>
		<button
			type="button"
			class="chip-main focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
			data-preset={preset.name}
			aria-pressed={selected}
			onclick={() => equalizer.applyPreset(preset)}
			onpointerenter={() => (preview = preset)}
			onpointerleave={() => (preview = null)}
			onfocus={() => (preview = preset)}
			onblur={() => (preview = null)}
		>
			{preset.name}
		</button>
		{#if custom}
			<button
				type="button"
				class="chip-remove focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				aria-label="Remove the preset {preset.name}"
				title="Remove"
				onclick={() => equalizer.removePreset(preset.name)}
			>
				<X class="size-3" />
			</button>
		{/if}
	</span>
{/snippet}

{#snippet simpleSlider(group: SimpleGroup)}
	{@const value = equalizer.groupGain(group)}
	{@const at = place(value)}
	<div class="flex items-center gap-3">
		<span class="simple-label text-[13px]" aria-hidden="true">{group.label}</span>
		<div
			role="slider"
			tabindex="0"
			class="simple"
			data-dragging={sliding === group.label}
			style:--at="{at}%"
			aria-label={group.label}
			aria-valuemin={-MAX_GAIN_DB}
			aria-valuemax={MAX_GAIN_DB}
			aria-valuenow={value}
			aria-valuetext="{group.label}, {dbText(value)}"
			aria-orientation="horizontal"
			onkeydown={(event) => groupKey(event, group)}
			onpointerdown={(event) => groupDown(event, group)}
			onpointermove={(event) => groupMove(event, group)}
			onpointerup={() => (sliding = null)}
			onpointercancel={() => (sliding = null)}
			ondblclick={() => equalizer.setGroup(group, 0)}
		>
			<span class="simple-track" aria-hidden="true"></span>
			<!-- Filled from 0 dB out to the level, so a boost and a cut read apart at a glance. -->
			<span
				class="simple-fill"
				style:left="{Math.min(50, at)}%"
				style:width="{Math.abs(at - 50)}%"
				aria-hidden="true"
			></span>
			<span class="simple-zero" aria-hidden="true"></span>
			<span class="simple-thumb" aria-hidden="true"></span>
		</div>
		<span class="simple-value text-[11px] text-muted-foreground tabular-nums" aria-hidden="true">{dbText(value)}</span>
	</div>
{/snippet}

<section
	bind:this={section}
	aria-labelledby="{uid}-heading"
	style:--eq-line={muted ? "var(--muted-foreground)" : "var(--sound-on, var(--foreground))"}
>
	<div class="mb-3 flex items-center gap-4">
		<h3 id="{uid}-heading" class="flex-1 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase">
			Equalizer
		</h3>
		<!--
		  Which layer: two words, the active one bright, as the Queue tab's view
		  switch. In the heading row, not beside the chips: the chips wrap, and
		  a control at the end of a wrapping row moves around with them.
		-->
		<div class="flex items-center gap-2.5" role="group" aria-label="Equalizer view">
			{#each layers as layer (layer.label)}
				<button
					type="button"
					class="layer"
					data-on={detailed === layer.detailed}
					aria-pressed={detailed === layer.detailed}
					onclick={() => {
						hot = null;
						equalizer.setDetailed(layer.detailed);
					}}
				>
					{layer.label}
				</button>
			{/each}
		</div>
		<SoundSwitch checked={on} label="Equalizer on" onchange={(value) => equalizer.setEnabled(value)} />
	</div>

	<!-- Off, the chips and curve recede but keep working: a curve is often shaped before it is switched on. -->
	<div class="flex flex-wrap gap-1.5" role="group" aria-label="Presets" style:opacity={on ? 1 : 0.6}>
		{#each PRESETS as preset (preset.name)}
			{@render chip(preset, false)}
		{/each}
		{#each customs as preset (preset.name)}
			{@render chip(preset, true)}
		{/each}
		{#if equalizer.activePreset === null}
			<!-- Not a button: "Custom" is where you are, not somewhere to go. -->
			<span class="chip chip-static" data-selected="true">Custom</span>
		{/if}
	</div>

	<!-- One graph for both layers: the spectrum, then (Detailed) the fader tracks, the curve, the points. -->
	<div class="mt-4">
		<div
			class="relative"
			style:height="{detailed ? DETAILED_HEIGHT : SIMPLE_HEIGHT}px"
			bind:clientWidth={width}
			bind:clientHeight={height}
		>
			{#if !reducedMotion.current}
				<SoundSpectrum />
			{/if}
			{#if detailed}
				<!-- Under the curve, so the line reads as joining ten faders rather than crossing them. -->
				{#each CENTRES as hz, band (hz)}
					<span
						class="fader"
						style:left="{((band + 0.5) / CENTRES.length) * 100}%"
						style:top="{y(MAX_GAIN_DB)}px"
						style:height="{Math.max(0, y(-MAX_GAIN_DB) - y(MAX_GAIN_DB))}px"
						aria-hidden="true"
					></span>
				{/each}
			{/if}
			<svg class="curve absolute inset-0 size-full" viewBox="0 0 {width || 1} {height || 1}" aria-hidden="true">
				<line x1="0" x2={width} y1={y(0)} y2={y(0)} class="zero" />
				{#if area}<path d={area} class="area" />{/if}
				{#if curve}<path d={curve} class="line" />{/if}
				{#if ghost}<path d={ghost} class="ghost" />{/if}
			</svg>

			{#if detailed && hot !== null}
				<!-- Which band, and where it sits: the points carry no figures of their own. -->
				<span class="pointer-events-none absolute top-0 right-0 text-[10px] text-muted-foreground tabular-nums">
					{hzText(CENTRES[hot])} · {dbText(equalizer.gains[hot])}
				</span>
			{/if}

			{#if detailed}
				{#each CENTRES as hz, band (hz)}
					{@const gain = equalizer.gains[band]}
					<div
						role="slider"
						tabindex="0"
						class="band"
						style:left="{(band / CENTRES.length) * 100}%"
						style:--dot-y="{y(gain)}px"
						data-dragging={dragging?.band === band}
						aria-label="{hzText(hz)} band"
						aria-valuemin={-MAX_GAIN_DB}
						aria-valuemax={MAX_GAIN_DB}
						aria-valuenow={gain}
						aria-valuetext="{hzText(hz)}, {dbText(gain)}"
						aria-orientation="vertical"
						onkeydown={(event) => bandKey(event, band)}
						onpointerdown={(event) => bandDown(event, band)}
						onpointermove={bandMove}
						onpointerup={bandUp}
						onpointercancel={bandUp}
						onpointerenter={() => (hot = band)}
						onpointerleave={() => {
							if (dragging?.band !== band) hot = null;
						}}
						onfocus={() => (hot = band)}
						onblur={() => (hot = null)}
						ondblclick={() => equalizer.setBand(band, 0)}
					>
						<span class="dot" aria-hidden="true"></span>
					</div>
				{/each}
			{/if}
		</div>
		{#if detailed}
			<div class="mt-1 flex" aria-hidden="true">
				{#each CENTRES as hz (hz)}
					<span class="flex-1 text-center text-[10px] text-muted-foreground/70 tabular-nums">{bandLabel(hz)}</span>
				{/each}
			</div>
		{:else}
			<!-- Off, the sliders recede like the chips, and keep working like them. -->
			<div class="mt-4 flex flex-col gap-3" role="group" aria-label="Bass, voice and treble" style:opacity={on ? 1 : 0.6}>
				{#each SIMPLE_GROUPS as group (group.label)}
					{@render simpleSlider(group)}
				{/each}
			</div>
		{/if}
	</div>

	<div class="actions mt-3 flex flex-wrap items-center gap-x-4">
		{#if naming}
			<input
				bind:this={nameInput}
				bind:value={name}
				class="name h-7 min-w-0 flex-1 rounded-md px-2 text-xs focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
				maxlength={PRESET_NAME_MAX}
				placeholder="Preset name"
				aria-label="Preset name"
				onkeydown={nameKey}
				onblur={() => (naming = false)}
			/>
			<span class="text-[11px] text-muted-foreground">Enter to save · Esc to cancel</span>
		{:else}
			<button
				type="button"
				class="action"
				data-on={equalizer.bypassed}
				aria-pressed={equalizer.bypassed}
				title="Hold to hear without the equalizer"
				disabled={!equalizer.shaping}
				onpointerdown={(event) => {
					if (event.button !== 0) return;
					(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
					hold(true);
				}}
				onpointerup={() => hold(false)}
				onpointercancel={() => hold(false)}
				onlostpointercapture={() => hold(false)}
				onkeydown={(event) => compareKey(event, true)}
				onkeyup={(event) => compareKey(event, false)}
				onblur={() => hold(false)}
			>
				Compare
			</button>
			{#if !equalizer.isFlat}
				<button type="button" class="action" onclick={() => equalizer.reset()}>Reset</button>
			{/if}
			{#if equalizer.activePreset === null}
				<button type="button" class="action" onclick={startNaming}>Save as preset…</button>
			{/if}
		{/if}
	</div>

	{#if equalizer.headroom}
		<p class="mt-2 text-[11px] leading-snug text-muted-foreground">
			Big boosts can distort; the overall level is lowered to make room.
		</p>
	{/if}

	<div class="mt-6 flex items-center justify-between gap-4">
		<span class="text-[13px]">Loudness normalisation</span>
		<SoundSwitch
			checked={equalizer.normalize}
			label="Loudness normalisation"
			onchange={(value) => equalizer.setNormalize(value)}
		/>
	</div>
	<p class="mt-1 text-[11px] leading-snug text-muted-foreground">
		Measures each track and corrects it towards a common loudness.
	</p>
</section>

<!--
  Scoped CSS for the chips, points and lines: the panel's selected pill
  (foreground 10%) without new Tailwind classes, so a long-running dev server
  cannot serve them unstyled.
-->
<style>
	.chip {
		display: inline-flex;
		align-items: center;
		height: 24px;
		border-radius: 9999px;
		font-size: 12px;
		font-weight: 500;
		color: var(--muted-foreground);
		transition:
			background-color 150ms ease,
			color 150ms ease;
	}
	.chip:hover {
		background: color-mix(in oklab, var(--foreground) 6%, transparent);
		color: var(--foreground);
	}
	.chip[data-selected="true"] {
		background: color-mix(in oklab, var(--foreground) 10%, transparent);
		color: var(--foreground);
	}
	.chip-static {
		padding-inline: 10px;
	}
	.chip-main {
		height: 100%;
		padding-inline: 10px;
		border-radius: 9999px;
		cursor: pointer;
	}
	/* A remove × tucks the name's right padding into itself. */
	.chip-main:has(+ .chip-remove) {
		padding-right: 4px;
	}
	.chip-remove {
		display: grid;
		place-items: center;
		width: 18px;
		height: 18px;
		margin-right: 3px;
		border-radius: 9999px;
		color: var(--muted-foreground);
		cursor: pointer;
	}
	.chip-remove:hover {
		color: var(--foreground);
		background: color-mix(in oklab, var(--foreground) 10%, transparent);
	}

	.layer {
		font-size: 11px;
		font-weight: 500;
		color: var(--muted-foreground);
		border-radius: 4px;
		cursor: pointer;
		transition: color 150ms ease;
	}
	.layer:hover,
	.layer[data-on="true"] {
		color: var(--foreground);
	}
	.layer:focus-visible {
		outline: none;
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	.curve {
		overflow: visible;
	}
	/* A fader's slot, +12 to −12 dB at the point's x: faint enough to stay behind the spectrum's caps. */
	.fader {
		position: absolute;
		width: 2px;
		border-radius: 9999px;
		background: color-mix(in oklab, var(--foreground) 9%, transparent);
		transform: translateX(-50%);
		pointer-events: none;
	}

	/* Simple: label, slider, value on one row; fixed side columns so the three tracks line up. */
	.simple-label {
		width: 44px;
		flex-shrink: 0;
	}
	.simple-value {
		width: 44px;
		flex-shrink: 0;
		text-align: right;
	}
	.simple {
		position: relative;
		flex: 1;
		min-width: 0;
		height: 20px;
		cursor: pointer;
		touch-action: none;
		outline: none;
	}
	.simple-track,
	.simple-fill {
		position: absolute;
		top: 50%;
		height: 4px;
		border-radius: 9999px;
		transform: translateY(-50%);
	}
	.simple-track {
		left: 0;
		right: 0;
		background: color-mix(in oklab, var(--foreground) 10%, transparent);
	}
	.simple-fill {
		background: var(--eq-line);
	}
	/* 0 dB, the slider's resting place, marked like the graph's zero line. */
	.simple-zero {
		position: absolute;
		left: 50%;
		top: 50%;
		width: 2px;
		height: 10px;
		border-radius: 9999px;
		background: color-mix(in oklab, var(--foreground) 22%, transparent);
		transform: translate(-50%, -50%);
	}
	.simple-thumb {
		position: absolute;
		left: var(--at);
		top: 50%;
		width: 12px;
		height: 12px;
		border-radius: 9999px;
		background: var(--background);
		border: 1.75px solid var(--eq-line);
		transform: translate(-50%, -50%);
		transition:
			width 120ms ease,
			height 120ms ease;
	}
	.simple:hover .simple-thumb,
	.simple[data-dragging="true"] .simple-thumb {
		width: 14px;
		height: 14px;
		background: var(--eq-line);
	}
	.simple:focus-visible .simple-thumb {
		box-shadow: 0 0 0 2px var(--background), 0 0 0 4px var(--ring);
	}
	.actions {
		min-height: 28px;
		row-gap: 4px;
	}
	.zero {
		stroke: var(--foreground);
		stroke-opacity: 0.14;
		stroke-width: 1;
		stroke-dasharray: 2 3;
	}
	.area {
		fill: var(--eq-line);
		fill-opacity: 0.06;
	}
	.line {
		fill: none;
		stroke: var(--eq-line);
		stroke-width: 1.75;
		stroke-linejoin: round;
	}
	.ghost {
		fill: none;
		stroke: var(--foreground);
		stroke-opacity: 0.45;
		stroke-width: 1.25;
		stroke-dasharray: 3 3;
	}

	/* A whole column per band: drag anywhere in it, the dot follows. */
	.band {
		position: absolute;
		top: 0;
		bottom: 0;
		width: 10%;
		cursor: ns-resize;
		touch-action: none;
		outline: none;
	}
	.dot {
		position: absolute;
		left: 50%;
		top: var(--dot-y);
		width: 10px;
		height: 10px;
		border-radius: 9999px;
		background: var(--background);
		border: 1.75px solid var(--eq-line);
		transform: translate(-50%, -50%);
		transition:
			width 120ms ease,
			height 120ms ease;
	}
	.band:hover .dot,
	.band[data-dragging="true"] .dot {
		width: 12px;
		height: 12px;
		background: var(--eq-line);
	}
	.band:focus-visible .dot {
		box-shadow: 0 0 0 2px var(--background), 0 0 0 4px var(--ring);
	}

	.action {
		font-size: 12px;
		font-weight: 500;
		color: var(--muted-foreground);
		border-radius: 4px;
		cursor: pointer;
		user-select: none;
		touch-action: none;
		transition: color 150ms ease;
	}
	.action:hover,
	.action:focus-visible,
	.action[data-on="true"] {
		color: var(--foreground);
	}
	.action:focus-visible {
		outline: none;
		text-decoration: underline;
		text-underline-offset: 4px;
	}
	.action:disabled {
		opacity: 0.4;
		cursor: default;
	}
	.action:disabled:hover {
		color: var(--muted-foreground);
	}

	.name {
		background: color-mix(in oklab, var(--foreground) 6%, transparent);
	}

	@media (prefers-reduced-motion: reduce) {
		.chip,
		.dot,
		.layer,
		.simple-thumb,
		.action {
			transition: none;
		}
	}
</style>
