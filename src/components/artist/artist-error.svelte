<script lang="ts">
    /**
     * A section that could not be loaded, and Retry: in its own place, the
     * rest of the page still standing.
     */
    interface Props {
        title: string;
        message: string;
        onretry: () => void;
    }

    let { title, message, onretry }: Props = $props();
</script>

<div class="flex flex-col items-start gap-1 px-3 py-6" role="alert">
    <p class="text-sm font-medium">{title}</p>
    <p class="text-muted-foreground text-[13px]">{message}</p>
    <button type="button" class="page-button retry mt-2" onclick={onretry}>Retry</button>
</div>

<style>
    .retry:focus-visible {
        outline: none;
        box-shadow: 0 0 0 2px var(--ring);
    }
</style>
