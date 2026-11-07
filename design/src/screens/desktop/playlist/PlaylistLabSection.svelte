<script lang="ts">
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, Slider, type Option } from "../../../lab/ui";
	import { covers, type CoverStyle } from "./covers.svelte";
	import {
		GLOW_REACH,
		GLOW_STRENGTH,
		playlistLook,
		REACH_MAX,
		REACH_MIN,
		SPOT_STRENGTH,
		type Backdrop,
		type CoverSize,
		type Fade,
		type GlowSource,
		type GlowSpot,
		type ToolbarBackdrop,
	} from "./playlist-page.svelte";

	/*
	 * The lab panel's "Playlist page" section (S36, S37): what sits behind
	 * the header (Backdrop), what of it the toolbar's band shows once stuck
	 * (Toolbar backdrop, S43b, and Hint's glow, S43c, its source and second spot, S44), how far it reaches into the list (Fade into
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

	const toolbarBackdrops: Option<ToolbarBackdrop>[] = [
		{ value: "neutral", label: "Neutral" },
		{ value: "hint", label: "Hint" },
		{ value: "backdrop", label: "Backdrop" },
	];

	const glowSources: Option<GlowSource>[] = [
		{ value: "cover", label: "Cover" },
		{ value: "name", label: "Name" },
	];

	const glowSpots: Option<GlowSpot>[] = [
		{ value: "off", label: "Off" },
		{ value: "play", label: "Play" },
		{ value: "tools", label: "Tools" },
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
			out (your references); the text carries its own soft scrim.
		</p>
		<Segmented
			label="Toolbar backdrop"
			options={toolbarBackdrops}
			bind:value={() => playlistLook.toolbarBackdrop, (v) => (playlistLook.toolbarBackdrop = v)}
		/>
		<p class="hint">
			What the toolbar shows of the backdrop once it is docked in the bar or pinned under it. Neutral: none, the plain surface (and the Toolbar
			tone under the bar). Hint: the same, with a soft glow of the playlist's colour behind the docked cover, fading in with it (In the bar
			only: under the bar there is no docked cover). Backdrop: the backdrop through a darker veil (the previous version).
		</p>
		<Slider
			label="Glow strength"
			min={GLOW_STRENGTH.min}
			max={GLOW_STRENGTH.max}
			unit="%"
			bind:value={() => playlistLook.glowStrength, (v) => (playlistLook.glowStrength = v)}
		/>
		<Slider
			label="Glow reach"
			min={GLOW_REACH.min}
			max={GLOW_REACH.max}
			step={10}
			unit="px"
			bind:value={() => playlistLook.glowReach, (v) => (playlistLook.glowReach = v)}
		/>
		<p class="hint">Hint only: how much of the colour the glow has at the cover, and how far sideways it fades to nothing.</p>
		<Segmented
			label="Glow source"
			options={glowSources}
			bind:value={() => playlistLook.glowSource, (v) => (playlistLook.glowSource = v)}
		/>
		<p class="hint">
			Cover: the glow centred on the docked cover. Name: spread over the docked cover, title and song count, fading out Glow reach past
			their ends.
		</p>
		<Segmented label="Second spot" options={glowSpots} bind:value={() => playlistLook.glowSpot, (v) => (playlistLook.glowSpot = v)} />
		<Slider
			label="Spot strength"
			min={SPOT_STRENGTH.min}
			max={SPOT_STRENGTH.max}
			unit="%"
			bind:value={() => playlistLook.spotStrength, (v) => (playlistLook.spotStrength = v)}
		/>
		<p class="hint">
			Hint only: a smaller glow (half the reach) behind Play or the right-hand controls, in the cover's second colour when it has one,
			fading in with the main glow.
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
