<script lang="ts">
	import { fade } from "svelte/transition";
	import { analyser } from "../../../data/analyser";
	import type { Palette } from "../../../data/palette";
	import { onFrame, reducedMotion } from "../shared/motion.svelte";
	import { tokenDuration } from "./stage.svelte";

	/**
	 * The opaque backdrop: a near-black base tinted with the cover's hue, two
	 * large blurred blobs in `deep` and `deep2` that drift slowly, a vignette and
	 * a faint grain. While playing, the blobs breathe with the bass (scale up to
	 * 1.04). A track change crossfades to the new palette. Reduced motion: no
	 * drift, no breathing.
	 */
	let { palette, seed }: { palette: Palette; seed: string } = $props();

	let breath = $state<HTMLDivElement | null>(null);
	let bass = 0;

	onFrame((now, dt) => {
		if (!breath) return;
		if (reducedMotion.current) {
			breath.style.transform = "";
			return;
		}
		const f = analyser.sample(now);
		// A slow follower: the blobs swell with the low end, never twitch on each kick.
		bass += (f.bass * f.active - bass) * Math.min(1, dt * 3.2);
		breath.style.transform = `scale(${1 + 0.04 * Math.min(1, bass * 1.35)})`;
	});

	// Inline fractal noise; tiled, so it costs one small texture.
	const grain =
		"url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='180' height='180'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/%3E%3CfeColorMatrix values='0 0 0 0 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0.55 0'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)'/%3E%3C/svg%3E\")";
</script>

<div class="pointer-events-none absolute inset-0 overflow-hidden" aria-hidden="true">
	<div class="absolute inset-0" style:background-color="oklch(0.12 0.022 {palette.hue})"></div>
	<div bind:this={breath} class="absolute inset-0 origin-center will-change-transform">
		{#key seed}
			<div
				class="absolute inset-0"
				in:fade={{ duration: tokenDuration("slow") * 3 }}
				out:fade={{ duration: tokenDuration("slow") * 3 }}
			>
				<div class="blob blob-a" class:still={reducedMotion.current} style:--c={palette.deep}></div>
				<div class="blob blob-b" class:still={reducedMotion.current} style:--c={palette.deep2}></div>
				<!-- A small, brighter core inside the first blob, so the tint reads as the cover's colour. -->
				<div class="blob blob-core" class:still={reducedMotion.current} style:--c={palette.vividAlpha(0.17)}></div>
			</div>
		{/key}
	</div>
	<div class="vignette absolute inset-0"></div>
	<div class="absolute inset-0 opacity-[0.07] mix-blend-overlay" style:background-image={grain}></div>
</div>

<style>
	.blob {
		position: absolute;
		border-radius: 9999px;
		background: radial-gradient(closest-side, var(--c), transparent);
		filter: blur(48px);
	}

	.blob-a {
		width: 95cqmax;
		height: 95cqmax;
		left: -30cqmax;
		top: -38cqmax;
		animation: drift-a 46s ease-in-out infinite alternate;
	}

	.blob-b {
		width: 90cqmax;
		height: 90cqmax;
		right: -32cqmax;
		bottom: -40cqmax;
		animation: drift-b 58s ease-in-out infinite alternate;
	}

	.blob-core {
		width: 46cqmax;
		height: 46cqmax;
		left: 2cqmax;
		top: 4cqmax;
		filter: blur(70px);
		animation: drift-b 40s ease-in-out infinite alternate-reverse;
	}

	.still {
		animation: none;
	}

	@keyframes drift-a {
		from {
			transform: translate(0, 0) scale(1);
		}
		to {
			transform: translate(16cqw, 12cqh) scale(1.08);
		}
	}

	@keyframes drift-b {
		from {
			transform: translate(0, 0) scale(1.05);
		}
		to {
			transform: translate(-14cqw, -10cqh) scale(0.95);
		}
	}

	.vignette {
		background:
			radial-gradient(ellipse 120% 95% at 50% 45%, transparent 45%, oklch(0 0 0 / 0.55) 100%),
			linear-gradient(to bottom, oklch(0 0 0 / 0.18), transparent 22%, transparent 70%, oklch(0 0 0 / 0.32));
	}
</style>
