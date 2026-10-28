<script lang="ts">
	let { checked = $bindable(), label }: { checked: boolean; label: string } = $props();
</script>

<label class="field">
	<span class="label">{label}</span>
	<input type="checkbox" role="switch" bind:checked />
</label>

<style>
	.field {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 8px;
		cursor: pointer;
	}

	.label {
		color: var(--lab-fg-muted);
	}

	input {
		appearance: none;
		position: relative;
		flex: none;
		width: 28px;
		height: 16px;
		margin: 0;
		border-radius: 999px;
		background: var(--lab-well);
		box-shadow: inset 0 0 0 1px var(--lab-border);
		cursor: pointer;
		transition: background-color 120ms ease-out;
	}

	input::after {
		content: "";
		position: absolute;
		top: 2px;
		left: 2px;
		width: 12px;
		height: 12px;
		border-radius: 999px;
		background: var(--lab-fg-muted);
		transition: transform 120ms ease-out, background-color 120ms ease-out;
	}

	input:checked {
		background: var(--lab-accent);
	}

	input:checked::after {
		transform: translateX(12px);
		background: #18181b;
	}

	input:focus-visible {
		outline: 1px solid var(--lab-accent);
		outline-offset: 2px;
	}
</style>
