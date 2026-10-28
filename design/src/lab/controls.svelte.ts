import { getContext, onDestroy, setContext, type Snippet } from "svelte";

/**
 * Lets a stage add its own section to the lab toolbar without editing it.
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
	/** The section the toolbar renders, if any. */
	section = $state<Snippet | null>(null);
	#owner: symbol | null = null;

	claim(owner: symbol, section: Snippet | null) {
		this.#owner = section ? owner : null;
		this.section = section;
	}

	release(owner: symbol) {
		// A stage being torn down must not wipe the section of the stage that replaced it.
		if (this.#owner !== owner) return;
		this.#owner = null;
		this.section = null;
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
	/** Show `section` in the toolbar, replacing whatever was there; `null` removes it. */
	set(section: Snippet | null): void;
};

/** A stage's side. Call during component initialisation; cleared on destroy. */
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
