<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import {
        sidebar,
        type PlaylistOrder,
        type PlaylistShow,
        type SidebarDirection,
        type SidebarMode,
    } from "$lib/sidebar.svelte";
    import PanelLeftIcon from "@lucide/svelte/icons/panel-left";
    import PanelLeftDashedIcon from "@lucide/svelte/icons/panel-left-dashed";
    import EyeOffIcon from "@lucide/svelte/icons/eye-off";
    import { playlistStore } from "$lib/playlists.svelte";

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

    /** With nothing pinned the list shows all, so Pinned waits for a pin. */
    const hasPins = $derived(playlistStore.playlists.some((playlist) => playlist.pinned));
    const show = $derived(sidebar.effectiveShow(hasPins));

    /** The same choices as the menu under the sidebar's playlists heading. */
    const SHOWS = $derived<
        { id: PlaylistShow; label: string; description: string; disabled?: boolean; reason?: string }[]
    >([
        {
            id: "pinned",
            label: "Pinned",
            description: "Only the playlists you pinned.",
            disabled: !hasPins,
            reason: "Pin a playlist first",
        },
        { id: "all", label: "All playlists", description: "Every playlist, the pinned ones first." },
    ]);

    /** Pin order keeps its place, disabled while every playlist shows. */
    const ORDERS = $derived<
        { id: PlaylistOrder; label: string; description: string; disabled?: boolean; reason?: string }[]
    >([
        {
            id: "pins",
            label: "Pin order",
            description: "In the order you pinned them.",
            disabled: show === "all",
            reason: "Only while showing pinned playlists",
        },
        { id: "recent", label: "Recently played", description: "The playlist you played last comes first." },
        { id: "plays", label: "Most played", description: "The playlist you play most comes first." },
        { id: "name", label: "Name", description: "A to Z." },
        { id: "created", label: "Date created", description: "The newest playlist comes first." },
    ]);

    /** Top's rail (Sidebar icons → Top, in Icons only). */
    const RAIL_SHOWS: { id: PlaylistShow; label: string; description: string }[] = [
        { id: "pinned", label: "Pinned", description: "Only the playlists you pinned, in pin order." },
        {
            id: "all",
            label: "All playlists",
            description: "The pinned ones first, then every other playlist.",
        },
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
    label="Show playlists"
    hint="in the expanded sidebar"
    choices={SHOWS}
    value={show}
    onchoose={(id) => sidebar.setPlaylistShow(id)}
/>

<SettingsChoice
    label="Sort playlists"
    hint="in the expanded sidebar"
    choices={ORDERS}
    value={sidebar.effectiveOrder(hasPins)}
    onchoose={(id) => sidebar.setPlaylistOrder(id)}
/>

<SettingsChoice
    label="Group playlists"
    hint="when showing all playlists"
    choices={GROUPS}
    value={sidebar.grouped ? "type" : "off"}
    onchoose={(id) => sidebar.setGrouped(id === "type")}
/>

<SettingsChoice
    label="Rail playlists"
    hint="in Icons only, with Top icons"
    choices={RAIL_SHOWS}
    value={sidebar.railShow}
    onchoose={(id) => sidebar.setRailShow(id)}
/>
