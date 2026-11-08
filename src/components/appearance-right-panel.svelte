<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { rightPanel, type LyricsBackdrop, type TabsPlace } from "$lib/right-panel.svelte";

    /**
     * Settings → Appearance → Right panel.
     *
     * Tabs (refresh S41d) and Lyrics background (refresh S11, S17). Sound is
     * always its own tab, so it has no row here (port L18).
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

    /** The lyrics are one of the places colour means something; Cover is the only coloured choice. */
    const BACKDROPS: { id: LyricsBackdrop; label: string; description: string }[] = [
        {
            id: "spotlight",
            label: "Spotlight",
            description: "A soft light follows the line being sung.",
        },
        {
            id: "mono",
            label: "Mono",
            description: "The cover, blurred and in greys, behind the words.",
        },
        {
            id: "cover",
            label: "Cover",
            description: "The cover, blurred, in its own colours behind the words.",
        },
        {
            id: "plain",
            label: "Plain",
            description: "Nothing behind the words.",
        },
    ];
</script>

<SettingsChoice
    label="Right panel tabs"
    hint="Ctrl+Q opens the queue, Ctrl+L the lyrics"
    choices={PLACES}
    value={rightPanel.tabsPlace}
    onchoose={(id) => rightPanel.setTabsPlace(id)}
/>

<SettingsChoice
    label="Lyrics background"
    choices={BACKDROPS}
    value={rightPanel.lyricsBackdrop}
    onchoose={(id) => rightPanel.setLyricsBackdrop(id)}
/>
