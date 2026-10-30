<script lang="ts">
	import { onMount, tick } from "svelte";
	import { cubicIn, cubicOut } from "svelte/easing";
	import { player } from "../../data/player.svelte";
	import { fullscreen, MODES } from "./fullscreen.svelte";
	import ImmersiveFullscreen from "./immersive/ImmersiveFullscreen.svelte";
	import MixFullscreen from "./mix/MixFullscreen.svelte";
	import { Idle, reducedMotion } from "./shared/motion.svelte";
	import StageFullscreen from "./stage/StageFullscreen.svelte";
	import StudioFullscreen from "./studio/StudioFullscreen.svelte";

	/*
	 * The fullscreen player's shell, shared by every direction. It covers the
	 * whole app window (rail, view and player bar) and keeps the window's own
	 * controls usable: the stage overlays them in the top-right
	 * `--lab-titlebar-height` strip, and directions keep that corner clear.
	 *
	 * The shell owns what must behave the same whatever the look:
	 * - Enter and leave: F toggles from anywhere in the window, Esc leaves.
	 * - Modes: 1 / 2 / 3, or L / Q / V; Tab order stays inside the player.
	 * - Playback: Space plays or pauses, Left / Right seek 5 s (Shift: 15 s),
	 *   Up / Down change the volume, M mutes, N / P next and previous.
	 * - Idle: after 2.6 s without input the pointer hides and `idle` turns true;
	 *   each direction decides what else fades.
	 * Directions get `idle` and read `fullscreen` and `player` directly.
	 */

	const idle = new Idle();
	let root = $state<HTMLElement | null>(null);
	/** Focus goes back here on leave (the button or key that opened it). */
	let opener: HTMLElement | null = null;

	onMount(() => {
		if (fullscreen.autoplay) player.play();
	});

	$effect(() => {
		if (!fullscreen.open) {
			idle.stop();
			return;
		}
		opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		idle.poke();
		tick().then(() => root?.focus({ preventScroll: true }));
		return () => {
			opener?.focus({ preventScroll: true });
			opener = null;
		};
	});

	function ignored(event: KeyboardEvent): boolean {
		if (event.ctrlKey || event.metaKey || event.altKey) return true;
		const target = event.target as HTMLElement | null;
		return Boolean(target?.closest("input, textarea, select, [contenteditable], [data-lab-chrome]"));
	}

	function onkeydown(event: KeyboardEvent) {
		if (ignored(event)) return;
		const key = event.key.toLowerCase();

		if (!fullscreen.open) {
			if (key === "f") {
				event.preventDefault();
				fullscreen.enter();
			}
			return;
		}

		idle.poke(event);
		const onButton = (event.target as HTMLElement | null)?.closest("button, [role='slider'], a");
		let handled = true;
		if (key === "escape" || key === "f") fullscreen.exit();
		else if (key === "1" || key === "2" || key === "3") fullscreen.mode = MODES[Number(key) - 1];
		else if (key === "l") fullscreen.mode = "lyrics";
		else if (key === "q") fullscreen.mode = "queue";
		else if (key === "v") fullscreen.mode = "visualizer";
		// Space and arrows belong to a focused button or slider first.
		else if (key === " " && !onButton) player.togglePlayPause();
		else if (key === "arrowleft" && !onButton) player.seek(player.positionSecs - (event.shiftKey ? 15 : 5));
		else if (key === "arrowright" && !onButton) player.seek(player.positionSecs + (event.shiftKey ? 15 : 5));
		else if (key === "arrowup" && !onButton) player.setVolume(player.volume + 0.05);
		else if (key === "arrowdown" && !onButton) player.setVolume(player.volume - 0.05);
		else if (key === "m") player.toggleMute();
		else if (key === "n") player.next();
		else if (key === "p") player.previous();
		else handled = false;
		if (handled) event.preventDefault();
	}

	/** Grows out of the window while fading in; only fades when motion is reduced. */
	function enter(_node: Element) {
		const still = reducedMotion.current;
		return {
			duration: 320,
			easing: cubicOut,
			css: (t: number) => (still ? `opacity: ${t}` : `opacity: ${t}; transform: scale(${0.97 + 0.03 * t})`),
		};
	}

	function leave(_node: Element) {
		const still = reducedMotion.current;
		return {
			duration: 200,
			easing: cubicIn,
			css: (t: number) => (still ? `opacity: ${t}` : `opacity: ${t}; transform: scale(${0.985 + 0.015 * t})`),
		};
	}
</script>

<svelte:window {onkeydown} />

{#if fullscreen.open}
	<div
		bind:this={root}
		class="absolute inset-0 z-30 overflow-hidden text-foreground outline-none"
		class:cursor-none={idle.idle}
		role="dialog"
		aria-modal="true"
		aria-label="Now playing"
		tabindex="-1"
		data-idle={idle.idle}
		onpointermove={idle.poke}
		onpointerdown={idle.poke}
		onwheel={idle.poke}
		in:enter
		out:leave
	>
		{#if fullscreen.direction === "stage"}
			<StageFullscreen idle={idle.idle} />
		{:else if fullscreen.direction === "immersive"}
			<ImmersiveFullscreen idle={idle.idle} />
		{:else if fullscreen.direction === "studio"}
			<StudioFullscreen idle={idle.idle} />
		{:else}
			<MixFullscreen idle={idle.idle} />
		{/if}
	</div>
{/if}
