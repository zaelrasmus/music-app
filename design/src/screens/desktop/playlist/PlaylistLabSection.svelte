<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, Slider, type Option } from "../../../lab/ui";
	import { covers, type CoverStyle } from "./covers.svelte";
	import { playlistLook, REACH_MAX, REACH_MIN, type Backdrop, type CoverSize, type Fade } from "./playlist-page.svelte";

	/*
	 * The lab panel's "Playlist page" section (S36, S37): what sits behind
	 * the header (Backdrop), how far it reaches into the list (Fade into
	 * list: the user's reference 2, Spotify, the user's reference 1 and
	 * T39a's whole-list version, every one kept to compare, S37a; Reach into
	 * list for Reference 1), the cover's size, and which covers the lab draws (the
	 * sidebar follows that one too). The page's toolbar and title switches
	 * are the "Library" section's, shared by both pages (`pageLook`), so
	 * they are not repeated here. Renders nothing in the window itself.
	 */

	const backdrops: Option<Backdrop>[] = [
		{ value: "off", label: "Off" },
		{ value: "tint", label: "Tint" },
		{ value: "colour", label: "Colour" },
		{ value: "blur", label: "Blurred cover" },
	];

	const fades: Option<Fade>[] = [
		{ value: "header", label: "Header" },
		{ value: "partway", label: "Partway" },
		{ value: "ref1", label: "Reference 1" },
		{ value: "list", label: "Whole list" },
	];

	const sizes: Option<CoverSize>[] = [
		{ value: "176", label: "176" },
		{ value: "232", label: "232" },
	];

	const styles: Option<CoverStyle>[] = [
		{ value: "artwork", label: "Artwork" },
		{ value: "gradient", label: "Gradient" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Playlist page">
		<Segmented label="Backdrop" options={backdrops} bind:value={() => playlistLook.backdrop, (v) => (playlistLook.backdrop = v)} />
		<p class="hint">
			Tint: a faint wash of the cover's colours behind the header only, whatever the fade (the first version). Colour: the cover's dominant
			colour, darkened to keep white text readable, from the top (Spotify). Blurred cover: the cover itself, heavily blurred, its light evened
			out (your references); the text carries its own soft scrim. Docked, the title bar over the page shows the backdrop through a darker veil.
		</p>
		<Segmented label="Fade into list" options={fades} bind:value={() => playlistLook.fade, (v) => (playlistLook.fade = v)} />
		<p class="hint">
			Header: gone by the toolbar (reference 2). Partway: fades out ~240px into the songs (Spotify). Reference 1: bright behind the header, a
			darker band at the toolbar, back behind the first songs, then gone by Reach into list; it scrolls with the page, so the rest of the list
			is plain. Whole list: stays put behind every song (the previous version).
		</p>
		<Slider
			label="Reach into list"
			min={REACH_MIN}
			max={REACH_MAX}
			step={10}
			unit="px"
			bind:value={() => playlistLook.reach, (v) => (playlistLook.reach = v)}
		/>
		<p class="hint">Reference 1 only: how far below the toolbar it is gone, fading over its last 160px.</p>
		<Segmented label="Cover" options={sizes} bind:value={() => playlistLook.coverSize, (v) => (playlistLook.coverSize = v)} />
		<Segmented label="Covers" options={styles} bind:value={() => covers.style, (v) => (covers.style = v)} />
		<p class="hint">
			Artwork: pictures drawn by code (Sunday morning is the bright one, the contrast test). Gradient: the app's generated covers. The sidebar
			follows. Title and toolbar follow the Library section's switches, the bar and docking the Title bar section's.
		</p>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}
</style>
