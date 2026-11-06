<script lang="ts">
	import { player } from "../../../data/player.svelte";
	import SoundSections from "./sound/SoundSections.svelte";

	/**
	 * The panel's Sound tab (S23a, S24a): Studio's Tempo, Spectrum, Scope and
	 * Meters (`fullscreen/studio/`) adapted to a 280-480px column, so the
	 * rhythm can be felt without going fullscreen. One stack, scrolling when
	 * the panel is short. The stack itself is `sound/SoundSections.svelte`,
	 * shared with Details' Sound section (the lab's "Sound: In Details",
	 * S24c), where this tab is hidden.
	 *
	 * The lab's "Sound colour" decides the lit parts: Mono (default) is the
	 * theme's foreground and muted foreground (S2); Cover is Studio's palette
	 * for the playing track. The unlit parts are always monochrome.
	 *
	 * Drawing runs only while this tab shows, the panel is open and the window
	 * is visible (`onSoundFrame`), and everything settles when playback pauses
	 * (the feed's `active`).
	 *
	 * The feed is the lab's fake analyser. The app has no BPM, beat or spectrum
	 * yet: real BPM and beat need onset detection in the core, the spectrum and
	 * levels an FFT / sample tap in the engine (REPLICATION.md, "Data the
	 * Studio header and rack read").
	 */
</script>

<div class="h-full overflow-y-auto px-4 pt-4 pb-8">
	{#if player.track}
		<SoundSections />
	{:else}
		<p class="py-6 text-center text-[13px] text-muted-foreground">Nothing playing.</p>
	{/if}
</div>
