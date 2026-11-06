import { TITLEBAR_RANGE } from "./chrome";
import { desktop } from "./desktop-settings.svelte";

/**
 * The main window's title bar height as drawn (S41a): the user's height
 * (`desktop.prefs.titlebarHeight`), or more when the screen asks for it.
 * The desktop screen sets `floor` while its toolbar docks in the bar, so
 * the bar grows to fit the toolbar instead of the toolbar overhanging it.
 * The height is fixed per setting, never per scroll position, so nothing
 * moves while scrolling.
 */
class Titlebar {
	/** The least height the screen needs, px (0: none). */
	floor = $state(0);

	get height(): number {
		return Math.min(Math.max(desktop.prefs.titlebarHeight, this.floor), TITLEBAR_RANGE.max);
	}

	/** True when the screen's floor, not the user's height, decides the bar. */
	get grown(): boolean {
		return this.floor > desktop.prefs.titlebarHeight;
	}
}

export const titlebar = new Titlebar();
