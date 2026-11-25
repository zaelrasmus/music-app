/**
 * The playlist page's look (refresh S35-S37, S43-S44), PROVISIONAL: every
 * value here is pending the user's decision (port S11, T24). They are built
 * today as constants, one line each, so trying another is changing one
 * line; none is a Settings row. Each lists the lab's options beside it.
 * The backdrop's reach and the sheet are the user's choice of the hybrid
 * artboard (04), at its default values.
 */

/** Behind the header (S36a, S37a). Lab: "off" / "tint" / "colour" / "blur" (Blurred cover). */
export const BACKDROP: "off" | "tint" | "colour" | "blur" = "blur";

/**
 * How far the backdrop reaches into the list (S36b, S37b). Lab: "header"
 * (reference 2) / "partway" (Spotify) / "ref1" (Reference 1) / "list"
 * (Whole list). Only Reference 1 is built here.
 */
export const FADE: "ref1" = "ref1";

/**
 * Reference 1: px below the toolbar's bottom where the backdrop is gone
 * (S37b), faded out over its last 160px (the page's `REACH_FADE`). Lab:
 * 120-720; the hybrid artboard's default, 320.
 */
export const REACH = 320;

/**
 * The sheet (design/playlist-header/04-hybrid.html, the user's "hybrid
 * between A and B": the blurred cover as today, "the dark surface stills
 * behind the toolbar but stays fade like 03"): one translucent surface
 * from the toolbar's top edge at rest down behind every row, a 1px
 * hairline along its top (`playlist-backdrop.svelte`). Chosen, at the
 * artboard's defaults ("use the default ones"): the window's surface at
 * this %, over the backdrop. Lab: 30-85.
 */
export const SHEET = 60;

/** The sheet's frost: what the backdrop shows through it blurs this many px more. Lab: 0-40. */
export const SHEET_FROST = 12;

/**
 * What the toolbar's band shows of the backdrop once stuck (S43b). Lab:
 * "neutral" / "hint" (refresh L95, "feels so right") / "backdrop". Neutral
 * and Hint are built; Backdrop (the band's own copy of the backdrop) is not.
 */
export const TOOLBAR_BACKDROP: "neutral" | "hint" = "hint";

/** Hint: what the glow is centred on (S44a). Lab: "cover" (the docked cover) / "name" (its whole line). */
export const GLOW_SOURCE: "cover" | "name" = "name";

/** Hint: the glow's share of the cover's colour at its centre, % (S43c). Lab: 6-60. */
export const GLOW_STRENGTH = 24;

/** Hint: px past the source where the glow is gone, sideways (S43c). Lab: 150-400. */
export const GLOW_REACH = 260;

/** Hint: a second, smaller glow (S44b). Lab: "off" / "play" (behind Play) / "tools" (behind the right-hand group). */
export const SECOND_SPOT: "off" | "play" | "tools" = "off";

/** The second spot's share of the cover's second colour at its centre, % (S44b). Lab: 6-60. */
export const SPOT_STRENGTH = 18;

/** The header's cover, px (S36e). Lab: 176 / 232. */
export const COVER_SIZE: 176 | 232 = 176;
