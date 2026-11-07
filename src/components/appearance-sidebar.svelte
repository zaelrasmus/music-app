<script lang="ts">
    import SettingsChoice from "$components/settings-choice.svelte";
    import { sidebar, type SidebarMode } from "$lib/sidebar.svelte";
    import PanelLeftIcon from "@lucide/svelte/icons/panel-left";
    import PanelLeftDashedIcon from "@lucide/svelte/icons/panel-left-dashed";
    import EyeOffIcon from "@lucide/svelte/icons/eye-off";

    /** Settings → Appearance → Sidebar. */
    const MODES: { id: SidebarMode; label: string; icon: typeof PanelLeftIcon }[] = [
        { id: "expanded", label: "Expanded", icon: PanelLeftIcon },
        { id: "icons", label: "Icons only", icon: PanelLeftDashedIcon },
        { id: "hidden", label: "Hidden", icon: EyeOffIcon },
    ];
</script>

<SettingsChoice
    label="Sidebar"
    hint="Ctrl+B cycles it, and the edge drags"
    choices={MODES}
    value={sidebar.mode}
    onchoose={(id) => sidebar.setMode(id)}
/>
