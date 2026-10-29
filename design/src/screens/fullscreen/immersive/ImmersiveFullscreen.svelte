<script lang="ts">
	import { fullscreen, MODE_LABELS } from "../fullscreen.svelte";

	/** Direction placeholder: replaced by the direction's own design. */
	let { idle }: { idle: boolean } = $props();
</script>

<div class="grid h-full w-full place-items-center bg-background" data-idle={idle}>
	<div class="flex flex-col items-center gap-3">
		<p class="text-2xl font-semibold">Immersive: {MODE_LABELS[fullscreen.mode]}</p>
		<button type="button" class="rounded-md bg-secondary px-3 py-1.5 text-sm" onclick={() => fullscreen.exit()}>Exit</button>
	</div>
</div>
