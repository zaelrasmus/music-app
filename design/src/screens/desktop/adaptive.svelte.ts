import { coverSeed, hash } from "../../data/cover";
import type { Oklch } from "../../data/artwork";
import { player } from "../../data/player.svelte";
import type { Track } from "../../data/tracks";
import { lit } from "./playlist/covers.svelte";

/**
 * Adaptive colour (S45, L97-L98): the playing song's cover colours a few
 * playback places, so colour means "what is playing now". A candidate app
 * setting (Off / Accents / Accents + Ambient, with an Intensity slider);
 * the lab adds one toggle per place and the crossfade time.
 *
 * Level (`?adaptive=off|accents|ambient`, default `accents`):
 * - `off`: the window as before, black and white.
 * - `accents`, Layer 1: the seek bar's played part (line, Edge line and
 *   waveform), the volume fill, the playing bars on the current row (track
 *   lists, queue, search, a playing playlist card) and the rhythm bars (the
 *   player bar's, the playing row's backdrop and the sidebar row; all under
 *   the Playing bars toggle, at `backdropGain` times their alpha), the
 *   lyrics Spotlight on the sung line, and the Sound tab's lit parts (EQ
 *   curve and the spectrum behind it, tempo lights, meters, scope).
 * - `ambient`, Layer 1 and Layer 2: also a soft wash behind the player bar
 *   coming from its cover (`BAR_WASH`% at full intensity) and a tint over
 *   the right panel (`PANEL_TINT`%).
 * Layer 3 is skipped on purpose (L98): body text, selection, focus,
 * toggles, the Play button and the window background never take the colour,
 * and a playlist page's backdrop keeps the playlist's colour.
 *
 * The colour (S45a): the playing track's cover's dominant colour, lifted to
 * read as light like the toolbar glow's `light` (`covers.svelte.ts`'s `lit`,
 * OKLCH L >= 0.72). The lab's track covers are `coverGradient`s, whose
 * first colour is known (`oklch(0.66 0.16 hue)`), so nothing is sampled;
 * the real app takes it from the artwork as `coverTones` does. A near-grey
 * cover (chroma under `GREY_CHROMA`, the sampling's own grey cut) has no
 * colour: every place stays the foreground (white). The lab's covers all
 * have chroma 0.16, so that rule never triggers by itself: `?adaptiveGrey=1`
 * (or the lab's "Grey cover" toggle; one visit, not saved) treats every
 * cover as grey (chroma `FAKE_GREY_CHROMA`) to test it.
 *
 * Intensity (`?adaptiveIntensity=0..100`, default 100): Layer 1 is the
 * colour mixed with the foreground (100: the colour, 0: white); Layer 2's
 * washes scale with it.
 *
 * Transition (`?adaptiveFade=0..1500` ms, default 700): the crossfade on a
 * song change. The colour is two registered custom properties set on the
 * desktop screen's root (`rootStyle`) with a CSS transition, so every place
 * reading them, canvases included (they read the computed value each
 * frame), fades together:
 * - `--adaptive-source`: the colour, or the foreground when there is none.
 * - `--adaptive-glow`: the colour, or transparent: the washes' ink.
 * - `--adaptive`: Layer 1's ink, the source mixed with the foreground by
 *   Intensity (registered too, so its computed value is a plain colour).
 * - `--adaptive-bar-wash`, `--adaptive-panel-tint`: Layer 2's strengths, %.
 *
 * Places (lab only, `?adaptiveSeek=0|1`, `&adaptiveVolume`,
 * `&adaptivePlayingBars`, `&adaptiveLyrics`, `&adaptiveSound`,
 * `&adaptiveBarWash`, `&adaptivePanelTint`; all on by default): a place
 * takes the colour only when its toggle is on and the level reaches its
 * layer (`on(place)`).
 *
 * Existing Cover options stay (L65): Sound colour Cover and the panel's
 * tint keep working on their own; where adaptive applies it sits above
 * them (Sound: adaptive's palette replaces Mono or Cover; the panel: its
 * wash over the quiet tint's blurred cover).
 *
 * Persisted (`design-lab:adaptive`); a URL parameter sets its value for one
 * visit and is not saved.
 */

export type AdaptiveLevel = "off" | "accents" | "ambient";
export const LEVELS: readonly AdaptiveLevel[] = ["off", "accents", "ambient"];

export type AdaptivePlace = "seek" | "volume" | "playingBars" | "lyrics" | "sound" | "barWash" | "panelTint";
export const ACCENT_PLACES: readonly AdaptivePlace[] = ["seek", "volume", "playingBars", "lyrics", "sound"];
export const AMBIENT_PLACES: readonly AdaptivePlace[] = ["barWash", "panelTint"];
const PLACES: readonly AdaptivePlace[] = [...ACCENT_PLACES, ...AMBIENT_PLACES];

export const INTENSITY = { min: 0, max: 100 } as const;
export const FADE = { min: 0, max: 1500 } as const;

/** The player bar wash's strength at its cover, % of the colour at full intensity (S45c: about 3-6%). */
export const BAR_WASH = 6;
/** The right panel tint's strength at its top, % of the colour at full intensity. */
export const PANEL_TINT = 5;
/** A cover with less OKLCH chroma than this is grey: no colour (as `coverTones`' sampling cuts grey pixels). */
export const GREY_CHROMA = 0.04;
/** The chroma `?adaptiveGrey=1` gives every lab cover: under `GREY_CHROMA`. */
const FAKE_GREY_CHROMA = 0.02;

const KEY = "design-lab:adaptive";
const params = new URLSearchParams(location.search);

/** The URL parameter of each place's toggle. */
const PARAM: Record<AdaptivePlace, string> = {
	seek: "adaptiveSeek",
	volume: "adaptiveVolume",
	playingBars: "adaptivePlayingBars",
	lyrics: "adaptiveLyrics",
	sound: "adaptiveSound",
	barWash: "adaptiveBarWash",
	panelTint: "adaptivePanelTint",
};

type Saved = { level?: unknown; intensity?: unknown; fade?: unknown; places?: Record<string, unknown> };

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		return raw && typeof raw === "object" ? (raw as Saved) : {};
	} catch {
		return {};
	}
}

function number(param: string, saved: unknown, range: { min: number; max: number }, fallback: number): number {
	for (const raw of [params.get(param), saved]) {
		if (raw === null || raw === undefined || raw === "") continue;
		const n = Number(raw);
		if (Number.isFinite(n)) return Math.min(range.max, Math.max(range.min, Math.round(n)));
	}
	return fallback;
}

function flag(param: string, saved: unknown): boolean {
	const raw = params.get(param);
	if (raw === "1" || raw === "0") return raw === "1";
	return typeof saved === "boolean" ? saved : true;
}

/**
 * The cover's dominant colour; null when the cover is near grey. Lab covers
 * are gradients, so it is their first colour; `grey` fakes a grey cover.
 */
export function coverColour(track: Track, grey = false): Oklch | null {
	const colour: Oklch = { l: 0.66, c: grey ? FAKE_GREY_CHROMA : 0.16, h: hash(coverSeed(track) || "untitled") % 360 };
	return colour.c < GREY_CHROMA ? null : colour;
}

/** A dominant colour as the adaptive colour, hex: lifted to read as light; null for a near-grey one. */
export function adaptiveColourOf(colour: Oklch | null): string | null {
	return colour && colour.c >= GREY_CHROMA ? lit(colour) : null;
}

class Adaptive {
	#saved = read();

	#level = $state<AdaptiveLevel>(
		LEVELS.find((v) => v === params.get("adaptive")) ?? LEVELS.find((v) => v === this.#saved.level) ?? "accents",
	);
	#intensity = $state(number("adaptiveIntensity", this.#saved.intensity, INTENSITY, 100));
	#fade = $state(number("adaptiveFade", this.#saved.fade, FADE, 700));
	#places = $state<Record<AdaptivePlace, boolean>>(
		Object.fromEntries(PLACES.map((p) => [p, flag(PARAM[p], this.#saved.places?.[p])])) as Record<AdaptivePlace, boolean>,
	);

	/** Lab test: every cover counts as grey (`?adaptiveGrey=1`); not saved. */
	greyCovers = $state(params.get("adaptiveGrey") === "1");

	/** The playing track's cover colour (OKLCH), null with nothing playing or a grey cover. */
	readonly dominant = $derived(player.track ? coverColour(player.track, this.greyCovers) : null);
	/** The adaptive colour, hex; null when there is none (places stay the foreground). */
	readonly colour = $derived(adaptiveColourOf(this.dominant));
	/**
	 * The alpha factor for a backdrop drawn in `--adaptive` (rhythm bars, the
	 * EQ spectrum, S45b): the colour is far darker than the white foreground
	 * (about 40% of its luminance), so at the foreground's alpha its hue reads
	 * as grey. 2 at full intensity, back to 1 at intensity 0 (white) or with
	 * no colour, so the backdrop stays about as light as the white one.
	 */
	readonly backdropGain = $derived(this.colour ? 1 + this.#intensity / 100 : 1);

	get level(): AdaptiveLevel {
		return this.#level;
	}
	set level(value: AdaptiveLevel) {
		this.#level = value;
		this.#save();
	}

	get intensity(): number {
		return this.#intensity;
	}
	set intensity(value: number) {
		this.#intensity = Math.min(INTENSITY.max, Math.max(INTENSITY.min, Math.round(value)));
		this.#save();
	}

	/** The crossfade on a song change, ms. */
	get fade(): number {
		return this.#fade;
	}
	set fade(value: number) {
		this.#fade = Math.min(FADE.max, Math.max(FADE.min, Math.round(value)));
		this.#save();
	}

	/** The place's lab toggle, whatever the level. */
	enabled(place: AdaptivePlace): boolean {
		return this.#places[place];
	}

	setEnabled(place: AdaptivePlace, value: boolean) {
		this.#places[place] = value;
		this.#save();
	}

	/** True when the place takes the colour now: its toggle is on and the level reaches its layer. */
	on(place: AdaptivePlace): boolean {
		if (!this.#places[place] || this.#level === "off") return false;
		return this.#level === "ambient" || ACCENT_PLACES.includes(place);
	}

	/** The custom properties for the desktop screen's root, as `style:` values (see the header). */
	readonly rootStyle = $derived({
		source: this.colour ?? "var(--foreground)",
		glow: this.colour ?? "transparent",
		ink: `color-mix(in oklab, var(--adaptive-source) ${this.#intensity}%, var(--foreground))`,
		barWash: `${(BAR_WASH * this.#intensity) / 100}%`,
		panelTint: `${(PANEL_TINT * this.#intensity) / 100}%`,
		transition: `--adaptive-source ${this.#fade}ms ease-in-out, --adaptive-glow ${this.#fade}ms ease-in-out`,
	});

	#save() {
		try {
			localStorage.setItem(
				KEY,
				JSON.stringify({ level: this.#level, intensity: this.#intensity, fade: this.#fade, places: { ...this.#places } }),
			);
		} catch {
			// The lab keeps working without storage.
		}
	}
}

/**
 * Registered, so a transition can interpolate them and a canvas reads a
 * plain colour from `getComputedStyle`. Once per document: registering twice
 * throws (a hot reload of this module).
 */
function register(name: string, initial: string) {
	try {
		CSS.registerProperty({ name, syntax: "<color>", inherits: true, initialValue: initial });
	} catch {
		// Already registered.
	}
}
register("--adaptive-source", "white");
register("--adaptive-glow", "transparent");
register("--adaptive", "white");

export const adaptive = new Adaptive();
