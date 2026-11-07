<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { rightPanel, type TabsPlace } from "$lib/right-panel.svelte";

    /**
     * Settings → Appearance → Right panel.
     *
     * Tabs only for now (refresh S41d); Lyrics background and Sound arrive
     * with their tabs (port T16, T19).
     */
    const PLACES: { id: TabsPlace; label: string; description: string }[] = [
        {
            id: "bar",
            label: "In the title bar",
            description: "The panel runs up beside the window buttons, its tabs in the title bar's row.",
        },
        {
            id: "below",
            label: "Below it",
            description: "The panel is a card under the title bar, its tabs at its top.",
        },
    ];
</script>

<SettingsChoice
    label="Right panel tabs"
    hint="Ctrl+Q opens the queue"
    choices={PLACES}
    value={rightPanel.tabsPlace}
    onchoose={(id) => rightPanel.setTabsPlace(id)}
/>
