<script lang="ts">
	/*
	 * Phone stage: an Android phone frame (the app's phone target is Android,
	 * Jetpack Compose, edge-to-edge) on a neutral lab backdrop.
	 *
	 * Contract:
	 * - `children` is the phone app (screens/phone/PhoneApp). It fills the
	 *   content container.
	 * - The content container carries `--safe-top`, `--safe-bottom`,
	 *   `--safe-left` and `--safe-right` (px lengths); the screen pads itself
	 *   with them. Edge-to-edge on: the content runs under the system bars and
	 *   the variables are the bars' sizes (in landscape the cutout side goes to
	 *   left). Off: the bars sit outside the content and the variables are 0.
	 *   Bare mode (App.svelte) sets the same variables from
	 *   env(safe-area-inset-*).
	 * - Settings live in the lab panel ("Phone") and in URL params for captures;
	 *   see phone-settings.svelte.ts.
	 */
	import { onMount, type Snippet } from "svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import { settings } from "../../lab/settings.svelte";
	import { Section, Segmented, Select, Slider, Toggle, type Option } from "../../lab/ui";
	import Device from "./Device.svelte";
	import { DEVICE_IDS, DEVICES, geometry, type DeviceId, type NavStyle } from "./devices";
	import { CUSTOM_HEIGHT, CUSTOM_WIDTH, phone, type StatusIcons, type Zoom } from "./phone-settings.svelte";

	let { children }: { children: Snippet } = $props();

	const PAD = 24;
	const GAP = 40;
	const CAPTION = 34;
	const BEZELS = 22;

	// Sizes are in the caption under each phone; the panel's select is narrow.
	const deviceOptions: Option<DeviceId>[] = DEVICE_IDS.map((id) => ({ value: id, label: DEVICES[id].label }));
	const navOptions: Option<NavStyle>[] = [
		{ value: "gesture", label: "Gesture" },
		{ value: "buttons", label: "3-button" },
	];
	const iconOptions: Option<StatusIcons>[] = [
		{ value: "auto", label: "Auto" },
		{ value: "light", label: "Light" },
		{ value: "dark", label: "Dark" },
	];
	const zoomOptions: Option<Zoom>[] = [
		{ value: "fit", label: "Fit" },
		{ value: "100", label: "100%" },
	];

	let stageWidth = $state(0);
	let stageHeight = $state(0);

	function device(id: DeviceId) {
		return id === "custom"
			? { ...DEVICES.custom, width: phone.customWidth, height: phone.customHeight }
			: DEVICES[id];
	}

	const geos = $derived(
		(phone.second ? [phone.device, phone.secondDevice] : [phone.device]).map((id) =>
			geometry(device(id), { landscape: phone.rotate, nav: phone.nav, edgeToEdge: phone.edgeToEdge }),
		),
	);

	// One scale for every device, so two sizes stay comparable. Fit never enlarges.
	const scale = $derived.by(() => {
		if (phone.zoom === "100" || !stageWidth) return 1;
		const width = geos.reduce((sum, geo) => sum + geo.width + BEZELS, 0);
		const height = Math.max(...geos.map((geo) => geo.height + BEZELS));
		const across = (stageWidth - PAD * 2 - GAP * (geos.length - 1)) / width;
		const down = (stageHeight - PAD * 2 - CAPTION) / height;
		return Math.max(0.1, Math.min(1, across, down));
	});

	// Dark design: light icons on dark bars. Forcing the icons does not change the bars.
	const dark = $derived(settings.theme === "dark");
	const statusLight = $derived(phone.icons === "auto" ? dark : phone.icons === "light");
	// Opaque bars when not edge-to-edge; enableEdgeToEdge()'s default scrims for three-button navigation.
	const barColor = $derived(dark ? "#000000" : "#f3f3f3");
	const navScrim = $derived(dark ? "rgb(27 27 27 / 0.5)" : "rgb(255 255 255 / 0.9)");

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

{#snippet section()}
	<Section title="Phone">
		<Select label="Device" options={deviceOptions} bind:value={phone.device} />
		{#if phone.device === "custom" || (phone.second && phone.secondDevice === "custom")}
			<Slider label="Custom width" min={CUSTOM_WIDTH.min} max={CUSTOM_WIDTH.max} unit="px" bind:value={phone.customWidth} />
			<Slider label="Custom height" min={CUSTOM_HEIGHT.min} max={CUSTOM_HEIGHT.max} unit="px" bind:value={phone.customHeight} />
		{/if}
		<Toggle label="Rotate (landscape)" bind:checked={phone.rotate} />
		<Toggle label="Edge-to-edge" bind:checked={phone.edgeToEdge} />
		<Segmented label="Navigation" options={navOptions} bind:value={phone.nav} />
		<Segmented label="Status icons" options={iconOptions} bind:value={phone.icons} />
		<Segmented label="Zoom" options={zoomOptions} bind:value={phone.zoom} />
		<Toggle label="Second device" bind:checked={phone.second} />
		{#if phone.second}
			<Select label="Second" options={deviceOptions} bind:value={phone.secondDevice} />
		{/if}
	</Section>
{/snippet}

<div class="stage" bind:clientWidth={stageWidth} bind:clientHeight={stageHeight}>
	<div class="row">
		{#each geos as geo, index (index)}
			<figure>
				<Device
					{geo}
					{scale}
					nav={phone.nav}
					edgeToEdge={phone.edgeToEdge}
					{statusLight}
					navLight={statusLight}
					{barColor}
					{navScrim}
				>
					{@render children()}
				</Device>
				<figcaption>
					<span>{geo.device.label} · {geo.width}×{geo.height} · {Math.round(scale * 100)}%</span>
					<span class="safe">
						--safe t{geo.safe.top} r{geo.safe.right} b{geo.safe.bottom} l{geo.safe.left}
					</span>
				</figcaption>
			</figure>
		{/each}
	</div>
</div>

<style>
	/* Lab backdrop: fixed, the same in both themes, never a token. */
	.stage {
		display: flex;
		height: 100%;
		padding: 24px;
		overflow: auto;
		background: radial-gradient(ellipse at 50% 40%, #26262b 0%, #19191c 70%);
	}

	/* Auto margins centre the row and still let it scroll at 100% zoom. */
	.row {
		display: flex;
		align-items: flex-start;
		gap: 40px;
		margin: auto;
	}

	figure {
		display: flex;
		flex-direction: column;
		align-items: center;
		margin: 0;
	}

	figcaption {
		display: flex;
		flex-direction: column;
		align-items: center;
		height: 34px;
		padding-top: 8px;
		font-family: var(--lab-font);
		font-size: 11px;
		line-height: 1.3;
		color: var(--lab-fg-muted);
		white-space: nowrap;
	}

	.safe {
		font-family: ui-monospace, "Cascadia Mono", Consolas, monospace;
		font-size: 10px;
		opacity: 0.8;
	}
</style>
