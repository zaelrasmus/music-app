<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, type Option } from "../../../lab/ui";
	import { playerBar, type PlayerControls, type PlayerLayout, type PlayerRhythm, type PlayerSeekStyle, type PlayerSize } from "./player-bar.svelte";

	/*
	 * The lab panel's "Player bar" section: the bar's layout, its size, how
	 * its controls are drawn, what its seek looks like and the rhythm
	 * backdrops, five separate choices (S18, S19, S21, S22, S25). Rhythm is
	 * listed here because it started on the bar; it now drives the playing
	 * row's and the sidebar's backdrops too. Renders nothing in the window.
	 */

	const layouts: Option<PlayerLayout>[] = [
		{ value: "classic", label: "Classic" },
		{ value: "inline", label: "Inline" },
		{ value: "edge", label: "Edge" },
		{ value: "split", label: "Split" },
	];

	const sizes: Option<PlayerSize>[] = [
		{ value: "compact", label: "Compact" },
		{ value: "default", label: "Default" },
		{ value: "large", label: "Large" },
	];

	const styles: Option<PlayerControls>[] = [
		{ value: "refined", label: "Refined" },
		{ value: "current", label: "Current" },
	];

	const seeks: Option<PlayerSeekStyle>[] = [
		{ value: "line", label: "Line" },
		{ value: "waveform", label: "Waveform" },
	];

	const rhythms: Option<PlayerRhythm>[] = [
		{ value: "off", label: "Off" },
		{ value: "subtle", label: "Subtle" },
		{ value: "strong", label: "Strong" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Player bar">
		<Segmented label="Layout" options={layouts} bind:value={() => playerBar.layout, (v) => (playerBar.layout = v)} />
		<Segmented label="Size" options={sizes} bind:value={() => playerBar.size, (v) => (playerBar.size = v)} />
		<Segmented label="Controls" options={styles} bind:value={() => playerBar.controls, (v) => (playerBar.controls = v)} />
		<Segmented label="Seek" options={seeks} bind:value={() => playerBar.seek, (v) => (playerBar.seek = v)} />
		<p class="hint">Edge keeps its top-edge line with either.</p>
		<Segmented label="Rhythm" options={rhythms} bind:value={() => playerBar.rhythm, (v) => (playerBar.rhythm = v)} />
		<p class="hint">Backdrops behind the player bar, the playing row and the sidebar's foot.</p>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}
</style>
