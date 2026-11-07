/**
 * The page toolbar's look, settled in the lab (refresh S34) and shipped as
 * constants: Filled controls, Compact labels, 28px tall with 8px corners.
 * The filter is a field that turns into a button on a narrow toolbar (port
 * S9, L11; was S34d's button). Each page keeps its own toolbar contents until
 * its redesign; what they share reads these through the frame's custom
 * properties (`page-frame.svelte`, always Filled). Compact labels and the
 * filter belong to the library's own controls (`library-tools.svelte`,
 * `library-filter.svelte`), so they have no value here.
 */
export const TOOLBAR_SIZE = 28;
export const TOOLBAR_RADIUS = 8;

/** The side padding at 28px: Play and Shuffle (`pad`), pills and the field's icon (`start`, `end`). */
export const TOOLBAR_PADDING = { pad: 12, start: 10, end: 8 } as const;

/** Air over and under a toolbar docked in the bar, px (refresh S41a). */
export const DOCK_AIR = 10;

/** The bar a docked toolbar needs: the controls and their air. */
export const DOCKED_BAR = TOOLBAR_SIZE + 2 * DOCK_AIR;

/**
 * The Toolbar tone (refresh S42b, S43a): the share of the foreground, %,
 * mixed into the toolbar's band while it is pinned under the bar, and
 * nowhere else. A constant (L4): judged at the first tryout, changed here.
 */
export const TOOLBAR_TONE = 3;
