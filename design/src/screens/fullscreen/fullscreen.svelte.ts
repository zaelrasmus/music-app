import type { LyricKind } from "../../data/lyrics";

/**
 * The fullscreen player's state: whether it is open, which mode it shows, and
 * which design direction the lab draws it with.
 *
 * Mode and direction persist (`design-lab:fullscreen`), so a reload while
 * iterating comes back to the same board. URL parameters set a state for one
 * visit, for screenshots: `?fullscreen=lyrics|queue|visualizer` opens it,
 * `&direction=stage|immersive|studio|mix`, `&playing=1` starts playback.
 */

export type FullscreenMode = "lyrics" | "queue" | "visualizer";
export type FullscreenDirection = "stage" | "immersive" | "studio" | "mix";

export const MODES: readonly FullscreenMode[] = ["lyrics", "queue", "visualizer"];
export const DIRECTIONS: readonly FullscreenDirection[] = ["stage", "immersive", "studio", "mix"];

export const MODE_LABELS: Record<FullscreenMode, string> = {
	lyrics: "Lyrics",
	queue: "Queue",
	visualizer: "Visualizer",
};

/** The lab's lyrics override: the track's own kind, or force one to design that state. */
export type LyricsState = "auto" | LyricKind;

const KEY = "design-lab:fullscreen";

type Saved = { open?: boolean; mode?: FullscreenMode; direction?: FullscreenDirection };

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		return {
			open: typeof saved.open === "boolean" ? saved.open : undefined,
			mode: MODES.includes(saved.mode as FullscreenMode) ? (saved.mode as FullscreenMode) : undefined,
			direction: DIRECTIONS.includes(saved.direction as FullscreenDirection)
				? (saved.direction as FullscreenDirection)
				: undefined,
		};
	} catch {
		return {};
	}
}

const params = new URLSearchParams(location.search);
const urlMode = params.get("fullscreen") as FullscreenMode | null;
const urlDirection = params.get("direction") as FullscreenDirection | null;

class Fullscreen {
	#saved: Saved = read();
	#fromUrl = urlMode !== null && MODES.includes(urlMode);
	#open = $state(this.#fromUrl || (this.#saved.open ?? false));
	#mode = $state<FullscreenMode>(this.#fromUrl ? (urlMode as FullscreenMode) : (this.#saved.mode ?? "lyrics"));
	#direction = $state<FullscreenDirection>(
		urlDirection && DIRECTIONS.includes(urlDirection) ? urlDirection : (this.#saved.direction ?? "stage"),
	);

	/** Lab only, not saved: show the lyrics as this kind whatever the track has. */
	lyricsState = $state<LyricsState>("auto");

	/** Asked for with `?playing=1`; read once by the shell. */
	readonly autoplay = params.get("playing") === "1";

	get open(): boolean {
		return this.#open;
	}

	set open(value: boolean) {
		this.#open = value;
		this.#save({ open: value });
	}

	get mode(): FullscreenMode {
		return this.#mode;
	}

	set mode(value: FullscreenMode) {
		this.#mode = value;
		this.#save({ mode: value });
	}

	get direction(): FullscreenDirection {
		return this.#direction;
	}

	set direction(value: FullscreenDirection) {
		this.#direction = value;
		this.#save({ direction: value });
	}

	/** Open, optionally in `mode`. */
	enter(mode?: FullscreenMode) {
		if (mode) this.mode = mode;
		this.open = true;
	}

	exit() {
		this.open = false;
	}

	/** The next or previous mode, wrapping. */
	cycle(step: 1 | -1) {
		const i = MODES.indexOf(this.#mode);
		this.mode = MODES[(i + step + MODES.length) % MODES.length];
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

export const fullscreen = new Fullscreen();
