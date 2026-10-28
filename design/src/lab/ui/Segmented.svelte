<script lang="ts" generics="T extends string">
	import type { Option } from "./types";

	let {
		options,
		value = $bindable(),
		label,
	}: { options: readonly Option<T>[]; value: T; label?: string } = $props();
</script>

<div class="field">
	{#if label}<span class="label">{label}</span>{/if}
	<div class="track" role="radiogroup" aria-label={label}>
		{#each options as option (option.value)}
			<button
				type="button"
				role="radio"
				aria-checked={value === option.value}
				title={option.label}
				onclick={() => (value = option.value)}
			>
				{#if option.icon}
					<option.icon size={13} strokeWidth={2} />
				{/if}
				<span>{option.label}</span>
			</button>
		{/each}
	</div>
</div>

<style>
	.field {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.label {
		color: var(--lab-fg-muted);
	}

	.track {
		display: flex;
		gap: 2px;
		padding: 2px;
		border-radius: 7px;
		background: var(--lab-well);
	}

	button {
		flex: 1 1 0;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		min-width: 0;
		padding: 4px 6px;
		border: 0;
		border-radius: 5px;
		background: transparent;
		color: var(--lab-fg-muted);
		font: inherit;
		cursor: pointer;
		white-space: nowrap;
	}

	button :global(svg) {
		flex: none;
	}

	button:hover {
		color: var(--lab-fg);
	}

	button[aria-checked="true"] {
		background: var(--lab-raised);
		color: var(--lab-fg);
		box-shadow: inset 0 0 0 1px var(--lab-border);
	}

	button:focus-visible {
		outline: 1px solid var(--lab-accent);
		outline-offset: 1px;
	}
</style>
