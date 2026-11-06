<script lang="ts">
	/*
	 * The fake desktop (T2): a wallpaper, the main app window, extra floating
	 * windows and a look-only taskbar or dock. Looks matter; behaviour is
	 * approximate (S2, S5).
	 *
	 * Contract:
	 * - `children` is the main app window's content (screens/desktop/DesktopApp).
	 *   It fills the window's content area.
	 * - `extras` are further windows (mini player, pop-ups), each drawn as its
	 *   own floating window of `width` x `height` content pixels titled `title`.
	 * - Title bar: Windows- or macOS-style title bars are drawn by the stage
	 *   ABOVE the content. In the "custom" style the stage overlays only the
	 *   window controls on top of the content and sets
	 *   `--lab-titlebar-height` on the content element (36px, or 48px with the
	 *   "Tall" size), so the screen can reserve that space; in every other style it sets
	 *   `--lab-titlebar-height: 0px`. Extra windows always get 0px (in the
	 *   custom style their close and pin controls overlay the content on hover).
	 * - Material: the stage sets `--window-surface` on the content element:
	 *   `var(--background)` for an opaque window, `transparent` for Mica and
	 *   Acrylic. Screens paint their root with
	 *   `background: var(--window-surface, var(--background))` so the material
	 *   shows through. The title bar uses the same material.
	 * - The stage contributes the "Desktop" toolbar section with
	 *   `useLabControls()` (lab/controls.svelte.ts) built from lab/ui primitives.
	 *
	 * Settings persist in localStorage (`design-lab:desktop`,
	 * `design-lab:desktop-windows`), the picked wallpaper image in IndexedDB.
	 * URL params override them for one visit (see desktop-settings.svelte.ts
	 * and windows.svelte.ts).
	 */
	import { onMount, untrack, type Snippet } from "svelte";
	import { useLabControls } from "../../lab/controls.svelte";
	import { settings } from "../../lab/settings.svelte";
	import type { ExtraWindow } from "../../lab/types";
	import { Section, Segmented, Select, Slider, Toggle, type Option } from "../../lab/ui";
	import { DOCK_HEIGHT, EXTRA_TITLEBAR_HEIGHT, MAIN_MIN_SIZE, SIZE_PRESETS, TASKBAR_HEIGHT } from "./chrome";
	import {
		BLUR_RANGE,
		desktop,
		TINT_RANGE,
		type Material,
		type TitlebarSize,
		type TitlebarStyle,
		type WallpaperId,
	} from "./desktop-settings.svelte";
	import Dock from "./Dock.svelte";
	import LabButton from "./LabButton.svelte";
	import Taskbar from "./Taskbar.svelte";
	import { wallpaperImage } from "./wallpaper-image.svelte";
	import { WALLPAPERS, wallpaperCss } from "./wallpapers";
	import Window from "./Window.svelte";
	import { clamp, windows, type Rect } from "./windows.svelte";

	let { children, extras = [] }: { children: Snippet; extras?: ExtraWindow[] } = $props();

	const prefs = desktop.prefs;

	let viewportWidth = $state(innerWidth);
	let viewportHeight = $state(innerHeight);

	const theme = $derived(desktop.theme ?? settings.theme);
	const dock = $derived(prefs.titlebar === "macos");
	const workInset = $derived(prefs.taskbar ? (dock ? DOCK_HEIGHT : TASKBAR_HEIGHT) : 0);
	const work = $derived({ w: viewportWidth, h: Math.max(200, viewportHeight - workInset) });

	const wallpaperId = $derived<WallpaperId>(
		prefs.wallpaper === "image" && !wallpaperImage.url ? "bloom-dark" : prefs.wallpaper,
	);
	const wallpaper = $derived(wallpaperCss(wallpaperId, wallpaperImage.url));
	const tuning = $derived(prefs.material === "opaque" ? { tint: 100, blur: 0 } : prefs.tuning[prefs.material]);

	// First visit (or ?size=): centre the main window in the measured work area.
	untrack(() => {
		if (!windows.placed) windows.place(work);
	});

	/** Keep a window reachable: its top strip stays on the desktop. */
	function fit(rect: Rect): Rect {
		const w = Math.min(rect.w, work.w);
		const h = Math.min(rect.h, work.h);
		return { w, h, x: clamp(rect.x, 96 - w, work.w - 96), y: clamp(rect.y, 0, work.h - 32) };
	}

	const mainRect = $derived(windows.maximized ? { x: 0, y: 0, ...work } : fit(windows.main));

	const openExtras = $derived(prefs.extras ? extras.filter((extra) => !prefs.closed.includes(extra.id)) : []);

	function extraRect(extra: ExtraWindow, index: number): Rect {
		const w = extra.width;
		const h = extra.height + EXTRA_TITLEBAR_HEIGHT[prefs.titlebar];
		const saved = windows.extras[extra.id];
		const x = saved?.x ?? work.w - w - 24 - index * 28;
		const y = saved?.y ?? work.h - h - 24 - index * 28;
		return fit({ x, y, w, h });
	}

	const visible = $derived([...(windows.minimized ? [] : ["main"]), ...openExtras.map((extra) => extra.id)]);
	const activeId = $derived(windows.order.filter((id) => visible.includes(id)).at(-1));

	/** Back-to-front order; pinned extras stay above everything else. */
	function zIndex(id: string): number {
		const index = Math.max(0, windows.order.indexOf(id));
		return (prefs.pinned.includes(id) ? 2000 : 10) + index;
	}

	function toggleMaximize() {
		windows.maximized = !windows.maximized;
		windows.minimized = false;
		windows.save();
	}

	function minimize() {
		windows.minimized = true;
	}

	function restoreMain() {
		windows.minimized = false;
		windows.front("main");
	}

	function onTaskbarApp() {
		if (windows.minimized) restoreMain();
		else if (activeId === "main") minimize();
		else windows.front("main");
	}

	function centerMain(size?: { w: number; h: number }) {
		windows.center(work, size);
		windows.minimized = false;
		windows.save();
	}

	// ?theme= forces the lab theme on <html> while this stage is shown, without
	// saving it. Re-asserted after the lab's own effect writes data-theme.
	$effect(() => {
		const forced = desktop.theme;
		if (!forced) return;
		void settings.theme;
		const html = document.documentElement;
		queueMicrotask(() => (html.dataset.theme = forced));
		return () => {
			html.dataset.theme = settings.theme;
		};
	});

	onMount(() => {
		void wallpaperImage.load();
	});

	// Toolbar section.

	const wallpaperOptions = $derived<Option<WallpaperId>[]>([
		...WALLPAPERS.map(({ id, label }) => ({ value: id, label })),
		...(wallpaperImage.url ? [{ value: "image" as const, label: "My image" }] : []),
	]);

	const titlebarOptions: Option<TitlebarStyle>[] = [
		{ value: "windows", label: "Windows" },
		{ value: "macos", label: "macOS" },
		{ value: "custom", label: "Custom" },
		{ value: "none", label: "None" },
	];

	const titlebarSizeOptions: Option<TitlebarSize>[] = [
		{ value: "standard", label: "Standard" },
		{ value: "tall", label: "Tall" },
	];

	const materialOptions: Option<Material>[] = [
		{ value: "opaque", label: "Opaque" },
		{ value: "mica", label: "Mica" },
		{ value: "acrylic", label: "Acrylic" },
	];

	const sizeOptions: Option<string>[] = SIZE_PRESETS.map(({ w, h }) => ({ value: `${w}x${h}`, label: `${w}×${h}` }));
	const sizeValue = $derived(windows.maximized ? "" : `${windows.main.w}x${windows.main.h}`);

	function pickSize(value: string) {
		const preset = SIZE_PRESETS.find(({ w, h }) => `${w}x${h}` === value);
		if (preset) centerMain(preset);
	}

	async function onPickImage(event: Event & { currentTarget: HTMLInputElement }) {
		const input = event.currentTarget;
		const file = input.files?.[0];
		input.value = "";
		if (!file) return;
		await wallpaperImage.pick(file);
		desktop.set("wallpaper", "image");
	}

	async function removeImage() {
		await wallpaperImage.remove();
		if (prefs.wallpaper === "image") desktop.set("wallpaper", theme === "light" ? "bloom-light" : "bloom-dark");
	}

	const controls = useLabControls();
	onMount(() => controls.set(section));
</script>

<svelte:window bind:innerWidth={viewportWidth} bind:innerHeight={viewportHeight} />

{#snippet section()}
	<Section title="Desktop">
		<Select label="Wallpaper" options={wallpaperOptions} bind:value={() => wallpaperId, (v) => desktop.set("wallpaper", v)} />
		<div class="row">
			<label class="file">
				<input type="file" accept="image/*" onchange={onPickImage} />
				Pick image…
			</label>
			{#if wallpaperImage.url}
				<LabButton onclick={removeImage} title="Forget the picked image">Remove image</LabButton>
			{/if}
		</div>
		{#if wallpaperImage.error}<p class="note">{wallpaperImage.error}</p>{/if}
		<Toggle label={dock ? "Dock" : "Taskbar"} bind:checked={() => prefs.taskbar, (v) => desktop.set("taskbar", v)} />
	</Section>

	<Section title="Window">
		<Segmented
			label="Title bar"
			options={titlebarOptions}
			bind:value={() => prefs.titlebar, (v) => desktop.set("titlebar", v)}
		/>
		{#if prefs.titlebar === "custom"}
			<Segmented
				label="Title bar size"
				options={titlebarSizeOptions}
				bind:value={() => prefs.titlebarSize, (v) => desktop.set("titlebarSize", v)}
			/>
		{/if}
		<Segmented
			label="Material"
			options={materialOptions}
			bind:value={() => prefs.material, (v) => desktop.set("material", v)}
		/>
		{#if prefs.material !== "opaque"}
			{@const material = prefs.material}
			<Slider
				label="Tint"
				unit="%"
				{...TINT_RANGE}
				bind:value={() => prefs.tuning[material].tint, (v) => desktop.setTuning(material, { tint: v })}
			/>
			<Slider
				label="Blur"
				unit="px"
				{...BLUR_RANGE}
				bind:value={() => prefs.tuning[material].blur, (v) => desktop.setTuning(material, { blur: v })}
			/>
		{/if}
		<Segmented label="Size" options={sizeOptions} bind:value={() => sizeValue, pickSize} />
		<div class="row">
			<LabButton onclick={() => centerMain()}>Center</LabButton>
			<LabButton onclick={toggleMaximize}>{windows.maximized ? "Restore" : "Maximize"}</LabButton>
			{#if windows.minimized}
				<LabButton onclick={restoreMain}>Show</LabButton>
			{/if}
		</div>
	</Section>

	{#if extras.length}
		<Section title="Extra windows">
			<Toggle label="Show extra windows" bind:checked={() => prefs.extras, (v) => desktop.set("extras", v)} />
			{#if prefs.extras}
				{#each extras as extra (extra.id)}
					<Toggle
						label={extra.title}
						bind:checked={() => !prefs.closed.includes(extra.id), (v) => desktop.toggleId("closed", extra.id, !v)}
					/>
					<Toggle
						label="{extra.title}: on top"
						bind:checked={() => prefs.pinned.includes(extra.id), (v) => desktop.toggleId("pinned", extra.id, v)}
					/>
				{/each}
			{/if}
			<div class="row">
				<LabButton onclick={() => windows.reset(work)} title="Centre the main window and move extra windows back">
					Reset positions
				</LabButton>
			</div>
		</Section>
	{/if}
{/snippet}

<div class="desktop" style:background={wallpaper}>
	{#if !windows.minimized}
		<Window
			kind="main"
			title="Music"
			style={prefs.titlebar}
			titlebarSize={prefs.titlebarSize}
			material={prefs.material}
			{tuning}
			{theme}
			rect={mainRect}
			z={zIndex("main")}
			active={activeId === "main"}
			maximized={windows.maximized}
			minSize={MAIN_MIN_SIZE}
			{wallpaper}
			desktop={{ w: viewportWidth, h: viewportHeight }}
			onfocus={() => windows.front("main")}
			onrect={(rect) => (windows.main = rect)}
			ondone={() => windows.save()}
			onunmaximize={(ratio, clientX) => {
				windows.maximized = false;
				windows.main = { ...windows.main, x: Math.round(clientX - ratio * windows.main.w), y: 0 };
			}}
			onmaximize={toggleMaximize}
			onminimize={minimize}
			onclose={minimize}
		>
			{@render children()}
		</Window>
	{/if}

	{#each openExtras as extra, index (extra.id)}
		<Window
			kind="extra"
			title={extra.title}
			style={prefs.titlebar}
			material={prefs.material}
			{tuning}
			{theme}
			rect={extraRect(extra, index)}
			z={zIndex(extra.id)}
			active={activeId === extra.id}
			pinned={prefs.pinned.includes(extra.id)}
			{wallpaper}
			desktop={{ w: viewportWidth, h: viewportHeight }}
			onfocus={() => windows.front(extra.id)}
			onrect={(rect) => (windows.extras[extra.id] = { x: rect.x, y: rect.y })}
			ondone={() => windows.save()}
			onclose={() => desktop.toggleId("closed", extra.id, true)}
			onpin={() => desktop.toggleId("pinned", extra.id, !prefs.pinned.includes(extra.id))}
		>
			{@render extra.content()}
		</Window>
	{/each}

	{#if prefs.taskbar}
		{#if dock}
			<Dock {theme} onapp={restoreMain} />
		{:else}
			<Taskbar
				{theme}
				app={windows.minimized ? "minimized" : activeId === "main" ? "active" : "open"}
				onapp={onTaskbarApp}
			/>
		{/if}
	{/if}
</div>

<style>
	.desktop {
		position: fixed;
		inset: 0;
		overflow: hidden;
	}

	.row {
		display: flex;
		gap: 6px;
	}

	.file {
		flex: 1 1 0;
		min-width: 0;
		padding: 4px 8px;
		border: 1px solid var(--lab-border);
		border-radius: 6px;
		background: var(--lab-well);
		color: var(--lab-fg);
		text-align: center;
		white-space: nowrap;
		cursor: pointer;
	}

	.file:hover {
		background: var(--lab-raised);
	}

	.file:focus-within {
		outline: 1px solid var(--lab-accent);
		outline-offset: 1px;
	}

	.file input {
		position: absolute;
		width: 1px;
		height: 1px;
		opacity: 0;
		pointer-events: none;
	}

	.note {
		margin: 0;
		font-size: 11px;
		color: var(--lab-accent);
	}
</style>
