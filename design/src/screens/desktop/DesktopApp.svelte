<script lang="ts">
	/*
	 * PLACEHOLDER (T1). T4 replaces this file.
	 *
	 * The main desktop window's content. Fills its container and reserves
	 * `var(--lab-titlebar-height)` at the top (36px with the stage's "custom"
	 * title bar, 0px otherwise).
	 */
</script>

<div
	class="flex h-full w-full flex-col gap-2 bg-background p-6 text-foreground"
	style:padding-top="calc(var(--lab-titlebar-height, 0px) + 1.5rem)"
>
	<h1 class="text-2xl font-semibold">Library</h1>
	<p class="text-sm text-muted-foreground">Desktop screen placeholder. T4 builds the real one with fake data.</p>
	<div class="mt-4 flex gap-2">
		<button
			type="button"
			class="rounded-lg bg-primary px-4 py-2 text-sm text-primary-foreground transition-opacity duration-base ease-standard hover:opacity-80"
		>
			Play
		</button>
		<span class="rounded-lg border border-border bg-card px-4 py-2 text-sm text-card-foreground">Card</span>
	</div>
</div>
