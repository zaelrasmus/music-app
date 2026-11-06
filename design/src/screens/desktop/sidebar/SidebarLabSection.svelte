<script lang="ts">
	import PanelLeft from "@lucide/svelte/icons/panel-left";
	import PanelLeftDashed from "@lucide/svelte/icons/panel-left-dashed";
	import PanelLeftOpen from "@lucide/svelte/icons/panel-left-open";
	import { onMount } from "svelte";
	import { useLabControls } from "../../../lab/controls.svelte";
	import { Section, Segmented, Slider, Toggle, type Option } from "../../../lab/ui";
	import LabButton from "../../../stages/desktop/LabButton.svelte";
	import { playlists } from "../../../data/playlists";
	import {
		CACHE_LIMIT_GB,
		MAX_DURATION,
		MIN_DURATION,
		sidebar,
		type CacheShow,
		type FlyoutTrigger,
		type RowSpectrum,
		type SettingsPlace,
		type SidebarControl,
		type SidebarDirection,
		type SidebarMode,
	} from "./sidebar.svelte";

	/*
	 * The lab panel's "Sidebar" section: the design direction, the mode, the
	 * control model, and the transition length, so the two directions can be
	 * felt at different speeds; how many playlists are pinned and how the
	 * rail's Playlists icon opens its flyout; when the playing source's row
	 * shows its spectrum; where Settings sits, when the cache meter shows (and
	 * a fake cache usage to see it), and whether the nav keeps Recently
	 * played (S39). Direction is also the app's
	 * Settings → Appearance → "Sidebar icons" (A = Top, B = Centered). Renders
	 * nothing in the window itself.
	 */

	const directions: Option<SidebarDirection>[] = [
		{ value: "continuity", label: "A Top" },
		{ value: "calm", label: "B Centered" },
	];

	const modes: Option<SidebarMode>[] = [
		{ value: "expanded", label: "Expanded", icon: PanelLeftOpen },
		{ value: "icons", label: "Icons", icon: PanelLeftDashed },
		{ value: "hidden", label: "Hidden", icon: PanelLeft },
	];

	const controlModels: Option<SidebarControl>[] = [
		{ value: "cycle", label: "Cycle" },
		{ value: "split", label: "Split" },
	];

	const flyoutTriggers: Option<FlyoutTrigger>[] = [
		{ value: "hover", label: "Hover" },
		{ value: "click", label: "Click" },
	];

	const spectrums: Option<RowSpectrum>[] = [
		{ value: "hover", label: "On hover" },
		{ value: "always", label: "Always" },
	];

	/** S39a: the foot (default) or the nav item it was. */
	const settingsPlaces: Option<SettingsPlace>[] = [
		{ value: "foot", label: "Foot" },
		{ value: "list", label: "List" },
	];

	/** S39b: only when nearly full (default), or the meter as it was. */
	const cacheShows: Option<CacheShow>[] = [
		{ value: "near", label: "Near full" },
		{ value: "always", label: "Always" },
	];

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Sidebar">
		<Segmented label="Direction" options={directions} bind:value={() => sidebar.direction, (v) => (sidebar.direction = v)} />
		<Segmented label="Mode" options={modes} bind:value={() => sidebar.mode, (v) => (sidebar.mode = v)} />
		<Segmented label="Control model" options={controlModels} bind:value={() => sidebar.control, (v) => (sidebar.control = v)} />
		<Slider
			label="Pinned playlists"
			min={0}
			max={playlists.length}
			bind:value={() => sidebar.pinCount, (v) => (sidebar.pinCount = v)}
		/>
		<Segmented
			label="Flyout opens on"
			options={flyoutTriggers}
			bind:value={() => sidebar.flyoutOpensOn, (v) => (sidebar.flyoutOpensOn = v)}
		/>
		<Segmented label="Spectrum" options={spectrums} bind:value={() => sidebar.rowSpectrum, (v) => (sidebar.rowSpectrum = v)} />
		<p class="hint">On the playing source's row; strength follows Player bar → Rhythm.</p>
		<Segmented
			label="Settings"
			options={settingsPlaces}
			bind:value={() => sidebar.settingsPlace, (v) => (sidebar.settingsPlace = v)}
		/>
		<Segmented label="Cache" options={cacheShows} bind:value={() => sidebar.cacheShow, (v) => (sidebar.cacheShow = v)} />
		<Slider
			label="Cache used"
			min={0}
			max={CACHE_LIMIT_GB}
			step={0.1}
			format={(v) => `${v} of ${CACHE_LIMIT_GB} GB`}
			bind:value={() => sidebar.cacheUsed, (v) => (sidebar.cacheUsed = v)}
		/>
		<p class="hint">Near full shows the meter from 9 GB. Ctrl+, opens Settings.</p>
		<Toggle label="History in sidebar" bind:checked={() => sidebar.history, (v) => (sidebar.history = v)} />
		<Slider
			label="Transition"
			min={MIN_DURATION}
			max={MAX_DURATION}
			step={10}
			unit="ms"
			bind:value={() => sidebar.duration, (v) => (sidebar.duration = v)}
		/>
		<p class="hint">
			Ctrl+B: {sidebar.control === "cycle" ? "expanded → icons → hidden" : "show / hide (collapse inside the sidebar)"}
		</p>
		<div class="row">
			<LabButton onclick={() => sidebar.reset()} title="Width 236px, expanded">Reset width</LabButton>
		</div>
	</Section>
{/snippet}

<style>
	.hint {
		margin: 0;
		color: var(--lab-fg-muted);
	}

	.row {
		display: flex;
		gap: 6px;
	}
</style>
