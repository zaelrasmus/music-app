<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import ListMusic from "@lucide/svelte/icons/list-music";
	import MicVocal from "@lucide/svelte/icons/mic-vocal";
	import { onMount } from "svelte";
	import { player } from "../../data/player.svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import { Section, Segmented, Select, Toggle, type Option } from "../../lab/ui";
	import LabButton from "../../stages/desktop/LabButton.svelte";
	import { fullscreen, type FullscreenDirection, type FullscreenMode, type LyricsState } from "./fullscreen.svelte";

	/*
	 * The lab panel's "Fullscreen" section: open it, pick the design direction
	 * and the mode, force a lyrics state, and drive playback for the
	 * visualizers. Renders nothing in the window itself.
	 */

	const directions: Option<FullscreenDirection>[] = [
		{ value: "stage", label: "01 Stage" },
		{ value: "immersive", label: "02 Immersive" },
		{ value: "studio", label: "03 Studio" },
		{ value: "mix", label: "04 Mix" },
	];

	const modes: Option<FullscreenMode>[] = [
		{ value: "lyrics", label: "Lyrics", icon: MicVocal },
		{ value: "queue", label: "Queue", icon: ListMusic },
		{ value: "visualizer", label: "Visual", icon: AudioLines },
	];

	const lyricStates: Option<LyricsState>[] = [
		{ value: "auto", label: "Track's own" },
		{ value: "synced", label: "Synced" },
		{ value: "unsynced", label: "Unsynced" },
		{ value: "instrumental", label: "Instrumental" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Fullscreen">
		<Toggle label="Open" bind:checked={() => fullscreen.open, (v) => (fullscreen.open = v)} />
		<Select label="Direction" options={directions} bind:value={() => fullscreen.direction, (v) => (fullscreen.direction = v)} />
		<Segmented label="Mode" options={modes} bind:value={() => fullscreen.mode, (v) => (fullscreen.mode = v)} />
		<Select label="Lyrics" options={lyricStates} bind:value={fullscreen.lyricsState} />
		<Toggle label="Playing" bind:checked={() => player.playing, (v) => (v ? player.play() : player.pause())} />
		<div class="row">
			<LabButton onclick={() => player.previous()}>Previous</LabButton>
			<LabButton onclick={() => player.next()}>Next track</LabButton>
		</div>
	</Section>
{/snippet}

<style>
	.row {
		display: flex;
		gap: 6px;
	}
</style>
