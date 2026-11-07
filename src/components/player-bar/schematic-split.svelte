<script lang="ts">
    import type { LucideProps } from "@lucide/svelte";

    /**
     * The Split layout drawn as a chip icon: the cover in a column on the
     * left, play and the seek line as one centred cluster, the controls on
     * the right.
     */
    let { class: className }: LucideProps = $props();
</script>

<svg class={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
    <rect x="1.75" y="5.75" width="20.5" height="12.5" rx="2" />
    <rect x="4" y="10" width="3" height="4" rx="0.75" fill="currentColor" stroke="none" />
    <circle cx="10" cy="12" r="1.4" fill="currentColor" stroke="none" />
    <path d="M12.5 12h3.5" stroke-width="1.25" />
    <path d="M18.25 12h1.5" stroke-width="1.25" />
</svg>
