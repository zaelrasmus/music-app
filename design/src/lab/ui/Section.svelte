<script lang="ts">
	import type { Snippet } from "svelte";

	let { title, children }: { title: string; children: Snippet } = $props();
</script>

<section>
	<h3>{title}</h3>
	<div class="body">
		{@render children()}
	</div>
</section>

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 8px;
		padding: 10px 12px;
		border-top: 1px solid var(--lab-border);
	}

	h3 {
		margin: 0;
		font-size: 10px;
		font-weight: 600;
		letter-spacing: 0.08em;
		text-transform: uppercase;
		color: var(--lab-fg-muted);
	}

	.body {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
</style>
