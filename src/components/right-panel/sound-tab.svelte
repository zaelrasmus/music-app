<script lang="ts">
    import SoundSections from "$components/right-panel/sound/sound-sections.svelte";

    /**
     * The right panel's Sound tab, ported from the lab's `SoundTab` (refresh
     * S23a, S24a, S27): the Sound stack in one column, scrolling when the
     * panel is short. The stack itself is `sound/sound-sections.svelte`.
     *
     * Unlike the lab it draws with nothing playing too: the equalizer left
     * Settings for this tab (port S10), and a curve is shaped before the
     * music as often as during it.
     */
</script>

<div class="h-full overflow-y-auto px-4 pt-4 pb-8">
    <SoundSections />
</div>
