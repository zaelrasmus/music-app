<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import { Section, Segmented, Slider, Toggle, type Option } from "../../lab/ui";
	import { adaptive, ACCENT_PLACES, AMBIENT_PLACES, FADE, INTENSITY, type AdaptiveLevel, type AdaptivePlace } from "./adaptive.svelte";

	/*
	 * The lab panel's "Adaptive colour" section (S45): the app-level choice
	 * (Level and Intensity) and the lab's own (the crossfade time and one
	 * toggle per place). Renders nothing in the window.
	 *
	 * URL parameters, one visit, not saved: `?adaptive=off|accents|ambient`,
	 * `&adaptiveIntensity=0..100`, `&adaptiveFade=0..1500` (ms),
	 * `&adaptiveSeek=0|1`, `&adaptiveVolume`, `&adaptivePlayingBars`,
	 * `&adaptiveLyrics`, `&adaptiveSound`, `&adaptiveBarWash`,
	 * `&adaptivePanelTint`, `&adaptiveGrey=1` (every cover counts as grey;
	 * see `adaptive.svelte.ts`).
	 */

	const levels: Option<AdaptiveLevel>[] = [
		{ value: "off", label: "Off" },
		{ value: "accents", label: "Accents" },
		{ value: "ambient", label: "Ambient" },
	];

	const LABELS: Record<AdaptivePlace, string> = {
		seek: "Seek bar",
		volume: "Volume",
		playingBars: "Playing bars",
		lyrics: "Lyrics spotlight",
		sound: "Sound tab",
		barWash: "Player bar wash",
		panelTint: "Panel tint",
	};

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet toggle(place: AdaptivePlace)}
	<Toggle label={LABELS[place]} bind:checked={() => adaptive.enabled(place), (v) => adaptive.setEnabled(place, v)} />
{/snippet}

{#snippet section()}
	<Section title="Adaptive colour">
		<Segmented label="Level" options={levels} bind:value={() => adaptive.level, (v) => (adaptive.level = v)} />
		<p class="hint">
			The playing song's cover colour on playback places. Accents: the controls that show playback. Ambient: also a faint wash behind
			the player bar and over the right panel. Text, focus, toggles, Play and the window stay black and white.
		</p>
		<Slider
			label="Intensity"
			min={INTENSITY.min}
			max={INTENSITY.max}
			unit="%"
			bind:value={() => adaptive.intensity, (v) => (adaptive.intensity = v)}
		/>
		<Slider
			label="Transition"
			min={FADE.min}
			max={FADE.max}
			step={50}
			unit=" ms"
			bind:value={() => adaptive.fade, (v) => (adaptive.fade = v)}
		/>
		<p class="hint">Intensity: 0 is white, 100 the cover's colour (the washes scale with it). Transition: the crossfade on a song change.</p>
		<p class="group">Accents</p>
		{#each ACCENT_PLACES as place (place)}
			{@render toggle(place)}
		{/each}
		<p class="hint">
			Seek: the played part (line, Edge line, waveform). Playing bars: the current row's mark and the rhythm bars on it and in the sidebar.
			Lyrics: the Spotlight backdrop's light. Sound: EQ curve, tempo lights, meters and scope, above the Sound colour switch.
		</p>
		<p class="group">Ambient</p>
		{#each AMBIENT_PLACES as place (place)}
			{@render toggle(place)}
		{/each}
		<p class="hint">Ambient level only. A grey cover gives no colour: everything stays white.</p>
		<Toggle label="Grey cover (test)" bind:checked={() => adaptive.greyCovers, (v) => (adaptive.greyCovers = v)} />
		<p class="hint">The lab's covers are all colourful; this treats every cover as grey to check that rule. Not saved.</p>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}

	.group {
		margin: 4px 0 0;
		color: var(--lab-fg);
	}
</style>
