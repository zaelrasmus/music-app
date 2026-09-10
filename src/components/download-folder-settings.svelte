<script lang="ts">
    import { onMount } from "svelte";
    import { Button } from "$components/ui/button";
    import SettingsSection from "$components/settings-section.svelte";
    import { downloadFolder, formatBytes } from "$lib/download-folder.svelte";
    import FolderIcon from "@lucide/svelte/icons/folder-down";
    import AlertIcon from "@lucide/svelte/icons/triangle-alert";

    onMount(() => void downloadFolder.refresh());

    const folder = $derived(downloadFolder.folder);
    const moved = $derived(downloadFolder.lastMove);

    /** Nothing to move when nothing is downloaded. */
    const hasFiles = $derived((folder?.fileCount ?? 0) > 0);
</script>

<SettingsSection
    icon={FolderIcon}
    title="Download folder"
    description="Where tracks you download for offline listening are kept. Pick another drive when this one runs short — anything already downloaded keeps playing from where it is until you move it."
>
    {#snippet actions()}
        <Button
            variant="outline"
            size="sm"
            disabled={downloadFolder.busy}
            onclick={() => downloadFolder.choose()}
        >
            Change…
        </Button>
        {#if folder && !folder.isDefault}
            <Button
                variant="ghost"
                size="sm"
                disabled={downloadFolder.busy}
                onclick={() => downloadFolder.useDefault()}
            >
                Use default
            </Button>
        {/if}
    {/snippet}

    <div class="flex flex-col gap-3">
        {#if folder}
            <p
                class="bg-muted/60 text-muted-foreground truncate rounded-lg px-2.5 py-2 font-mono text-xs"
                title={folder.path}
            >
                {folder.path}
            </p>

            <div class="text-muted-foreground flex flex-wrap items-baseline gap-x-4 gap-y-1 text-xs">
                <span class="tabular-nums">
                    {#if folder.usedBytes === null}
                        <!-- Unknown, not zero: a folder that cannot be read has
                             not been measured, and "0 B" would be a claim. -->
                        Could not read this folder
                    {:else}
                        {formatBytes(folder.usedBytes)} in {folder.fileCount}
                        {folder.fileCount === 1 ? "file" : "files"}
                    {/if}
                </span>
                {#if folder.freeBytes !== null}
                    <span class="tabular-nums" class:text-destructive={downloadFolder.low}>
                        {formatBytes(folder.freeBytes)} free on this drive
                    </span>
                {/if}
                {#if folder.isDefault}
                    <span>Default location</span>
                {/if}
            </div>

            {#if downloadFolder.low}
                <!-- The reason this setting exists, said before the download
                     that would fail rather than after it. -->
                <p
                    class="text-muted-foreground border-destructive/40 flex items-start gap-2 rounded-lg border px-2.5 py-2 text-xs"
                >
                    <AlertIcon class="text-destructive mt-px size-3.5 shrink-0" />
                    <span>
                        This drive is nearly full. Downloads will start failing — choose a
                        folder on another drive, then move what is already here.
                    </span>
                </p>
            {/if}

            {#if hasFiles}
                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        variant="outline"
                        size="sm"
                        disabled={downloadFolder.busy}
                        onclick={() => downloadFolder.moveExisting()}
                    >
                        {downloadFolder.busy ? "Moving…" : "Move existing downloads here"}
                    </Button>
                    <span class="text-muted-foreground text-xs">
                        Copies each file, then removes the original — nothing is lost if it
                        is interrupted.
                    </span>
                </div>
            {/if}

            {#if moved}
                <div class="text-muted-foreground flex flex-col gap-1 text-xs">
                    <span class="tabular-nums">
                        Moved {moved.moved}
                        {#if moved.skipped > 0}· {moved.skipped} already there{/if}
                        {#if moved.failed > 0}· {moved.failed} failed{/if}
                    </span>
                    <!-- Named, not just counted. A number tells you something
                         went wrong; the names tell you what to go and look at. -->
                    {#each moved.problems as problem (problem)}
                        <span class="text-destructive">{problem}</span>
                    {/each}
                </div>
            {/if}
        {:else}
            <p class="text-muted-foreground text-xs">Reading…</p>
        {/if}
    </div>
</SettingsSection>
