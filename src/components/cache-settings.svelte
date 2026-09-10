<script lang="ts">
    import { Button } from "$components/ui/button";
    import SettingsSection from "$components/settings-section.svelte";
    import { cacheStore, formatBytes, LIMIT_CHOICES } from "$lib/cache.svelte";
    import { cacheFolder } from "$lib/download-folder.svelte";
    import { onMount } from "svelte";
    import HardDriveIcon from "@lucide/svelte/icons/hard-drive";

    const used = $derived(formatBytes(cacheStore.usedBytes));
    const limit = $derived(formatBytes(cacheStore.limitBytes));

    /** Clamped, because the cache can briefly sit at its cap. */
    const fraction = $derived(
        cacheStore.limitBytes === 0
            ? 0
            : Math.min(cacheStore.usedBytes / cacheStore.limitBytes, 1),
    );

    const tracksCached = $derived(cacheStore.cachedIds.size);

    onMount(() => void cacheFolder.refresh());

    const folder = $derived(cacheFolder.folder);
    const moved = $derived(cacheFolder.lastMove);
</script>

<SettingsSection
    icon={HardDriveIcon}
    title="Streaming cache"
    description="Copies of streamed tracks, kept so replaying and seeking back do not download them again. They survive closing the app and restarting the machine; deleting them is always safe."
>
    {#snippet actions()}
        <Button
            variant="outline"
            size="sm"
            disabled={cacheStore.busy || cacheStore.usedBytes === 0}
            onclick={() => cacheStore.clear()}
        >
            Clear
        </Button>
    {/snippet}

    <div class="flex flex-col gap-3">
        <div class="flex flex-col gap-1.5">
            <div class="bg-muted h-1.5 overflow-hidden rounded-full">
                <div
                    class="bg-primary h-full rounded-full transition-[width] duration-500"
                    style="width: {fraction * 100}%"
                ></div>
            </div>
            <div class="text-muted-foreground flex items-baseline justify-between text-xs">
                <span class="tabular-nums">{used} of {limit}</span>
                {#if tracksCached > 0}
                    <span class="tabular-nums">
                        {tracksCached}
                        {tracksCached === 1 ? "track" : "tracks"} playable offline
                    </span>
                {/if}
            </div>
        </div>

        <div class="flex flex-wrap items-center gap-2">
            <span class="text-muted-foreground text-xs">Limit</span>
            <div class="bg-muted flex items-center gap-0.5 rounded-lg p-0.5">
                {#each LIMIT_CHOICES as choice (choice.bytes)}
                    {@const selected = cacheStore.limitBytes === choice.bytes}
                    <button
                        type="button"
                        class="rounded-md px-2.5 py-1 text-xs font-medium transition-colors
                               {selected
                            ? 'bg-background text-foreground shadow-sm'
                            : 'text-muted-foreground hover:text-foreground'}"
                        aria-pressed={selected}
                        disabled={cacheStore.busy}
                        onclick={() => cacheStore.setLimit(choice.bytes)}
                    >
                        {choice.label}
                    </button>
                {/each}
            </div>
        </div>

        <!--
          Where it lives, in the panel that already answers "how much of my disk
          is this". Its own section would separate two halves of one question.
        -->
        <div class="flex flex-col gap-2 border-t pt-3">
            <div class="flex items-center justify-between gap-3">
                <span class="text-muted-foreground text-xs">Kept in</span>
                <div class="flex shrink-0 items-center gap-1">
                    <Button
                        variant="outline"
                        size="sm"
                        disabled={cacheFolder.busy}
                        onclick={() => cacheFolder.choose()}
                    >
                        {cacheFolder.busy ? "Moving…" : "Change…"}
                    </Button>
                    {#if folder && !folder.isDefault}
                        <Button
                            variant="ghost"
                            size="sm"
                            disabled={cacheFolder.busy}
                            onclick={() => cacheFolder.useDefault()}
                        >
                            Default
                        </Button>
                    {/if}
                </div>
            </div>

            {#if folder}
                <p
                    class="bg-muted/60 text-muted-foreground truncate rounded-lg px-2.5 py-2 font-mono text-xs"
                    title={folder.path}
                >
                    {folder.path}
                </p>
                <div class="text-muted-foreground flex flex-wrap items-baseline gap-x-4 text-xs">
                    {#if folder.freeBytes !== null}
                        <span class="tabular-nums" class:text-destructive={cacheFolder.low}>
                            {formatBytes(folder.freeBytes)} free on this drive
                        </span>
                    {/if}
                    <!-- Said plainly, because it is the one surprising part:
                         changing this moves the files, and it has to. -->
                    <span>Changing this moves what is already cached</span>
                </div>
            {/if}

            {#if moved && (moved.moved > 0 || moved.dropped > 0)}
                <p class="text-muted-foreground text-xs tabular-nums">
                    Moved {moved.moved}
                    {#if moved.dropped > 0}
                        · {moved.dropped} could not be moved and will download again
                    {/if}
                </p>
            {/if}
        </div>

        <label
            class="hover:bg-accent/50 flex cursor-pointer items-start gap-2.5 rounded-lg p-2 transition-colors"
        >
            <input
                type="checkbox"
                class="accent-primary mt-0.5 size-3.5"
                checked={cacheStore.keepAbandoned}
                onchange={(e) => cacheStore.setKeepAbandoned(e.currentTarget.checked)}
            />
            <span class="flex flex-col gap-0.5 text-[13px]">
                <span>Keep songs you leave part-way through</span>
                <span class="text-muted-foreground text-xs">
                    Uses extra data — the rest of the track is fetched in the
                    background. Songs you play to the end are kept either way,
                    at no cost.
                </span>
            </span>
        </label>
    </div>
</SettingsSection>
