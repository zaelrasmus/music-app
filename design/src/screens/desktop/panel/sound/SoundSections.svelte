<script lang="ts">
	import { reducedMotion } from "../../../fullscreen/shared/motion.svelte";
	import { rightPanel } from "../right-panel.svelte";
	import { soundAdaptive, soundCover } from "./sound.svelte";
	import SoundEqualizer from "./SoundEqualizer.svelte";
	import SoundLevels from "./SoundLevels.svelte";
	import SoundMeters from "./SoundMeters.svelte";
	import SoundScope from "./SoundScope.svelte";
	import SoundTempo from "./SoundTempo.svelte";

	/**
	 * The Sound stack (Equalizer, Tempo, Scope, Meters), shared by its two
	 * hosts: the Sound tab and Details' collapsible Sound section (S24c). One
	 * component so the two places never drift apart. The host owns the
	 * scrolling and the "Nothing playing." case; this owns the order, the
	 * headings, the gaps and the colour variables the pieces read.
	 *
	 * Order (S28c): the equalizer first, the one part you come here to
	 * change (the player bar's EQ button lands on it at the top); its graph
	 * is also the stack's only spectrum, the curve drawn over the live bars it
	 * bends, so a separate Spectrum section would only repeat it. Then Tempo
	 * (the part that makes you feel the beat), the scope (the signal in time),
	 * and the meters last, a short strip that closes the stack like a meter
	 * bridge. No rack frames, grids or scales; space alone separates the parts
	 * (cards and lines were rejected elsewhere, L9-L11).
	 *
	 * The Meters section takes the lab's "Meters" choice (S24d): Studio's LED
	 * ladders (`SoundMeters`, default) or the two thin lines (`SoundLevels`).
	 * Never both: they show the same data. Both take no props, so the switch
	 * is a swap in place.
	 *
	 * Reduced motion leaves the scope out, and the equalizer's spectrum (the
	 * equalizer draws that itself), not frozen: a still spectrum or trace
	 * says nothing about the music, and a phosphor trace is all motion. The
	 * lights and meters stay, without decay or with heavier smoothing, and the
	 * equalizer stays (a control, not a picture), without its spectrum.
	 *
	 * The equalizer draws its own heading, since it carries the On/Off switch.
	 *
	 * With adaptive colour on Sound (S45b) the lit colour is `--adaptive`, so
	 * the EQ curve and the tempo lights crossfade with the player bar on a
	 * song change; the canvases (meters, scope) take the palette.
	 */

	const cover = $derived(soundCover());
	const adaptiveInk = $derived(soundAdaptive());
</script>

{#snippet heading(title: string)}
	<h3 class="mb-3 text-[10px] font-semibold tracking-[0.08em] text-muted-foreground uppercase">{title}</h3>
{/snippet}

<div
	class="flex flex-col gap-10"
	style:--sound-on={adaptiveInk ? "var(--adaptive)" : cover ? cover.vivid : "var(--foreground)"}
	style:--sound-on2={cover ? cover.vivid2 : "var(--foreground)"}
	style:--sound-glow={cover ? 16 : 0}
	style:--sound-fill={cover
		? `linear-gradient(90deg, ${cover.mid}, ${cover.vivid} 60%, ${cover.vivid2})`
		: "var(--muted-foreground)"}
>
	<SoundEqualizer />
	<section aria-label="Tempo">
		{@render heading("Tempo")}
		<SoundTempo />
	</section>
	{#if !reducedMotion.current}
		<section aria-label="Scope">
			{@render heading("Scope")}
			<SoundScope />
		</section>
	{/if}
	<section aria-label="Meters">
		{@render heading("Meters")}
		{#if rightPanel.meters === "lines"}
			<SoundLevels />
		{:else}
			<SoundMeters />
		{/if}
	</section>
</div>
