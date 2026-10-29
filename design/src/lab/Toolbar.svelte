<script lang="ts">
	import FlaskConical from "@lucide/svelte/icons/flask-conical";
	import Maximize from "@lucide/svelte/icons/maximize";
	import Monitor from "@lucide/svelte/icons/monitor";
	import Moon from "@lucide/svelte/icons/moon";
	import Smartphone from "@lucide/svelte/icons/smartphone";
	import Sun from "@lucide/svelte/icons/sun";
	import X from "@lucide/svelte/icons/x";
	import { getLabControls } from "./controls.svelte";
	import { settings } from "./settings.svelte";
	import type { Stage, Theme } from "./types";
	import { Section, Segmented, type Option } from "./ui";

	/*
	 * The lab panel. Lab chrome, not design: fixed colours and type from the
	 * --lab-* palette (app.css), top-right, and it folds into a small handle.
	 * Backtick (the key left of 1, on any layout) toggles it.
	 */

	const controls = getLabControls();

	const stages: Option<Stage>[] = [
		{ value: "desktop", label: "Desktop", icon: Monitor },
		{ value: "phone", label: "Phone", icon: Smartphone },
		{ value: "bare", label: "Bare", icon: Maximize },
	];

	const themes: Option<Theme>[] = [
		{ value: "dark", label: "Dark", icon: Moon },
		{ value: "light", label: "Light", icon: Sun },
	];

	function onkeydown(event: KeyboardEvent) {
		if (event.code !== "Backquote" && event.key !== "`") return;
		if (event.ctrlKey || event.metaKey || event.altKey) return;
		const target = event.target as HTMLElement | null;
		if (target?.closest("input, textarea, select, [contenteditable]")) return;
		event.preventDefault();
		settings.toolbarOpen = !settings.toolbarOpen;
	}
</script>

<svelte:window {onkeydown} />

<div class="lab" data-lab-chrome>
	{#if settings.toolbarOpen}
		<div class="panel" role="region" aria-label="Design lab">
			<header>
				<span class="title"><FlaskConical size={13} /> Design lab</span>
				<button class="icon" type="button" title="Hide (`)" onclick={() => (settings.toolbarOpen = false)}>
					<X size={14} />
				</button>
			</header>

			<Section title="Lab">
				<Segmented label="Stage" options={stages} bind:value={settings.stage} />
				<Segmented label="Theme" options={themes} bind:value={settings.theme} />
			</Section>

			{#each controls.sections as section, i (i)}
				{@render section()}
			{/each}

			<footer><kbd>`</kbd> hides the lab</footer>
		</div>
	{:else}
		<button class="handle" type="button" title="Design lab (`)" onclick={() => (settings.toolbarOpen = true)}>
			<FlaskConical size={14} />
		</button>
	{/if}
</div>

<style>
	.lab {
		position: fixed;
		top: max(10px, env(safe-area-inset-top));
		right: max(10px, env(safe-area-inset-right));
		z-index: 2147483000;
		font-family: var(--lab-font);
		font-size: 12px;
		line-height: 1.35;
		color: var(--lab-fg);
	}

	.panel,
	.handle {
		background: var(--lab-bg);
		border: 1px solid var(--lab-border);
		box-shadow:
			0 12px 32px rgb(0 0 0 / 0.45),
			0 0 0 1px rgb(0 0 0 / 0.4);
		backdrop-filter: blur(12px);
	}

	.panel {
		width: 244px;
		max-height: calc(100dvh - 20px);
		overflow-y: auto;
		border-radius: 10px;
		/* Lab amber stripe: this panel is never part of the design. */
		border-top: 2px solid var(--lab-accent);
	}

	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 8px 8px 8px 12px;
	}

	.title {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		font-weight: 600;
		color: var(--lab-accent);
	}

	button {
		border: 0;
		font: inherit;
		color: inherit;
		cursor: pointer;
	}

	.icon {
		display: inline-flex;
		padding: 3px;
		border-radius: 5px;
		background: transparent;
		color: var(--lab-fg-muted);
	}

	.icon:hover {
		background: var(--lab-well);
		color: var(--lab-fg);
	}

	.handle {
		display: grid;
		place-items: center;
		width: 28px;
		height: 28px;
		border-radius: 8px;
		color: var(--lab-accent);
		opacity: 0.7;
	}

	.handle:hover {
		opacity: 1;
	}

	button:focus-visible {
		outline: 1px solid var(--lab-accent);
		outline-offset: 1px;
	}

	footer {
		padding: 8px 12px;
		border-top: 1px solid var(--lab-border);
		color: var(--lab-fg-muted);
		font-size: 11px;
	}

	kbd {
		padding: 0 4px;
		border-radius: 3px;
		background: var(--lab-well);
		font-family: ui-monospace, monospace;
	}
</style>
