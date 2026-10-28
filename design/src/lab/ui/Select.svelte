<script lang="ts" generics="T extends string">
	import type { Option } from "./types";

	let {
		options,
		value = $bindable(),
		label,
	}: { options: readonly Option<T>[]; value: T; label: string } = $props();
</script>

<label class="field">
	<span class="label">{label}</span>
	<select bind:value>
		{#each options as option (option.value)}
			<option value={option.value}>{option.label}</option>
		{/each}
	</select>
</label>

<style>
	.field {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
	}

	.label {
		color: var(--lab-fg-muted);
	}

	select {
		min-width: 0;
		max-width: 60%;
		padding: 3px 6px;
		border: 1px solid var(--lab-border);
		border-radius: 6px;
		background: var(--lab-well);
		color: var(--lab-fg);
		font: inherit;
		color-scheme: dark;
		cursor: pointer;
	}

	select:focus-visible {
		outline: 1px solid var(--lab-accent);
		outline-offset: 1px;
	}
</style>
