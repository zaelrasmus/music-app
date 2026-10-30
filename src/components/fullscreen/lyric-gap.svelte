<script lang="ts">
    /**
     * An instrumental gap in synced lyrics: three dots. Active, they breathe
     * and fill one after another with the gap's progress (`--fs-line-p`, set
     * per frame on the lyrics scroller); otherwise they rest small and dim.
     */
    let { active, still }: { active: boolean; still: boolean } = $props();
</script>

<span class="flex h-[0.9em] items-center gap-[0.32em]" aria-hidden="true" data-active={active} data-still={still}>
    {#each [0, 1, 2] as k (k)}
        <span class="dot" style:--k={k}>
            <span class="fill"></span>
        </span>
    {/each}
</span>

<style>
    .dot {
        position: relative;
        display: block;
        width: 0.34em;
        height: 0.34em;
        border-radius: 9999px;
        overflow: hidden;
        background: color-mix(in oklab, var(--foreground) 22%, transparent);
        transform: scale(0.7);
        transition: transform var(--fs-slow) var(--fs-ease);
    }

    .fill {
        position: absolute;
        inset: 0;
        border-radius: inherit;
        background: var(--foreground);
        opacity: 0;
    }

    [data-active="true"] .dot {
        transform: scale(1);
    }

    /* Dot k fills over the k-th third of the gap. */
    [data-active="true"] .fill {
        opacity: clamp(0, calc(var(--fs-line-p, 0) * 3 - var(--k)), 1);
    }

    [data-active="true"][data-still="false"] .dot {
        animation: breathe 2.4s var(--fs-ease) infinite;
        animation-delay: calc(var(--k) * 0.28s);
    }

    @keyframes breathe {
        0%,
        100% {
            transform: scale(0.88);
        }
        50% {
            transform: scale(1.12);
        }
    }
</style>
