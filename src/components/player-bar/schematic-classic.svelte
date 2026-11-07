<script lang="ts">
    import type { LucideProps } from "@lucide/svelte";

    /**
     * The Classic layout drawn as a chip icon: the cover on the left, play
     * over the seek line in the middle, the controls on the right.
     */
    let { class: className }: LucideProps = $props();
</script>

<svg class={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true">
    <rect x="1.75" y="5.75" width="20.5" height="12.5" rx="2" />
    <rect x="4" y="9.5" width="3.5" height="5" rx="0.75" fill="currentColor" stroke="none" />
    <circle cx="12" cy="10" r="1.4" fill="currentColor" stroke="none" />
    <path d="M9 14.5h6" stroke-width="1.25" />
    <path d="M18 12h1.75" stroke-width="1.25" />
</svg>
