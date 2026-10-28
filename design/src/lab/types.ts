import type { Snippet } from "svelte";

/** A floating window on the fake desktop besides the main one (mini player, pop-ups). */
export type ExtraWindow = {
	id: string;
	title: string;
	/** Content size in CSS pixels, title bar not included. */
	width: number;
	height: number;
	content: Snippet;
};

/** Where the screens are shown: a fake desktop, a phone frame, or full screen on a real phone. */
export type Stage = "desktop" | "phone" | "bare";

export type Theme = "dark" | "light";
