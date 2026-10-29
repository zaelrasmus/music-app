<script lang="ts">
	import AudioLines from "@lucide/svelte/icons/audio-lines";
	import Compass from "@lucide/svelte/icons/compass";
	import Folder from "@lucide/svelte/icons/folder";
	import Mail from "@lucide/svelte/icons/mail";
	import Settings from "@lucide/svelte/icons/settings";
	import Terminal from "@lucide/svelte/icons/terminal";
	import type { Theme } from "../../lab/types";

	/*
	 * macOS dock, looks only (lab chrome, fixed colours). Generated icon tiles;
	 * the app's tile restores and raises the main window.
	 */

	let { theme, onapp }: { theme: Theme; onapp: () => void } = $props();
</script>

<div class="dock {theme}">
	<span class="icon finder" title="Finder"><span class="face"></span></span>
	<span class="icon safari" title="Safari"><Compass size={30} strokeWidth={1.5} /></span>
	<span class="icon mail" title="Mail"><Mail size={26} strokeWidth={1.75} /></span>
	<button type="button" class="icon app" title="Music" onclick={onapp}>
		<AudioLines size={26} strokeWidth={2.2} />
		<span class="dot"></span>
	</button>
	<span class="icon terminal" title="Terminal"><Terminal size={24} strokeWidth={2} /></span>
	<span class="icon settings" title="System Settings"><Settings size={28} strokeWidth={1.5} /></span>
	<span class="divider"></span>
	<span class="icon folder" title="Downloads"><Folder size={26} strokeWidth={1.75} /></span>
</div>

<style>
	.dock {
		--dock-bg: rgb(48 48 52 / 0.42);
		--dock-border: rgb(255 255 255 / 0.18);
		--dock-dot: rgb(255 255 255 / 0.75);

		position: absolute;
		bottom: 6px;
		left: 50%;
		z-index: 1500;
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 6px;
		border: 1px solid var(--dock-border);
		border-radius: 18px;
		background: var(--dock-bg);
		backdrop-filter: blur(30px) saturate(1.8);
		box-shadow: 0 8px 30px rgb(0 0 0 / 0.25);
		transform: translateX(-50%);
	}

	.dock.light {
		--dock-bg: rgb(255 255 255 / 0.38);
		--dock-border: rgb(255 255 255 / 0.5);
		--dock-dot: rgb(0 0 0 / 0.6);
	}

	.icon {
		position: relative;
		display: grid;
		place-items: center;
		width: 48px;
		height: 48px;
		padding: 0;
		border: 0;
		border-radius: 11px;
		color: #fff;
		box-shadow: inset 0 0 0 0.5px rgb(0 0 0 / 0.2), 0 1px 2px rgb(0 0 0 / 0.2);
		cursor: default;
	}

	.finder {
		overflow: hidden;
		background: linear-gradient(90deg, #1e8bf4 50%, #dff1ff 50%);
	}

	.finder .face {
		width: 22px;
		height: 14px;
		border: 2px solid #12355c;
		border-top: 0;
		border-radius: 0 0 12px 12px;
		margin-top: 8px;
	}

	.safari {
		background: radial-gradient(circle, #ffffff 0 55%, #d9e7f7);
		color: #1a7cf0;
	}

	.mail {
		background: linear-gradient(#5ab7ff, #1478f0);
	}

	.app {
		background: linear-gradient(135deg, #7c6cff, #3b82f6);
	}

	.terminal {
		background: linear-gradient(#3a3a3c, #1c1c1e);
		color: #d1d1d6;
	}

	.settings {
		background: linear-gradient(#a8a8ad, #6e6e73);
	}

	.folder {
		background: linear-gradient(#7cc4ff, #3a95f0);
	}

	.dot {
		position: absolute;
		bottom: -5px;
		width: 4px;
		height: 4px;
		border-radius: 50%;
		background: var(--dock-dot);
	}

	.divider {
		align-self: stretch;
		width: 1px;
		margin: 4px 2px;
		background: var(--dock-border);
	}
</style>
