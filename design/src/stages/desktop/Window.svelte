<script lang="ts">
	import type { Snippet } from "svelte";
	import type { Theme } from "../../lab/types";
	import CaptionButtons from "./CaptionButtons.svelte";
	import { EXTRA_CONTROLS_HEIGHT, INTERACTIVE, WINDOW_RADIUS } from "./chrome";
	import type { Material, Tuning } from "./desktop-settings.svelte";
	import type { Rect } from "./windows.svelte";

	/*
	 * One window on the fake desktop: OS-like frame, material, drag and (main
	 * window) resize. The app draws its own title bar (S41e): the window only
	 * overlays the caption buttons on the content. Looks matter; behaviour is
	 * approximate. The window owns no geometry: it reports gestures through
	 * `onrect` and the stage stores them.
	 *
	 * Content container contract (both window kinds):
	 * - `--lab-titlebar-height`: the main window's bar height (`titlebarHeight`,
	 *   36-72px), the space the screen reserves for the caption buttons and its
	 *   own title bar row. Extra windows get 0px; their close/pin controls
	 *   overlay the content on hover.
	 * - `--window-surface`: `var(--background)` when opaque, `transparent` for
	 *   Mica and Acrylic so the material shows through the screen's root.
	 */

	type Edge = "n" | "s" | "e" | "w" | "ne" | "nw" | "se" | "sw";
	const EDGES: readonly Edge[] = ["n", "s", "e", "w", "ne", "nw", "se", "sw"];

	let {
		kind,
		title,
		titlebarHeight = 0,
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
		/** Names the window for assistive tech; the app draws its own title. */
		title: string;
		/** Main window: height of the title bar strip the caption buttons sit in, px. */
		titlebarHeight?: number;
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
	const reserve = $derived(isMain ? titlebarHeight : 0);
	// Windows 11 squares the corners of a maximized window.
	const radius = $derived(maximized ? 0 : WINDOW_RADIUS);
	const tuned = $derived(material !== "opaque");
	const controls = $derived(isMain ? "full" : "close");

	let frame: HTMLDivElement;

	/**
	 * Where a drag may start: a top strip as tall as the title bar or, for
	 * extras, any empty spot. Never on an `INTERACTIVE` element, so a toolbar
	 * docked in the strip (S32) keeps its controls clickable and its gaps
	 * draggable.
	 */
	function inDragRegion(event: MouseEvent): boolean {
		const target = event.target as Element | null;
		if (!target || target.closest(INTERACTIVE)) return false;
		if (target.closest("[data-drag-region]")) return true;
		if (!isMain) return true;
		return event.clientY - frame.getBoundingClientRect().top < titlebarHeight;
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
	class="window {theme}"
	aria-label={title}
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

		<div
			class="content"
			style:--lab-titlebar-height="{reserve}px"
			style:--window-surface={tuned ? "transparent" : "var(--background)"}
		>
			{@render children()}
		</div>

		<div class="overlay" class:hover-only={!isMain}>
			<CaptionButtons
				height={isMain ? titlebarHeight : EXTRA_CONTROLS_HEIGHT}
				{controls}
				{maximized}
				{pinned}
				{onminimize}
				{onmaximize}
				{onclose}
				{onpin}
			/>
		</div>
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

	.window.active {
		box-shadow: var(--win-shadow);
	}

	.window.maximized {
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

	.window.maximized .frame::after {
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

	.content {
		position: absolute;
		top: 0;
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
