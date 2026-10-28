<script lang="ts">
	/*
	 * PLACEHOLDER (T1). T4 replaces this file.
	 *
	 * The phone app. Fills its container and pads itself with the stage's
	 * `--safe-top/-bottom/-left/-right` variables (PhoneStage, or
	 * env(safe-area-inset-*) in bare mode).
	 */
</script>

<div
	class="flex h-full w-full flex-col gap-2 bg-background text-foreground"
	style:padding="calc(var(--safe-top, 0px) + 1rem) calc(var(--safe-right, 0px) + 1rem) calc(var(--safe-bottom, 0px) + 1rem) calc(var(--safe-left, 0px) + 1rem)"
>
	<h1 class="text-2xl font-semibold">Library</h1>
	<p class="text-sm text-muted-foreground">Phone screen placeholder. T4 builds the real one with fake data.</p>
	<div class="mt-auto rounded-xl bg-card p-4 text-card-foreground">
		<p class="text-sm font-medium">Now playing</p>
		<p class="text-xs text-muted-foreground">Placeholder</p>
	</div>
</div>
