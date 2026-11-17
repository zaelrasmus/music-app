<script lang="ts">
    import SoundEqualizer from "$components/right-panel/sound/sound-equalizer.svelte";
    import SoundMeters from "$components/right-panel/sound/sound-meters.svelte";
    import SoundScope from "$components/right-panel/sound/sound-scope.svelte";
    import { reducedMotion } from "$lib/fullscreen/motion.svelte";

    /**
     * The Sound stack, ported from the lab's `SoundSections`. The host owns
     * the scrolling; this owns the order, the headings and the gaps.
     *
     * Order (refresh S28c): the equalizer first, the one part you come here
     * to change (its graph is also the stack's only spectrum), then the
     * scope (the signal in time), the meters last, a short strip that closes
     * the stack like a meter bridge. No rack frames, grids or scales; space
     * alone separates the parts (refresh L9-L11).
     *
     * Only what the core's visualizer frame carries (port rule 5): bands
     * (the spectrum), the waveform (the scope) and channel levels (the
     * meters). The lab's Tempo needs BPM and beats, which the frame does not
     * send, so it does not render (BPM deferred, L29).
     *
     * Reduced motion leaves the scope out, not frozen: a still trace says
     * nothing about the music, and a phosphor trace is all motion.
     *
     * The equalizer draws its own heading, since it carries the On/Off switch.
     */
</script>

{#snippet heading(title: string)}
    <h3 class="text-muted-foreground mb-3 text-[10px] font-semibold tracking-[0.08em] uppercase">{title}</h3>
{/snippet}

<div class="flex flex-col gap-10">
    <SoundEqualizer />
    {#if !reducedMotion.current}
        <section aria-label="Scope">
            {@render heading("Scope")}
            <SoundScope />
        </section>
    {/if}
    <section aria-label="Meters">
        {@render heading("Meters")}
        <SoundMeters />
    </section>
</div>
