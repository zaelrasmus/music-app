<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import {
        sidebar,
        type PlaylistOrder,
        type SidebarDirection,
        type SidebarMode,
    } from "$lib/sidebar.svelte";
    import PanelLeftIcon from "@lucide/svelte/icons/panel-left";
    import PanelLeftDashedIcon from "@lucide/svelte/icons/panel-left-dashed";
    import EyeOffIcon from "@lucide/svelte/icons/eye-off";

    /** Settings → Appearance → Sidebar. */
    const MODES: { id: SidebarMode; label: string; icon: typeof PanelLeftIcon }[] = [
        { id: "expanded", label: "Expanded", icon: PanelLeftIcon },
        { id: "icons", label: "Icons only", icon: PanelLeftDashedIcon },
        { id: "hidden", label: "Hidden", icon: EyeOffIcon },
    ];

    const DIRECTIONS: { id: SidebarDirection; label: string; description: string }[] = [
        {
            id: "continuity",
            label: "Top",
            description: "The icons stay at the top, with your playlists as covers below them.",
        },
        {
            id: "calm",
            label: "Centered",
            description: "The icons alone, centred on the edge of the window.",
        },
    ];

    /** The same orders as the menu under the sidebar's Playlists heading. */
    const ORDERS: { id: PlaylistOrder; label: string; description: string }[] = [
        { id: "recent", label: "Recently played", description: "The playlist you played last comes first." },
        { id: "plays", label: "Most played", description: "The playlist you play most comes first." },
        { id: "name", label: "Name", description: "A to Z." },
        { id: "created", label: "Date created", description: "The newest playlist comes first." },
    ];

    const GROUPS: { id: "off" | "type"; label: string; description: string }[] = [
        { id: "off", label: "Off", description: "One list." },
        {
            id: "type",
            label: "By type",
            description: "Made by you, Imported and Automatic, each under its own heading.",
        },
    ];
</script>

<SettingsChoice
    label="Sidebar"
    hint="Ctrl+B cycles it, and the edge drags"
    choices={MODES}
    value={sidebar.mode}
    onchoose={(id) => sidebar.setMode(id)}
/>

<SettingsChoice
    label="Sidebar icons"
    choices={DIRECTIONS}
    value={sidebar.direction}
    onchoose={(id) => sidebar.setDirection(id)}
/>

<SettingsChoice
    label="Sort playlists"
    hint="in the expanded sidebar"
    choices={ORDERS}
    value={sidebar.playlistOrder}
    onchoose={(id) => sidebar.setPlaylistOrder(id)}
/>

<SettingsChoice
    label="Group playlists"
    hint="in the expanded sidebar"
    choices={GROUPS}
    value={sidebar.grouped ? "type" : "off"}
    onchoose={(id) => sidebar.setGrouped(id === "type")}
/>
