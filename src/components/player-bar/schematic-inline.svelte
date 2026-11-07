<script lang="ts">
    import type { LucideProps } from "@lucide/svelte";

    /**
     * The Inline layout drawn as a chip icon: one row of play, the cover, a
     * long seek line, then the controls.
     */
    let { class: className }: LucideProps = $props();
</script>

<svg class={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
    <rect x="1.75" y="5.75" width="20.5" height="12.5" rx="2" />
    <circle cx="5" cy="12" r="1.4" fill="currentColor" stroke="none" />
    <rect x="7.5" y="10" width="3" height="4" rx="0.75" fill="currentColor" stroke="none" />
    <path d="M12.25 12h5" stroke-width="1.25" />
    <path d="M18.75 12h1" stroke-width="1.25" />
</svg>
