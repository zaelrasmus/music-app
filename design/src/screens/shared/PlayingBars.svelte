<script lang="ts">
	import { analyser } from "../../data/analyser";
	import { reducedMotion } from "../fullscreen/shared/motion.svelte";

	/**
	 * The "this row is playing" mark, after the app's `playing-bars.svelte`:
	 * three bars that bounce while playing and freeze while paused.
	 *
	 * `live` (S22, desktop track list and queue tab) drives the three bars
	 * from the audio feed instead of the CSS loop: low, mid and high bands,
	 * so the row moves with the song. They ease down to the frozen height as
	 * the feed settles after a pause. Reduced motion keeps the CSS mark as
	 * it is. Without `live` nothing here runs: the other screens draw the
	 * mark exactly as before.
	 *
	 * `accent` (desktop, adaptive colour S45b) paints the bars in
	 * `--adaptive` instead of the inherited text colour.
	 */
	interface Props {
		animate?: boolean;
		live?: boolean;
		accent?: boolean;
		class?: string;
	}

	let { animate = true, live = false, accent = false, class: className = "" }: Props = $props();

	/** The frozen height, as the CSS mark's paused state. */
	const FLOOR = 0.35;
	/**
	 * Per band: the feed's highs are far quieter than its bass, so each is
	 * lifted to move over a similar range.
	 */
	const GAIN = [1.5, 2.4, 3.6];

	const driven = $derived(live && !reducedMotion.current);
	let bars: HTMLElement[] = [];

	$effect(() => {
		if (!driven) return;
		const level = [0, 0, 0];
		let handle = 0;
		let last = 0;
		const loop = (now: number) => {
			handle = requestAnimationFrame(loop);
			const dt = last === 0 ? 1 / 60 : Math.min((now - last) / 1000, 0.1);
			last = now;
			if (document.hidden) return;
			const f = analyser.sample(now);
			const bands = [f.bass, f.mid, f.treble];
			for (let i = 0; i < 3; i++) {
				const target = Math.min(1, bands[i] * GAIN[i]) * f.active;
				// Fast up, slower down: a beat shows, the fall does not flicker.
				level[i] += (target - level[i]) * Math.min(1, dt * (target > level[i] ? 20 : 6));
				const bar = bars[i];
				if (bar) bar.style.height = `${(FLOOR + (1 - FLOOR) * level[i]) * 100}%`;
			}
		};
		handle = requestAnimationFrame(loop);
		return () => {
			cancelAnimationFrame(handle);
			// Hand the bars back to the stylesheet.
			for (const bar of bars) bar?.style.removeProperty("height");
		};
	});
</script>

<span
	class="flex h-3 items-end gap-[2px] {className}"
	style:color={accent ? "var(--adaptive)" : undefined}
	aria-hidden="true"
	data-animate={animate && !driven}
>
	<i bind:this={bars[0]} style="--delay: 0ms; --peak: 100%"></i>
	<i bind:this={bars[1]} style="--delay: -160ms; --peak: 60%"></i>
	<i bind:this={bars[2]} style="--delay: -320ms; --peak: 85%"></i>
</span>

<style>
	i {
		display: block;
		width: 2px;
		height: 35%;
		border-radius: 999px;
		background-color: currentColor;
		transform-origin: bottom;
	}

	[data-animate="true"] i {
		animation: bounce 900ms ease-in-out infinite alternate;
		animation-delay: var(--delay);
	}

	@keyframes bounce {
		from {
			height: 25%;
		}
		to {
			height: var(--peak);
		}
	}
</style>
