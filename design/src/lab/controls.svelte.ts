import { getContext, onDestroy, setContext, type Snippet } from "svelte";

/**
 * Lets a stage or a screen add its own section to the lab toolbar without
 * editing it. Several owners can each hold one section; the toolbar shows them
 * in the order they were first set.
 *
 *   // App.svelte (once)
 *   provideLabControls();
 *
 *   // a stage, during component initialisation
 *   const controls = useLabControls();
 *   onMount(() => controls.set(section));   // {#snippet section()}...{/snippet}
 *
 * The section is removed when the stage is destroyed, or with `set(null)`.
 * Build sections from the primitives in `./ui` so every control looks alike.
 */

const KEY = Symbol("lab-controls");

class LabControls {
	#entries = $state<{ owner: symbol; section: Snippet }[]>([]);

	/** The sections the toolbar renders, in order. */
	sections = $derived(this.#entries.map((entry) => entry.section));

	claim(owner: symbol, section: Snippet) {
		const i = this.#entries.findIndex((entry) => entry.owner === owner);
		if (i === -1) this.#entries.push({ owner, section });
		else this.#entries[i] = { owner, section };
	}

	release(owner: symbol) {
		// Only the owner's own section goes: a stage being torn down must not wipe another's.
		this.#entries = this.#entries.filter((entry) => entry.owner !== owner);
	}
}

export type { LabControls };

export function provideLabControls(): LabControls {
	return setContext(KEY, new LabControls());
}

/** The toolbar's side: read the registered section. */
export function getLabControls(): LabControls {
	const controls = getContext<LabControls | undefined>(KEY);
	if (!controls) throw new Error("getLabControls() needs provideLabControls() in an ancestor (App.svelte).");
	return controls;
}

export type LabControlsHandle = {
	/** Show `section` in the toolbar, replacing this owner's previous one; `null` removes it. */
	set(section: Snippet | null): void;
};

/** A stage's or screen's side. Call during component initialisation; cleared on destroy. */
export function useLabControls(): LabControlsHandle {
	const controls = getLabControls();
	const owner = Symbol("lab-controls-owner");
	onDestroy(() => controls.release(owner));
	return {
		set(section) {
			if (section) controls.claim(owner, section);
			else controls.release(owner);
		},
	};
}
