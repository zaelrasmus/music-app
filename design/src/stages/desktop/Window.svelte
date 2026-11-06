<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import Pin from "@lucide/svelte/icons/pin";
	import PinOff from "@lucide/svelte/icons/pin-off";
	import type { Snippet } from "svelte";
	import type { Theme } from "../../lab/types";
	import CaptionButtons from "./CaptionButtons.svelte";
	import { CUSTOM_TITLEBAR_HEIGHT, EXTRA_TITLEBAR_HEIGHT, INTERACTIVE, TITLEBAR_HEIGHT, WINDOW_RADIUS } from "./chrome";
	import type { Material, TitlebarSize, TitlebarStyle, Tuning } from "./desktop-settings.svelte";
	import TrafficLights from "./TrafficLights.svelte";
	import type { Rect } from "./windows.svelte";

	/*
	 * One window on the fake desktop: OS-like frame, title bar in the chosen
	 * style, material, drag and (main window) resize. Looks matter; behaviour
	 * is approximate. The window owns no geometry: it reports gestures through
	 * `onrect` and the stage stores them.
	 *
	 * Content container contract (both window kinds):
	 * - `--lab-titlebar-height`: 36px (standard) or 48px (tall) for the main
	 *   window in the "custom" style (the controls overlay the content), 0px
	 *   otherwise. Extra windows always
	 *   get 0px; in the custom style their close/pin overlay shows on hover.
	 * - `--window-surface`: `var(--background)` when opaque, `transparent` for
	 *   Mica and Acrylic so the material shows through the screen's root.
	 */

	type Edge = "n" | "s" | "e" | "w" | "ne" | "nw" | "se" | "sw";
	const EDGES: readonly Edge[] = ["n", "s", "e", "w", "ne", "nw", "se", "sw"];

	let {
		kind,
		title,
		style,
		titlebarSize = "standard",
		material,
		tuning,
		theme,
		rect,
		z,
		active,
		maximized = false,
		pinned,
		minSize = { w: 200, h: 120 },
		wallpaper,
		desktop,
		children,
		onfocus,
		onrect,
		ondone,
		onunmaximize,
		onmaximize,
		onminimize,
		onclose,
		onpin,
	}: {
		kind: "main" | "extra";
		title: string;
		style: TitlebarStyle;
		/** Custom style only: height of the overlaid title bar strip. */
		titlebarSize?: TitlebarSize;
		material: Material;
		tuning: Tuning;
		theme: Theme;
		/** Outer frame, title bar included, in desktop pixels. */
		rect: Rect;
		z: number;
		active: boolean;
		maximized?: boolean;
		/** Extra windows: shows a pin control when defined. */
		pinned?: boolean;
		minSize?: { w: number; h: number };
		/** The desktop's CSS background, redrawn behind the window for Mica. */
		wallpaper: string;
		desktop: { w: number; h: number };
		children: Snippet;
		onfocus: () => void;
		onrect: (rect: Rect) => void;
		/** A drag or resize ended: time to save. */
		ondone: () => void;
		/** A drag started on a maximized window: restore it under the pointer. */
		onunmaximize?: (ratioX: number, clientX: number) => void;
		onmaximize?: () => void;
		onminimize?: () => void;
		onclose?: () => void;
		onpin?: () => void;
	} = $props();

	const isMain = $derived(kind === "main");
	const barHeight = $derived((isMain ? TITLEBAR_HEIGHT : EXTRA_TITLEBAR_HEIGHT)[style]);
	// The size is the custom style's; the "none" style's drag strip stays standard.
	const customHeight = $derived(CUSTOM_TITLEBAR_HEIGHT[style === "custom" ? titlebarSize : "standard"]);
	const reserve = $derived(isMain && style === "custom" ? customHeight : 0);
	// Windows 11 squares the corners of a maximized window; macOS keeps them.
	const radius = $derived(maximized && style !== "macos" ? 0 : WINDOW_RADIUS[style]);
	const tuned = $derived(material !== "opaque");
	const controls = $derived(isMain ? "full" : "close");

	let frame: HTMLDivElement;

	/**
	 * Where a drag may start: the drawn title bar, else (custom, none) a top
	 * strip as tall as the custom title bar (36px or 48px) or, for extras, any
	 * empty spot. Never on an `INTERACTIVE` element, so a toolbar docked in the
	 * strip (S32) keeps its controls clickable and its gaps draggable.
	 */
	function inDragRegion(event: MouseEvent): boolean {
		const target = event.target as Element | null;
		if (!target || target.closest(INTERACTIVE)) return false;
		if (target.closest("[data-drag-region]")) return true;
		if (style !== "custom" && style !== "none") return false;
		if (!isMain) return true;
		return event.clientY - frame.getBoundingClientRect().top < customHeight;
	}

	/** Pointer gesture helper: `move(dx, dy)` after a 4px threshold, `end()` if it moved. */
	function track(event: PointerEvent, start: () => void, move: (dx: number, dy: number) => void) {
		const x0 = event.clientX;
		const y0 = event.clientY;
		let moving = false;
		const onmove = (e: PointerEvent) => {
			const dx = e.clientX - x0;
			const dy = e.clientY - y0;
			if (!moving) {
				if (Math.hypot(dx, dy) < 4) return;
				moving = true;
				start();
			}
			move(dx, dy);
		};
		const onend = () => {
			window.removeEventListener("pointermove", onmove);
			window.removeEventListener("pointerup", onend);
			window.removeEventListener("pointercancel", onend);
			if (moving) ondone();
		};
		window.addEventListener("pointermove", onmove);
		window.addEventListener("pointerup", onend);
		window.addEventListener("pointercancel", onend);
	}

	function startDrag(event: PointerEvent) {
		if (event.button !== 0 || !inDragRegion(event)) return;
		const x0 = event.clientX;
		let base = rect;
		track(
			event,
			() => {
				if (maximized && onunmaximize) {
					onunmaximize((x0 - rect.x) / rect.w, x0);
					base = rect;
				}
			},
			(dx, dy) => onrect({ ...base, x: base.x + dx, y: base.y + dy }),
		);
	}

	function startResize(event: PointerEvent, edge: Edge) {
		if (event.button !== 0) return;
		event.preventDefault();
		event.stopPropagation();
		const base = rect;
		track(
			event,
			() => {},
			(dx, dy) => {
				let { x, y, w, h } = base;
				if (edge.includes("e")) w = Math.max(minSize.w, base.w + dx);
				if (edge.includes("s")) h = Math.max(minSize.h, base.h + dy);
				if (edge.includes("w")) {
					w = Math.max(minSize.w, base.w - dx);
					x = base.x + base.w - w;
				}
				if (edge.includes("n")) {
					h = Math.max(minSize.h, base.h - dy);
					y = base.y + base.h - h;
				}
				onrect({ x, y, w, h });
			},
		);
	}

	function ondblclick(event: MouseEvent) {
		if (isMain && onmaximize && inDragRegion(event)) onmaximize();
	}
</script>

<div
	class="window {style} {theme}"
	class:active
	class:maximized
	class:main={isMain}
	style:left="{rect.x}px"
	style:top="{rect.y}px"
	style:width="{rect.w}px"
	style:height="{rect.h}px"
	style:z-index={z}
	style:--win-radius="{radius}px"
	onpointerdowncapture={onfocus}
>
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div
		bind:this={frame}
		class="frame {material}"
		style:--win-tint="color-mix(in oklab, var(--background) {tuned ? tuning.tint : 100}%, transparent)"
		style:--win-blur="{tuning.blur}px"
		onpointerdown={startDrag}
		{ondblclick}
	>
		{#if material === "mica"}
			<!-- Mica: the wallpaper only (never other windows), blurred, pinned to the desktop as the window moves. -->
			<div
				class="mica-layer"
				aria-hidden="true"
				style:left="{-rect.x}px"
				style:top="{-rect.y}px"
				style:width="{desktop.w}px"
				style:height="{desktop.h}px"
				style:background={wallpaper}
			></div>
			<div class="tint-layer" aria-hidden="true"></div>
		{/if}

		{#if style === "windows"}
			<header class="bar" data-drag-region style:height="{barHeight}px">
				{#if isMain}
					<span class="app-icon" aria-hidden="true"><AudioLines size={11} strokeWidth={2.4} /></span>
				{/if}
				<span class="title">{title}</span>
				<CaptionButtons
					height={barHeight}
					{controls}
					{maximized}
					{pinned}
					{onminimize}
					{onmaximize}
					{onclose}
					{onpin}
				/>
			</header>
		{:else if style === "macos"}
			<header class="bar" data-drag-region style:height="{barHeight}px">
				<TrafficLights {active} {controls} {onclose} {onminimize} {onmaximize} />
				<span class="title">{title}</span>
				{#if pinned !== undefined}
					<button type="button" class="mac-pin" class:on={pinned} title={pinned ? "Unpin" : "Keep on top"} onclick={onpin}>
						{#if pinned}<PinOff size={12} />{:else}<Pin size={12} />{/if}
					</button>
				{/if}
			</header>
		{/if}

		<div
			class="content"
			style:top="{barHeight}px"
			style:--lab-titlebar-height="{reserve}px"
			style:--window-surface={tuned ? "transparent" : "var(--background)"}
		>
			{@render children()}
		</div>

		{#if style === "custom"}
			<div class="overlay" class:hover-only={!isMain}>
				<CaptionButtons
					height={isMain ? customHeight : 28}
					{controls}
					{maximized}
					{pinned}
					{onminimize}
					{onmaximize}
					{onclose}
					{onpin}
				/>
			</div>
		{/if}
	</div>

	{#if isMain && !maximized}
		{#each EDGES as edge (edge)}
			<div class="grip {edge}" aria-hidden="true" onpointerdown={(event) => startResize(event, edge)}></div>
		{/each}
	{/if}
</div>

<style>
	/*
	 * Chrome colours are fixed per theme (lab chrome imitating the OS); the
	 * window's surfaces use the design's --background / --titlebar tokens.
	 */
	.window {
		--win-glyph: rgb(255 255 255 / 0.95);
		--win-glyph-idle: rgb(255 255 255 / 0.8);
		--win-hover: rgb(255 255 255 / 0.07);
		--win-pressed: rgb(255 255 255 / 0.04);
		--win-border: rgb(255 255 255 / 0.1);
		--win-separator: rgb(0 0 0 / 0.4);
		--win-light-off: rgb(255 255 255 / 0.18);
		--win-shadow: 0 2px 21px rgb(0 0 0 / 0.36), 0 32px 64px rgb(0 0 0 / 0.42);
		--win-shadow-idle: 0 2px 10px rgb(0 0 0 / 0.26), 0 16px 32px rgb(0 0 0 / 0.3);
		--win-font: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;

		position: absolute;
		/* Hairline outside the content; the 1px border is drawn by .frame::after. */
		border-radius: var(--win-radius);
		box-shadow: var(--win-shadow-idle);
		touch-action: none;
	}

	.window.light {
		--win-glyph: rgb(0 0 0 / 0.9);
		--win-glyph-idle: rgb(0 0 0 / 0.75);
		--win-hover: rgb(0 0 0 / 0.05);
		--win-pressed: rgb(0 0 0 / 0.03);
		--win-border: rgb(0 0 0 / 0.14);
		--win-separator: rgb(0 0 0 / 0.1);
		--win-light-off: rgb(0 0 0 / 0.14);
		--win-shadow: 0 2px 21px rgb(0 0 0 / 0.16), 0 32px 64px rgb(0 0 0 / 0.22);
		--win-shadow-idle: 0 2px 10px rgb(0 0 0 / 0.1), 0 16px 32px rgb(0 0 0 / 0.14);
	}

	.window.macos {
		--win-font: -apple-system, "SF Pro Text", "Helvetica Neue", system-ui, sans-serif;
		--win-shadow: 0 0 0 1px rgb(0 0 0 / 0.5), 0 22px 70px 4px rgb(0 0 0 / 0.56);
		--win-shadow-idle: 0 0 0 1px rgb(0 0 0 / 0.4), 0 10px 32px rgb(0 0 0 / 0.36);
	}

	.window.macos.light {
		--win-shadow: 0 0 0 1px rgb(0 0 0 / 0.12), 0 22px 70px 4px rgb(0 0 0 / 0.3);
		--win-shadow-idle: 0 0 0 1px rgb(0 0 0 / 0.08), 0 10px 32px rgb(0 0 0 / 0.18);
	}

	.window.active {
		box-shadow: var(--win-shadow);
	}

	.window.maximized:not(.macos) {
		box-shadow: none;
	}

	.frame {
		position: absolute;
		inset: 0;
		overflow: hidden;
		isolation: isolate;
		border-radius: var(--win-radius);
		background: var(--background);
		font-family: var(--win-font);
	}

	/* 1px border on top of everything, taking no layout space. */
	.frame::after {
		content: "";
		position: absolute;
		inset: 0;
		z-index: 3;
		border: 1px solid var(--win-border);
		border-radius: inherit;
		pointer-events: none;
	}

	.window.maximized:not(.macos) .frame::after {
		border: 0;
	}

	.frame.acrylic {
		background: var(--win-tint);
		backdrop-filter: blur(var(--win-blur)) saturate(1.4);
	}

	.mica-layer {
		position: absolute;
		z-index: -2;
		filter: blur(var(--win-blur)) saturate(1.3);
		pointer-events: none;
	}

	.tint-layer {
		position: absolute;
		inset: 0;
		z-index: -1;
		background: var(--win-tint);
		pointer-events: none;
	}

	.bar {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		z-index: 1;
		display: flex;
		align-items: center;
		color: var(--titlebar-foreground, var(--foreground));
		background: var(--titlebar, var(--background));
		font-size: 12px;
		cursor: default;
	}

	.frame:is(.mica, .acrylic) .bar {
		background: transparent;
	}

	.window:not(.active) .bar .title {
		opacity: 0.55;
	}

	.windows .bar {
		gap: 10px;
		padding-left: 12px;
	}

	.windows .bar .title {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
		color: var(--foreground);
	}

	.windows:not(.main) .bar {
		padding-left: 10px;
	}

	.app-icon {
		display: grid;
		flex: none;
		place-items: center;
		width: 16px;
		height: 16px;
		border-radius: 4px;
		background: linear-gradient(135deg, #7c6cff, #3b82f6);
		color: #fff;
	}

	.macos .bar {
		justify-content: center;
		padding: 0 12px;
		border-bottom: 1px solid var(--win-separator);
	}

	.macos .bar :global(.lights) {
		position: absolute;
		left: 12px;
	}

	.macos .bar .title {
		max-width: calc(100% - 160px);
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
		font-size: 13px;
		font-weight: 600;
		color: var(--foreground);
		opacity: 0.85;
	}

	.mac-pin {
		position: absolute;
		right: 8px;
		display: grid;
		place-items: center;
		width: 20px;
		height: 20px;
		padding: 0;
		border: 0;
		border-radius: 5px;
		background: transparent;
		color: var(--win-glyph-idle);
		cursor: default;
	}

	.mac-pin:hover,
	.mac-pin.on {
		background: var(--win-hover);
		color: var(--win-glyph);
	}

	.content {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		overflow: hidden;
	}

	.overlay {
		position: absolute;
		top: 0;
		right: 0;
		z-index: 2;
	}

	.overlay.hover-only {
		opacity: 0;
		transition: opacity 120ms ease-out;
	}

	.frame:hover .overlay.hover-only,
	.overlay.hover-only:focus-within {
		opacity: 1;
	}

	.grip {
		position: absolute;
		z-index: 4;
	}

	.grip.n,
	.grip.s {
		left: 8px;
		right: 8px;
		height: 8px;
		cursor: ns-resize;
	}

	.grip.e,
	.grip.w {
		top: 8px;
		bottom: 8px;
		width: 8px;
		cursor: ew-resize;
	}

	.grip.n {
		top: -4px;
	}

	.grip.s {
		bottom: -4px;
	}

	.grip.e {
		right: -4px;
	}

	.grip.w {
		left: -4px;
	}

	.grip.ne,
	.grip.nw,
	.grip.se,
	.grip.sw {
		width: 14px;
		height: 14px;
	}

	.grip.ne {
		top: -5px;
		right: -5px;
		cursor: nesw-resize;
	}

	.grip.sw {
		bottom: -5px;
		left: -5px;
		cursor: nesw-resize;
	}

	.grip.nw {
		top: -5px;
		left: -5px;
		cursor: nwse-resize;
	}

	.grip.se {
		bottom: -5px;
		right: -5px;
		cursor: nwse-resize;
	}
</style>
