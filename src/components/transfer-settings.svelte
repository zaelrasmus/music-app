<script lang="ts">
    import { Button } from "$components/ui/button";
    import SettingsSection from "$components/settings-section.svelte";
    import { transferStore } from "$lib/transfer.svelte";
    import ArrowLeftRightIcon from "@lucide/svelte/icons/arrow-left-right";
    import FileOutputIcon from "@lucide/svelte/icons/file-output";
    import FileInputIcon from "@lucide/svelte/icons/file-input";
</script>

<SettingsSection
    icon={ArrowLeftRightIcon}
    title="Library transfer"
    description="Move your YouTube and SoundCloud library and playlists to another device. Local files are not included."
>
    <!--
      Importing merges and never deletes: tracks already here are updated,
      and a playlist is only replaced by the same playlist from the other
      device -- one that merely shares its name is left alone.
    -->
    <div class="flex flex-wrap items-center gap-2">
        <Button
            variant="outline"
            size="sm"
            disabled={transferStore.busy}
            onclick={() => transferStore.exportLibrary()}
        >
            <FileOutputIcon data-icon="inline-start" />
            Export library…
        </Button>
        <Button
            variant="outline"
            size="sm"
            disabled={transferStore.busy}
            onclick={() => transferStore.importFile()}
        >
            <FileInputIcon data-icon="inline-start" />
            Import from file…
        </Button>
    </div>
</SettingsSection>
