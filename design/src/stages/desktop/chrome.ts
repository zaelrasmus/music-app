/** Window chrome sizes in CSS pixels. Approximate Windows 11. */

/**
 * The main window's title bar height (S41a): the space the screen reserves at
 * the top (`--lab-titlebar-height`), the drag strip and the caption buttons'
 * height. `min` is the standard bar; the user's slider goes up to `max`, and
 * the screen may ask for more (`titlebarFloor`) to fit a toolbar docked in it.
 * The buttons keep their width at every height.
 */
export const TITLEBAR_RANGE = { min: 36, max: 72 } as const;

/** Height of the extra windows' close / pin controls, shown on hover over their content. */
export const EXTRA_CONTROLS_HEIGHT = 28;

/** Corner radius of a restored window. */
export const WINDOW_RADIUS = 8;

/** Bottom of the screen taken by the taskbar. */
export const TASKBAR_HEIGHT = 48;

export const MAIN_MIN_SIZE = { w: 480, h: 320 } as const;

export const SIZE_PRESETS = [
	{ w: 1024, h: 700 },
	{ w: 1280, h: 800 },
	{ w: 1440, h: 900 },
] as const;

/**
 * Anything a pointer can use; window drags never start on these. Anything
 * else in the top strip drags the window, so a toolbar docked there (the
 * library's, S32) keeps its gaps, and the title passing under the bar,
 * draggable.
 */
export const INTERACTIVE =
	"button, a, input, select, textarea, label, summary, [role='button'], [role='slider'], [role='tab'], [contenteditable], [data-no-drag]";
