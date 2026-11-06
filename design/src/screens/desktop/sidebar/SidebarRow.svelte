<script lang="ts">
	import type { Snippet } from "svelte";
	import { fade } from "svelte/transition";
	import { reducedMotion } from "../../fullscreen/shared/motion.svelte";
	import RhythmBars from "../rhythm/RhythmBars.svelte";
	import { sidebar } from "./sidebar.svelte";

	/**
	 * One sidebar row, the same anatomy in every mode: a 40px slot whose
	 * centre sits 30px from the window edge (the 60px rail's centre), then the
	 * label. The content is held at its expanded width, so collapsing narrows
	 * the row to its slot and clips the label instead of reflowing it.
	 *
	 * The playing source's row (`spectrum`, S26) carries the playing track
	 * row's rhythm backdrop inside its own rounded box: the row is `isolate`
	 * and clips, so the bars paint over its fill and under its slot and
	 * label, and follow its width as it collapses (the rail keeps them in the
	 * 40px square). The caller marks the label and count `data-rhythm-quiet`.
	 * Lab "Spectrum": On hover mounts them only while the pointer is on the
	 * row or it has keyboard focus, fading in and out; Always keeps them.
	 */
	let {
		label,
		current = false,
		fill = true,
		engaged = false,
		height = 40,
		rail,
		contentWidth,
		widthMs,
		labelOpacity,
		labelMs,
		onclick,
		ontip,
		onhover,
		onkeydown,
		popup,
		keyshortcuts,
		spectrum = false,
		element = $bindable(null),
		lead,
		children,
	}: {
		/** Accessible name; also the rail's tooltip. */
		label: string;
		/** The open destination. */
		current?: boolean;
		/** Current rows are filled; quiet rows (playlists) only brighten their text. */
		fill?: boolean;
		/** Looks hovered while something it opened is showing (its flyout). */
		engaged?: boolean;
		height?: number;
		rail: boolean;
		/** The row's width when expanded, kept while it collapses. */
		contentWidth: number;
		widthMs: number;
		labelOpacity: number;
		labelMs: number;
		onclick: () => void;
		/** The row asks for the rail tooltip (`null` hides it). */
		ontip: (row: HTMLElement | null, label: string) => void;
		/** The pointer entered (`true`) or left the row. */
		onhover?: (inside: boolean) => void;
		onkeydown?: (event: KeyboardEvent) => void;
		/** For a row whose activation opens a dialog: whether it is open. */
		popup?: { open: boolean };
		/** `aria-keyshortcuts`, for a dialog opened by a key rather than activation. */
		keyshortcuts?: string;
		/** This row is the playing source's: it may carry the rhythm backdrop. */
		spectrum?: boolean;
		element?: HTMLButtonElement | null;
		/** The 40px slot: an icon or a cover. */
		lead: Snippet;
		children: Snippet;
	} = $props();

	let hovered = $state(false);
	/** Keyboard focus only: a click leaves focus behind, and that should not pin the bars on. */
	let focused = $state(false);
	let backdrop = $state<HTMLElement | null>(null);

	const spectrumShown = $derived(spectrum && (sidebar.rowSpectrum === "always" || hovered || focused));
	/** The `duration-base` token; reduced motion simply shows and hides (it draws no bars anyway). */
	const fadeMs = $derived.by(() => {
		if (reducedMotion.current || typeof document === "undefined") return 0;
		const value = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--transition-duration-base"));
		return Number.isFinite(value) ? value : 200;
	});
</script>

<button
	bind:this={element}
	type="button"
	class="relative isolate flex shrink-0 items-center overflow-hidden rounded-lg text-left {current && fill
		? 'bg-foreground/[0.09] text-foreground'
		: current || engaged
			? 'text-foreground hover:bg-foreground/[0.05]'
			: 'text-muted-foreground hover:bg-foreground/[0.05] hover:text-foreground'} {engaged && !(current && fill)
		? 'bg-foreground/[0.05]'
		: ''}"
	style:width={rail ? "40px" : "100%"}
	style:height="{height}px"
	style:transition="width {widthMs}ms var(--ease-standard), background-color var(--transition-duration-quick) var(--ease-standard), color var(--transition-duration-quick) var(--ease-standard)"
	aria-label={label}
	aria-current={current ? "page" : undefined}
	aria-haspopup={popup ? "dialog" : undefined}
	aria-expanded={popup?.open}
	aria-keyshortcuts={keyshortcuts}
	{onclick}
	{onkeydown}
	onpointerenter={(event) => {
		hovered = true;
		// Hover first, so a row that is about to open a flyout can hold its tooltip back.
		onhover?.(true);
		ontip(event.currentTarget, label);
	}}
	onpointerleave={() => {
		hovered = false;
		onhover?.(false);
		ontip(null, label);
	}}
	onfocus={(event) => {
		focused = event.currentTarget.matches(":focus-visible");
		ontip(event.currentTarget, label);
	}}
	onblur={() => {
		focused = false;
		ontip(null, label);
	}}
>
	{#if spectrumShown}
		<!--
		  `-z-10` in the row's stacking context: over its fill, under its
		  content. The quiet marks are the row's, not this wrapper's.
		-->
		<span bind:this={backdrop} class="pointer-events-none absolute inset-0 -z-10" transition:fade={{ duration: fadeMs }}>
			<RhythmBars
				class="absolute inset-0 h-full w-full"
				pitch={11}
				minBars={4}
				max={0.6}
				subtle={0.06}
				strong={0.11}
				quiet={backdrop?.parentElement ?? null}
			/>
		</span>
	{/if}
	<span class="flex h-full shrink-0 items-center" style:width="{contentWidth}px">
		<span class="grid h-full w-10 shrink-0 place-items-center">{@render lead()}</span>
		<span
			class="flex min-w-0 flex-1 items-center gap-2 pr-2.5"
			style:opacity={labelOpacity}
			style:transition="opacity {labelMs}ms var(--ease-standard)"
		>
			{@render children()}
		</span>
	</span>
</button>
