<script lang="ts">
	/**
	 * The "this row is playing" mark, after the app's `playing-bars.svelte`:
	 * three bars that bounce while playing and freeze while paused.
	 */
	interface Props {
		animate?: boolean;
		class?: string;
	}

	let { animate = true, class: className = "" }: Props = $props();
</script>

<span class="flex h-3 items-end gap-[2px] {className}" aria-hidden="true" data-animate={animate}>
	<i style="--delay: 0ms; --peak: 100%"></i>
	<i style="--delay: -160ms; --peak: 60%"></i>
	<i style="--delay: -320ms; --peak: 85%"></i>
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
