<script lang="ts">
    /**
     * A section still on its way (the artboard's `.sk`): its shape, in place,
     * so nothing around it moves when it lands. Rows in a song row's
     * anatomy, or cards in a grid's.
     */
    interface Props {
        kind: "rows" | "cards";
        count: number;
        /** 16:9 covers (videos, YouTube uploads). */
        wide?: boolean;
        /** Cards: the grid's columns (`artist-grid` classes), from the caller. */
        class?: string;
    }

    let { kind, count, wide = false, class: className = "" }: Props = $props();
</script>

{#if kind === "rows"}
    <div class="flex flex-col {className}" aria-hidden="true">
        {#each { length: count }, i (i)}
            <div class="flex items-center gap-3 py-3 pr-4 pl-3">
                <span class="sk h-10 {wide ? 'w-[71px]' : 'w-10'}"></span>
                <span class="flex flex-1 flex-col gap-1.5">
                    <span class="sk h-2.5" style:width="{34 + ((i * 13) % 20)}%"></span>
                    <span class="sk h-2 w-[18%]"></span>
                </span>
                <span class="sk h-2.5 w-18"></span>
                <span class="w-30"></span>
            </div>
        {/each}
    </div>
{:else}
    <div class={className} aria-hidden="true">
        {#each { length: count }, i (i)}
            <div class="flex flex-col gap-2 p-2">
                <span class="sk w-full rounded-lg {wide ? 'aspect-video' : 'aspect-square'}"></span>
                <span class="sk h-2.5 w-[70%]"></span>
                <span class="sk h-2 w-[45%]"></span>
            </div>
        {/each}
    </div>
{/if}

<style>
    .sk {
        display: block;
        flex-shrink: 0;
        border-radius: 6px;
        background: color-mix(in oklch, var(--foreground) 8%, transparent);
        animation: pulse 1.4s ease-in-out infinite;
    }

    @keyframes pulse {
        50% {
            opacity: 0.4;
        }
    }

    @media (prefers-reduced-motion: reduce) {
        .sk {
            animation: none;
        }
    }
</style>
