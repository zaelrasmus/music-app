<script lang="ts">
	import { fullscreen, MODE_LABELS } from "../fullscreen.svelte";

	/** Direction placeholder: replaced by the direction's own design. */
	let { idle }: { idle: boolean } = $props();
</script>

<div class="grid h-full w-full place-items-center bg-background" data-idle={idle}>
	<p class="text-2xl font-semibold">Mix: {MODE_LABELS[fullscreen.mode]}</p>
</div>
