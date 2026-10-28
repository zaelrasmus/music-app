<script lang="ts">
	let {
		value = $bindable(),
		label,
		min = 0,
		max = 100,
		step = 1,
		unit = "",
		format,
	}: {
		value: number;
		label: string;
		min?: number;
		max?: number;
		step?: number;
		/** Appended to the shown value, e.g. "px". Ignored when `format` is given. */
		unit?: string;
		format?: (value: number) => string;
	} = $props();

	const shown = $derived(format ? format(value) : `${value}${unit}`);
</script>

<label class="field">
	<span class="row">
		<span class="label">{label}</span>
		<output>{shown}</output>
	</span>
	<input type="range" {min} {max} {step} bind:value />
</label>

<style>
	.field {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.row {
		display: flex;
		justify-content: space-between;
		gap: 8px;
	}

	.label {
		color: var(--lab-fg-muted);
	}

	output {
		color: var(--lab-fg);
		font-variant-numeric: tabular-nums;
	}

	input {
		width: 100%;
		margin: 0;
		accent-color: var(--lab-accent);
		cursor: pointer;
	}
</style>
