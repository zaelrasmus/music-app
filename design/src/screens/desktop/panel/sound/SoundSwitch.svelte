<script lang="ts">
	/**
	 * The Sound content's on/off switch (the equalizer, loudness
	 * normalisation). Hand-built like the app's, for the app's reason: which
	 * way it is set must be obvious at a glance mid-comparison. Smaller than
	 * the Settings one (a heading's height) and monochrome: foreground when
	 * on, a muted track when off. Scoped CSS rather than new Tailwind
	 * classes, so a long-running dev server cannot serve it unstyled.
	 */

	interface Props {
		checked: boolean;
		label: string;
		onchange: (checked: boolean) => void;
	}

	let { checked, label, onchange }: Props = $props();
</script>

<button
	type="button"
	role="switch"
	aria-checked={checked}
	aria-label={label}
	title={label}
	class="switch focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
	data-on={checked}
	onclick={() => onchange(!checked)}
>
	<span class="knob" aria-hidden="true"></span>
</button>

<style>
	.switch {
		position: relative;
		display: inline-flex;
		flex-shrink: 0;
		align-items: center;
		width: 28px;
		height: 16px;
		border-radius: 9999px;
		background: color-mix(in oklab, var(--muted-foreground) 35%, transparent);
		cursor: pointer;
		transition: background-color 150ms ease;
	}
	.switch[data-on="true"] {
		background: var(--foreground);
	}
	.knob {
		width: 12px;
		height: 12px;
		border-radius: 9999px;
		background: var(--background);
		transform: translateX(2px);
		transition: transform 150ms ease;
	}
	.switch[data-on="true"] .knob {
		transform: translateX(14px);
	}
	@media (prefers-reduced-motion: reduce) {
		.switch,
		.knob {
			transition: none;
		}
	}
</style>
