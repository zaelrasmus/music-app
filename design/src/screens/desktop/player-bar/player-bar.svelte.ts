import { player, type Repeat } from "../../../data/player.svelte";

/**
 * The lab's player bar choices (S18, S19, S21, S22, S25): where the controls
 * sit, how big everything is, how the controls are drawn, what the seek looks
 * like and how much of the music's rhythm shows in the window. Separate
 * questions, tried as lab switches only; not in Settings yet.
 *
 * Layout:
 * - `classic` (default): the app's bar today. Track info left, transport over
 *   the seek bar in a fixed centre column, volume and panels right.
 * - `inline`: one row, after the Studio fullscreen transport. Transport first
 *   (so it never moves with the title), track info, a seek bar flexing over
 *   the free width between its times, then volume and panels.
 * - `edge`: the seek is a thin full-width line on the bar's top edge, in place
 *   of the hairline. One row below: transport left, track info centred,
 *   volume and panels right.
 * - `split` (S19): track info in a fixed-width column on the left, so the
 *   title's length never moves the transport; in the middle one centred
 *   cluster, transport then the seek between its times; panels on the right.
 *
 * Controls (S19), for every layout:
 * - `refined` (default): outline icons at one size and stroke, a gap rhythm by
 *   purpose (small inside a group, clearly bigger between groups), a dot
 *   under shuffle and repeat when on, the seek handle visible at rest, no
 *   queue counter. Play stays the one solid control.
 * - `current`: the bar as T18 built it, pixel for pixel, to compare against.
 *
 * Seek (S21), for Classic, Inline and Split; Edge keeps its top-edge line:
 * - `line` (default): the seek bar as the Controls switch draws it.
 * - `waveform`: Studio's waveform redrawn bar-sized and monochrome
 *   (`PlayerWaveform.svelte`), with the times as Studio sets them: elapsed
 *   on the left, the total on the right with "−remaining" under it.
 *
 * Rhythm (S22, S25d), one switch for every rhythm backdrop in the window:
 * the player bar's (`RhythmBackdrop.svelte`, every layout and both control
 * styles), the playing track row's and the sidebar foot's
 * (`rhythm/RhythmBars.svelte`).
 * - `subtle` (default): soft spectrum bars rising from each place's bottom
 *   edge, behind everything, in the foreground colour at about 9% (the
 *   playing row a step lower, 6%); they settle flat when playback pauses.
 * - `strong`: the same at about 16% (the playing row 11%).
 * - `off`: no backdrop anywhere.
 *
 * Size: one scale (`SCALES`) for the bar's height, cover, buttons, icons and
 * text together, so a size never grows only the buttons. `default` is the
 * app's bar to the pixel.
 *
 * Persisted (`design-lab:player-bar`) so a reload comes back to the same
 * board. URL parameters set a state for one visit, for screenshots:
 * `?playerLayout=classic|inline|edge|split`, `&playerSize=compact|default|large`,
 * `&playerControls=refined|current`, `&playerSeek=line|waveform`,
 * `&playerRhythm=off|subtle|strong`.
 * Screenshots only, never saved and applied to the shared fake player once at load: `&playerShuffle=1`,
 * `&playerRepeat=all|one`, so the on state can be shot without a click.
 */

export type PlayerLayout = "classic" | "inline" | "edge" | "split";
export type PlayerSize = "compact" | "default" | "large";
export type PlayerControls = "refined" | "current";
export type PlayerSeekStyle = "line" | "waveform";
export type PlayerRhythm = "off" | "subtle" | "strong";

export const LAYOUTS: readonly PlayerLayout[] = ["classic", "inline", "edge", "split"];
export const SIZES: readonly PlayerSize[] = ["compact", "default", "large"];
export const CONTROLS: readonly PlayerControls[] = ["refined", "current"];
export const SEEKS: readonly PlayerSeekStyle[] = ["line", "waveform"];
export const RHYTHMS: readonly PlayerRhythm[] = ["off", "subtle", "strong"];

/** One step of the scale, in px. */
export type PlayerScale = {
	/** The bar's height. */
	bar: number;
	cover: number;
	/** Ghost buttons (shuffle, skip, repeat, volume, panels). */
	ghost: number;
	/** Icons in the ghost buttons and the play button. */
	icon: number;
	/** Previous / next, drawn filled, a little larger than the rest. */
	skip: number;
	play: number;
	title: number;
	artist: number;
	/** Times and the queue count. */
	time: number;
	/** A time's box, wide enough for "00:00" at `time`. */
	timeBox: number;
	/** The volume bar. */
	volume: number;
	/** Inline and Edge only: the widest the track info may take. */
	info: number;
	/** Refined: the one icon size for every control, play's glyph included. */
	iconRefined: number;
	/** Refined: between buttons of one group (ghost buttons already pad their icons). */
	gapIn: number;
	/** Refined: a label to what it labels (cover to title, a time to the seek). */
	gapText: number;
	/** Refined: between groups; clearly bigger than `gapIn`. */
	gapOut: number;
	/** Refined: the on-state dot under shuffle and repeat. */
	dot: number;
	/** Split only: the left column's width, and the right one's, so the cluster sits on the window's centre. */
	split: number;
	/** Waveform seek, Classic: its height under the transport (what the bar has left below play). */
	wave: number;
	/** Waveform seek, Inline and Split: its height in the one row, the bar minus a margin above and below. */
	waveRow: number;
	/** Waveform seek: the "−remaining" line under the total, a step below `time`. */
	remain: number;
};

/**
 * Default: the app's bar (78px, 52px cover, size-8 buttons, 16px icons, 13/12/11px text, 102px volume).
 * The Refined icon is 18px at Default and keeps the 16 : 18 ratio across the steps.
 */
export const SCALES: Record<PlayerSize, PlayerScale> = {
	compact: { bar: 64, cover: 40, ghost: 28, icon: 14, skip: 16, play: 30, title: 12, artist: 11, time: 10, timeBox: 32, volume: 88, info: 224, iconRefined: 16, gapIn: 2, gapText: 8, gapOut: 16, dot: 3, split: 240, wave: 20, waveRow: 36, remain: 8.5 },
	default: { bar: 78, cover: 52, ghost: 32, icon: 16, skip: 18, play: 36, title: 13, artist: 12, time: 11, timeBox: 36, volume: 102, info: 256, iconRefined: 18, gapIn: 4, gapText: 10, gapOut: 24, dot: 4, split: 272, wave: 26, waveRow: 44, remain: 9.5 },
	large: { bar: 96, cover: 64, ghost: 40, icon: 20, skip: 22, play: 46, title: 15, artist: 13, time: 12, timeBox: 40, volume: 120, info: 288, iconRefined: 22, gapIn: 6, gapText: 12, gapOut: 28, dot: 4, split: 304, wave: 34, waveRow: 56, remain: 10.5 },
};

/** Current: the gaps T18's bar used (gap-1, gap-4, gap-3, gap-2.5), so the switch can bring it back exactly. */
export const CURRENT_GAPS = { in: 4, out: 16, info: 12, time: 10 } as const;

const KEY = "design-lab:player-bar";

type Saved = { layout?: PlayerLayout; size?: PlayerSize; controls?: PlayerControls; seek?: PlayerSeekStyle; rhythm?: PlayerRhythm };

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		return {
			layout: LAYOUTS.includes(saved.layout as PlayerLayout) ? (saved.layout as PlayerLayout) : undefined,
			size: SIZES.includes(saved.size as PlayerSize) ? (saved.size as PlayerSize) : undefined,
			controls: CONTROLS.includes(saved.controls as PlayerControls) ? (saved.controls as PlayerControls) : undefined,
			seek: SEEKS.includes(saved.seek as PlayerSeekStyle) ? (saved.seek as PlayerSeekStyle) : undefined,
			rhythm: RHYTHMS.includes(saved.rhythm as PlayerRhythm) ? (saved.rhythm as PlayerRhythm) : undefined,
		};
	} catch {
		return {};
	}
}

function fromUrl<T extends string>(name: string, allowed: readonly T[]): T | undefined {
	const value = new URLSearchParams(location.search).get(name) as T | null;
	return value !== null && allowed.includes(value) ? value : undefined;
}

class PlayerBarLab {
	#saved: Saved = read();

	#layout = $state<PlayerLayout>(fromUrl("playerLayout", LAYOUTS) ?? this.#saved.layout ?? "classic");
	#size = $state<PlayerSize>(fromUrl("playerSize", SIZES) ?? this.#saved.size ?? "default");
	#controls = $state<PlayerControls>(fromUrl("playerControls", CONTROLS) ?? this.#saved.controls ?? "refined");
	#seek = $state<PlayerSeekStyle>(fromUrl("playerSeek", SEEKS) ?? this.#saved.seek ?? "line");
	#rhythm = $state<PlayerRhythm>(fromUrl("playerRhythm", RHYTHMS) ?? this.#saved.rhythm ?? "subtle");

	constructor() {
		// Screenshot aids only: the fake player is shared by every screen, so these are not saved.
		if (new URLSearchParams(location.search).get("playerShuffle") === "1") player.shuffle = true;
		const repeat = fromUrl<Repeat>("playerRepeat", ["all", "one"]);
		if (repeat) player.repeat = repeat;
	}

	get layout(): PlayerLayout {
		return this.#layout;
	}

	set layout(value: PlayerLayout) {
		this.#layout = value;
		this.#save({ layout: value });
	}

	get size(): PlayerSize {
		return this.#size;
	}

	set size(value: PlayerSize) {
		this.#size = value;
		this.#save({ size: value });
	}

	get controls(): PlayerControls {
		return this.#controls;
	}

	set controls(value: PlayerControls) {
		this.#controls = value;
		this.#save({ controls: value });
	}

	get seek(): PlayerSeekStyle {
		return this.#seek;
	}

	set seek(value: PlayerSeekStyle) {
		this.#seek = value;
		this.#save({ seek: value });
	}

	get rhythm(): PlayerRhythm {
		return this.#rhythm;
	}

	set rhythm(value: PlayerRhythm) {
		this.#rhythm = value;
		this.#save({ rhythm: value });
	}

	/** The current step of the scale. */
	get scale(): PlayerScale {
		return SCALES[this.#size];
	}

	#save(patch: Saved) {
		this.#saved = { ...this.#saved, ...patch };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the choice still applies for this visit.
		}
	}
}

export const playerBar = new PlayerBarLab();
