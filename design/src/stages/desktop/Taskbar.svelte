<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import BatteryFull from "@lucide/svelte/icons/battery-full";
	import ChevronUp from "@lucide/svelte/icons/chevron-up";
	import Search from "@lucide/svelte/icons/search";
	import Volume2 from "@lucide/svelte/icons/volume-2";
	import Wifi from "@lucide/svelte/icons/wifi";
	import type { Theme } from "../../lab/types";
	import { TASKBAR_HEIGHT } from "./chrome";

	/*
	 * Windows 11 taskbar, looks only (lab chrome, fixed colours). The app's
	 * button restores, raises or minimizes the main window like the real one.
	 */

	let {
		theme,
		app,
		onapp,
	}: {
		theme: Theme;
		/** The main window: front-most, open behind others, or minimized. */
		app: "active" | "open" | "minimized";
		onapp: () => void;
	} = $props();

	let now = $state(new Date());
	$effect(() => {
		const timer = setInterval(() => (now = new Date()), 15_000);
		return () => clearInterval(timer);
	});

	const time = $derived(now.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" }));
	const date = $derived(now.toLocaleDateString([], { day: "numeric", month: "numeric", year: "numeric" }));
</script>

<div class="taskbar {theme}" style:height="{TASKBAR_HEIGHT}px">
	<div class="apps">
		<span class="tile" title="Start">
			<svg viewBox="0 0 24 24" class="start" aria-hidden="true">
				<rect x="2" y="2" width="9.5" height="9.5" rx="1" />
				<rect x="12.5" y="2" width="9.5" height="9.5" rx="1" />
				<rect x="2" y="12.5" width="9.5" height="9.5" rx="1" />
				<rect x="12.5" y="12.5" width="9.5" height="9.5" rx="1" />
			</svg>
		</span>
		<span class="tile" title="Search"><Search size={20} strokeWidth={1.75} /></span>
		<span class="tile" title="File Explorer">
			<svg viewBox="0 0 24 24" aria-hidden="true">
				<path d="M2 6.5A1.5 1.5 0 0 1 3.5 5h5l2 2h10A1.5 1.5 0 0 1 22 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 18.5z" fill="#f2b937" />
				<path d="M2 9h20v9.5a1.5 1.5 0 0 1-1.5 1.5h-17A1.5 1.5 0 0 1 2 18.5z" fill="#ffd45c" />
			</svg>
		</span>
		<span class="tile" title="Browser">
			<svg viewBox="0 0 24 24" aria-hidden="true">
				<circle cx="12" cy="12" r="10" fill="url(#edge-grad)" />
				<defs>
					<linearGradient id="edge-grad" x1="0" y1="0" x2="1" y2="1">
						<stop offset="0" stop-color="#36c6a8" />
						<stop offset="1" stop-color="#1268d6" />
					</linearGradient>
				</defs>
				<path d="M7 13.5c0-3 2.4-5 5.4-5 2.6 0 4.6 1.6 4.6 3.6 0 1.4-1 2.3-2.4 2.3H10" stroke="#fff" stroke-width="1.6" fill="none" stroke-linecap="round" />
			</svg>
		</span>
		<button type="button" class="tile app {app}" title="Music" onclick={onapp}>
			<span class="app-icon"><AudioLines size={14} strokeWidth={2.4} /></span>
			<span class="indicator"></span>
		</button>
	</div>

	<div class="tray">
		<ChevronUp size={14} />
		<span class="icons"><Wifi size={15} /><Volume2 size={15} /><BatteryFull size={15} /></span>
		<span class="clock"><span>{time}</span><span>{date}</span></span>
	</div>
</div>

<style>
	.taskbar {
		--tb-bg: rgb(28 28 28 / 0.86);
		--tb-border: rgb(255 255 255 / 0.08);
		--tb-fg: rgb(255 255 255 / 0.92);
		--tb-hover: rgb(255 255 255 / 0.06);
		--tb-accent: #60cdff;
		--tb-idle: rgb(255 255 255 / 0.5);

		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		z-index: 1500;
		display: flex;
		align-items: center;
		justify-content: center;
		border-top: 1px solid var(--tb-border);
		background: var(--tb-bg);
		backdrop-filter: blur(40px) saturate(1.6);
		color: var(--tb-fg);
		font: 12px "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
	}

	.taskbar.light {
		--tb-bg: rgb(238 238 238 / 0.86);
		--tb-border: rgb(0 0 0 / 0.08);
		--tb-fg: rgb(0 0 0 / 0.88);
		--tb-hover: rgb(255 255 255 / 0.7);
		--tb-accent: #005fb8;
		--tb-idle: rgb(0 0 0 / 0.42);
	}

	.apps {
		display: flex;
		gap: 4px;
	}

	.tile {
		position: relative;
		display: grid;
		place-items: center;
		width: 40px;
		height: 40px;
		padding: 0;
		border: 0;
		border-radius: 4px;
		background: transparent;
		color: inherit;
		cursor: default;
	}

	.tile:hover {
		background: var(--tb-hover);
	}

	.tile svg {
		width: 24px;
		height: 24px;
	}

	.start rect {
		fill: #3b9cf0;
	}

	.app.active,
	.app.open {
		background: var(--tb-hover);
	}

	.app-icon {
		display: grid;
		place-items: center;
		width: 24px;
		height: 24px;
		border-radius: 6px;
		background: linear-gradient(135deg, #7c6cff, #3b82f6);
		color: #fff;
	}

	.indicator {
		position: absolute;
		bottom: 2px;
		left: 50%;
		width: 6px;
		height: 3px;
		border-radius: 2px;
		background: var(--tb-idle);
		transform: translateX(-50%);
		transition: width 160ms ease-out;
	}

	.app.active .indicator {
		width: 16px;
		background: var(--tb-accent);
	}

	.tray {
		position: absolute;
		right: 12px;
		display: flex;
		align-items: center;
		gap: 12px;
	}

	.icons {
		display: flex;
		gap: 6px;
	}

	.clock {
		display: flex;
		flex-direction: column;
		align-items: flex-end;
		line-height: 1.3;
	}
</style>
