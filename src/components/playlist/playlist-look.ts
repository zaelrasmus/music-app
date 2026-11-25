/**
 * The playlist page's look (refresh S35-S37, S43-S44), PROVISIONAL: every
 * value here is pending the user's decision (port S11, T24). They are built
 * today as constants, one line each, so trying another is changing one
 * line; none is a Settings row. Each lists the lab's options beside it.
 * The backdrop's reach, its blur and header shade, the sheet and the space
 * above the toolbar are the user's own, Settings → Appearance → Playlist
 * page → Fine-tune (`$lib/playlist-look.svelte.ts`, the hybrid artboard's
 * (04) controls, at its default values until moved).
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
