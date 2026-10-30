<script lang="ts">
	/**
	 * A tooltip for the dock's icon buttons: the label and, when there is one,
	 * the shortcut in a key cap. Shown on hover and on keyboard focus of the
	 * parent, which must carry the `group/tip` and `relative` classes.
	 */
	let { label, keys = [], side = "top" }: { label: string; keys?: string[]; side?: "top" | "bottom" } = $props();
</script>

<span
	class="pointer-events-none absolute left-1/2 z-10 flex -translate-x-1/2 items-center gap-1.5 rounded-md border border-border bg-popover/95 px-2 py-1 text-xs font-medium whitespace-nowrap text-popover-foreground opacity-0 shadow-lg transition-[opacity,translate] duration-quick ease-standard group-hover/tip:opacity-100 group-focus-visible/tip:opacity-100 {side ===
	'top'
		? 'bottom-full mb-2 translate-y-1 group-hover/tip:translate-y-0 group-focus-visible/tip:translate-y-0'
		: 'top-full mt-2 -translate-y-1 group-hover/tip:translate-y-0 group-focus-visible/tip:translate-y-0'}"
	aria-hidden="true"
>
	{label}
	{#each keys as key (key)}
		<kbd
			class="grid h-4 min-w-4 place-items-center rounded-[4px] border border-border bg-accent px-1 font-sans text-[10px] leading-none text-muted-foreground"
			>{key}</kbd
		>
	{/each}
</span>
