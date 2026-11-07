<script lang="ts">
    import type { LucideProps } from "@lucide/svelte";

    /**
     * The Edge layout drawn as a chip icon: the seek along the bar's top
     * edge, play on the left, the cover centred, the controls on the right.
     */
    let { class: className }: LucideProps = $props();
</script>

<svg class={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
    <rect x="1.75" y="5.75" width="20.5" height="12.5" rx="2" />
    <path d="M2.5 5.75h10" stroke-width="2.75" stroke-linecap="butt" />
    <circle cx="5.25" cy="12.5" r="1.4" fill="currentColor" stroke="none" />
    <rect x="10.5" y="10.5" width="3" height="4" rx="0.75" fill="currentColor" stroke="none" />
    <path d="M17.5 12.5h2.25" stroke-width="1.25" />
</svg>
