<script lang="ts">
	/**
	 * The letter rail (S29h): A–Z and "#" down the list's right edge while the
	 * list runs alphabetically (title, artist or album), so a long library is
	 * one click from any letter. Letters with no rows are dimmed and inert.
	 * A click, or a press dragged along the rail, puts the first row filed
	 * under that letter at the top of the list.
	 *
	 * It sits in a wrapper that does not scroll, over the scroller's right
	 * padding (the view widens that padding while the rail shows). Rows are
	 * found by `data-letter`, which the view puts on the first row (or group)
	 * per letter; the jump is the scroller's own `scrollTo`, never
	 * `scrollIntoView`, which also scrolls the lab's clipped outer frames.
	 * The jump honours the scroller's `scroll-padding-top`, so a row lands
	 * just under a toolbar pinned inside the list (S30a), not behind it; the
	 * view sets `--rail-top` so the rail starts below the head.
	 *
	 * One tab stop: arrows move between the letters that have rows, Enter
	 * jumps (as a click does).
	 *
	 * After the app: the library's virtual list needs each letter's first index
	 * from the query (a count per letter) and scrolls to that index.
	 */
	interface Props {
		scroller: HTMLElement | null;
		/** Letters with at least one row. */
		present: Set<string>;
		/** The list runs Z–A: so does the rail. */
		descending?: boolean;
	}

	let { scroller, present, descending = false }: Props = $props();

	const ALPHABET = ["#", ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
	const letters = $derived(descending ? [...ALPHABET].reverse() : ALPHABET);

	let rail = $state<HTMLElement | null>(null);
	let focused = $state<string | null>(null);
	let dragging = false;

	const tabStop = $derived(focused && present.has(focused) ? focused : (letters.find((l) => present.has(l)) ?? null));

	function jump(letter: string) {
		if (!scroller || !present.has(letter)) return;
		const target = scroller.querySelector<HTMLElement>(`[data-letter="${CSS.escape(letter)}"]`);
		if (!target) return;
		const pinned = parseFloat(getComputedStyle(scroller).scrollPaddingTop) || 0;
		const top = target.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop - pinned;
		scroller.scrollTo({ top: Math.max(0, top) });
	}

	/** The letter under the pointer, from the rail's own box (pointer capture moves events off the buttons). */
	function letterAt(y: number): string | null {
		if (!rail) return null;
		const box = rail.getBoundingClientRect();
		const at = Math.floor(((y - box.top) / box.height) * letters.length);
		return letters[Math.min(letters.length - 1, Math.max(0, at))] ?? null;
	}

	function onpointerdown(event: PointerEvent) {
		if (event.button !== 0) return;
		dragging = true;
		rail?.setPointerCapture(event.pointerId);
		const letter = letterAt(event.clientY);
		if (letter) jump(letter);
	}

	function onpointermove(event: PointerEvent) {
		if (!dragging) return;
		const letter = letterAt(event.clientY);
		if (letter) jump(letter);
	}

	function stop(event: PointerEvent) {
		dragging = false;
		if (rail?.hasPointerCapture(event.pointerId)) rail.releasePointerCapture(event.pointerId);
	}

	function onkeydown(event: KeyboardEvent) {
		const live = letters.filter((l) => present.has(l));
		const at = live.indexOf(tabStop ?? "");
		let next: string | undefined;
		if (event.key === "ArrowDown") next = live[Math.min(live.length - 1, at + 1)];
		else if (event.key === "ArrowUp") next = live[Math.max(0, at - 1)];
		else if (event.key === "Home") next = live[0];
		else if (event.key === "End") next = live[live.length - 1];
		else if (event.key === "Enter" || event.key === " ") {
			event.preventDefault();
			if (tabStop) jump(tabStop);
			return;
		} else return;
		event.preventDefault();
		if (!next) return;
		focused = next;
		rail?.querySelector<HTMLElement>(`[data-rail-letter="${CSS.escape(next)}"]`)?.focus();
	}
</script>

<div
	bind:this={rail}
	class="rail"
	role="toolbar"
	aria-orientation="vertical"
	aria-label="Jump to letter"
	tabindex="-1"
	{onpointerdown}
	{onpointermove}
	onpointerup={stop}
	onpointercancel={stop}
	{onkeydown}
>
	{#each letters as letter (letter)}
		{@const live = present.has(letter)}
		<button
			type="button"
			class="letter"
			class:live
			data-rail-letter={letter}
			disabled={!live}
			tabindex={letter === tabStop ? 0 : -1}
			aria-label={letter === "#" ? "Jump to numbers and symbols" : `Jump to ${letter}`}
			onfocus={() => (focused = letter)}
		>
			{letter}
		</button>
	{/each}
</div>

<style>
	.rail {
		position: absolute;
		top: var(--rail-top, 8px);
		right: 12px;
		bottom: 24px;
		z-index: 2;
		display: flex;
		width: 20px;
		flex-direction: column;
		justify-content: center;
		touch-action: none;
		user-select: none;
	}

	.letter {
		display: grid;
		min-height: 0;
		max-height: 17px;
		flex: 1 1 0;
		place-items: center;
		border-radius: 4px;
		color: color-mix(in oklch, var(--muted-foreground) 45%, transparent);
		font-size: 10px;
		font-weight: 600;
		line-height: 1;
		transition: color 120ms var(--ease-standard), background-color 120ms var(--ease-standard);
	}

	.letter.live {
		color: var(--foreground);
	}

	/* A press can start on a dimmed letter: the rail takes it. */
	.letter:not(.live) {
		pointer-events: none;
	}

	.letter.live:hover,
	.letter.live:focus-visible {
		background: var(--accent);
		outline: none;
	}
</style>
