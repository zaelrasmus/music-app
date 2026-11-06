import type { Snippet } from "svelte";

/**
 * Retired (T35, S32): nothing imports this any more. The library's toolbar
 * now docks into the title bar as one element (`LibraryHeader.svelte`)
 * instead of a copy drawn in the strip; kept only until the user decides
 * to delete it.
 *
 * The title bar strip's slot (S31a): the open view's toolbar, drawn by
 * `DesktopApp.svelte` in its title bar strip after the sidebar button. The
 * library registers it while it is mounted and its "Toolbar: In title bar"
 * switch is on; the layout reports what the strip has room for.
 *
 * `room` follows the settings, never whether the right panel is open: a
 * panel that reaches the window top keeps its width clear of the slot open
 * or closed, so opening or closing it never moves anything in the slot.
 */
class TitlebarSlot {
	/** What the strip shows after the sidebar button, or null. */
	content = $state<Snippet | null>(null);
	/** The strip's height, px (0 without the stage's custom title bar). Set by the layout. */
	height = $state(0);
	/** The width the slot may take, px, left of the panel's reserve and the window buttons. Set by the layout. */
	room = $state(0);
}

export const titlebarSlot = new TitlebarSlot();
