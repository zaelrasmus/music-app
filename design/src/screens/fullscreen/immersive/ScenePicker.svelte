<script lang="ts">
	import Radio from "@lucide/svelte/icons/radio";
	import Sparkles from "@lucide/svelte/icons/sparkles";
	import Waves from "@lucide/svelte/icons/waves";
	import { immersive, SCENE_LABELS, SCENES, type Scene } from "./immersive.svelte";
	import Tip from "./Tip.svelte";

	/**
	 * The visualizer's scene picker, in the dock while the visualizer shows. A
	 * radio group: arrow keys move and pick. Labels show when the dock is wide
	 * enough (a container query on the dock), icons with tooltips otherwise.
	 */
	const icons = { aurora: Waves, nebula: Sparkles, pulse: Radio };
	const options: (HTMLButtonElement | null)[] = $state([null, null, null]);
	const index = $derived(SCENES.indexOf(immersive.scene));

	function pick(scene: Scene, focus = false) {
		immersive.scene = scene;
		if (focus) options[SCENES.indexOf(scene)]?.focus();
	}

	function key(event: KeyboardEvent) {
		let next: number | null = null;
		if (event.key === "ArrowRight" || event.key === "ArrowDown") next = (index + 1) % SCENES.length;
		else if (event.key === "ArrowLeft" || event.key === "ArrowUp") next = (index - 1 + SCENES.length) % SCENES.length;
		if (next === null) return;
		event.preventDefault();
		event.stopPropagation();
		pick(SCENES[next], true);
	}
</script>

<div role="radiogroup" aria-label="Scene" tabindex="-1" class="flex shrink-0 items-center gap-0.5" onkeydown={key}>
	{#each SCENES as scene, i (scene)}
		{@const Icon = icons[scene]}
		{@const checked = immersive.scene === scene}
		<button
			bind:this={options[i]}
			type="button"
			role="radio"
			aria-checked={checked}
			aria-label={SCENE_LABELS[scene]}
			tabindex={checked ? 0 : -1}
			class="group/tip relative flex h-8 items-center gap-1.5 rounded-full px-2 text-xs font-medium transition-colors duration-quick ease-standard focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none {checked
				? 'bg-foreground/12 text-foreground'
				: 'text-muted-foreground hover:bg-accent hover:text-foreground'}"
			onclick={() => pick(scene)}
		>
			<Icon class="size-4" />
			<span class="hidden @min-[1120px]/dock:inline">{SCENE_LABELS[scene]}</span>
			<span class="@min-[1120px]/dock:hidden"><Tip label="Scene: {SCENE_LABELS[scene]}" /></span>
		</button>
	{/each}
</div>
