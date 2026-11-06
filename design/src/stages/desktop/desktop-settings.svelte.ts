import type { Theme } from "../../lab/types";

/**
 * Desktop stage settings, persisted to localStorage (`design-lab:desktop`).
 *
 * URL parameters override them for one visit and are not saved until the
 * user changes that setting in the lab panel (capture aid for headless
 * screenshots):
 *
 *   ?wallpaper=bloom-dark|bloom-light|macos|plain-dark|plain-light|busy|image
 *   &titlebar=windows|macos|custom|none   &titlebarSize=standard|tall
 *   &material=opaque|mica|acrylic   &tint=0..100   &blur=0..120
 *   &taskbar=0|1   &extras=0|1   &theme=dark|light
 *
 * `titlebarSize` only matters in the custom style (36px or 48px).
 * `tint` and `blur` tune the material picked (they are kept per material).
 * `theme` forces the lab theme while the desktop stage is shown; it is never
 * saved. Window geometry params (`size`, `maximized`) live in windows.svelte.ts.
 */

export type TitlebarStyle = "windows" | "macos" | "custom" | "none";
export type TitlebarSize = "standard" | "tall";
export type Material = "opaque" | "mica" | "acrylic";
export type WallpaperId = "bloom-dark" | "bloom-light" | "macos" | "plain-dark" | "plain-light" | "busy" | "image";

/** Tint opacity (percent of `--background`) and blur radius (px) of a see-through material. */
export type Tuning = { tint: number; blur: number };

export type DesktopPrefs = {
	wallpaper: WallpaperId;
	titlebar: TitlebarStyle;
	/** Height of the custom title bar: standard 36px, tall 48px. */
	titlebarSize: TitlebarSize;
	material: Material;
	tuning: Record<Exclude<Material, "opaque">, Tuning>;
	taskbar: boolean;
	/** All extra windows on or off. */
	extras: boolean;
	/** Ids of extra windows the user closed. */
	closed: string[];
	/** Ids of extra windows kept above the others. */
	pinned: string[];
};

export const WALLPAPER_IDS: readonly WallpaperId[] = [
	"bloom-dark",
	"bloom-light",
	"macos",
	"plain-dark",
	"plain-light",
	"busy",
	"image",
];
export const TITLEBAR_STYLES: readonly TitlebarStyle[] = ["windows", "macos", "custom", "none"];
export const TITLEBAR_SIZES: readonly TitlebarSize[] = ["standard", "tall"];
export const MATERIALS: readonly Material[] = ["opaque", "mica", "acrylic"];
const THEMES: readonly Theme[] = ["dark", "light"];

export const TINT_RANGE = { min: 0, max: 100 } as const;
export const BLUR_RANGE = { min: 0, max: 120 } as const;

const DEFAULTS: DesktopPrefs = {
	wallpaper: "bloom-dark",
	titlebar: "windows",
	titlebarSize: "standard",
	material: "opaque",
	tuning: { mica: { tint: 72, blur: 80 }, acrylic: { tint: 55, blur: 30 } },
	taskbar: true,
	extras: true,
	closed: [],
	pinned: [],
};

const KEY = "design-lab:desktop";

function oneOf<T extends string>(list: readonly T[], value: unknown): T | undefined {
	return list.includes(value as T) ? (value as T) : undefined;
}

function clampNumber(value: unknown, range: { min: number; max: number }): number | undefined {
	const n = typeof value === "string" ? Number(value) : value;
	if (typeof n !== "number" || !Number.isFinite(n)) return undefined;
	return Math.min(range.max, Math.max(range.min, Math.round(n)));
}

function tuning(value: unknown, fallback: Tuning): Tuning {
	const raw = (typeof value === "object" && value !== null ? value : {}) as Record<string, unknown>;
	return {
		tint: clampNumber(raw.tint, TINT_RANGE) ?? fallback.tint,
		blur: clampNumber(raw.blur, BLUR_RANGE) ?? fallback.blur,
	};
}

function ids(value: unknown): string[] {
	return Array.isArray(value) ? value.filter((id): id is string => typeof id === "string") : [];
}

function readSaved(): DesktopPrefs {
	let raw: Record<string, unknown> = {};
	try {
		const parsed: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof parsed === "object" && parsed !== null) raw = parsed as Record<string, unknown>;
	} catch {
		// Unreadable: start from the defaults.
	}
	const savedTuning = (typeof raw.tuning === "object" && raw.tuning !== null ? raw.tuning : {}) as Record<string, unknown>;
	return {
		wallpaper: oneOf(WALLPAPER_IDS, raw.wallpaper) ?? DEFAULTS.wallpaper,
		titlebar: oneOf(TITLEBAR_STYLES, raw.titlebar) ?? DEFAULTS.titlebar,
		titlebarSize: oneOf(TITLEBAR_SIZES, raw.titlebarSize) ?? DEFAULTS.titlebarSize,
		material: oneOf(MATERIALS, raw.material) ?? DEFAULTS.material,
		tuning: {
			mica: tuning(savedTuning.mica, DEFAULTS.tuning.mica),
			acrylic: tuning(savedTuning.acrylic, DEFAULTS.tuning.acrylic),
		},
		taskbar: typeof raw.taskbar === "boolean" ? raw.taskbar : DEFAULTS.taskbar,
		extras: typeof raw.extras === "boolean" ? raw.extras : DEFAULTS.extras,
		closed: ids(raw.closed),
		pinned: ids(raw.pinned),
	};
}

function flag(value: string | null): boolean | undefined {
	if (value === "1" || value === "true") return true;
	if (value === "0" || value === "false") return false;
	return undefined;
}

/** The URL overrides, applied on top of the saved prefs. */
function readParams(saved: DesktopPrefs): { prefs: Partial<DesktopPrefs>; theme?: Theme } {
	const params = new URLSearchParams(location.search);
	const prefs: Partial<DesktopPrefs> = {};
	const wallpaper = oneOf(WALLPAPER_IDS, params.get("wallpaper"));
	if (wallpaper) prefs.wallpaper = wallpaper;
	const titlebar = oneOf(TITLEBAR_STYLES, params.get("titlebar"));
	if (titlebar) prefs.titlebar = titlebar;
	const titlebarSize = oneOf(TITLEBAR_SIZES, params.get("titlebarSize"));
	if (titlebarSize) prefs.titlebarSize = titlebarSize;
	const material = oneOf(MATERIALS, params.get("material"));
	if (material) prefs.material = material;
	const tint = clampNumber(params.get("tint") ?? undefined, TINT_RANGE);
	const blur = clampNumber(params.get("blur") ?? undefined, BLUR_RANGE);
	const tuned = material ?? saved.material;
	if ((tint !== undefined || blur !== undefined) && tuned !== "opaque") {
		const current = saved.tuning[tuned];
		prefs.tuning = { ...saved.tuning, [tuned]: { tint: tint ?? current.tint, blur: blur ?? current.blur } };
	}
	const taskbar = flag(params.get("taskbar"));
	if (taskbar !== undefined) prefs.taskbar = taskbar;
	const extras = flag(params.get("extras"));
	if (extras !== undefined) prefs.extras = extras;
	return { prefs, theme: oneOf(THEMES, params.get("theme")) };
}

const initial = readSaved();
const overrides = readParams(initial);

class DesktopSettings {
	#saved: DesktopPrefs = initial;
	/** Live values: the saved prefs with the URL overrides on top. */
	prefs = $state<DesktopPrefs>({ ...structuredClone(initial), ...overrides.prefs });
	/** Theme forced by `?theme=`, or null to follow the lab. */
	readonly theme: Theme | null = overrides.theme ?? null;

	/** An explicit choice: applied and saved (it also ends that key's URL override). */
	set<K extends keyof DesktopPrefs>(key: K, value: DesktopPrefs[K]) {
		this.prefs[key] = value;
		this.#saved = { ...this.#saved, [key]: $state.snapshot(value) };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the choice still applies for this visit.
		}
	}

	setTuning(material: Exclude<Material, "opaque">, patch: Partial<Tuning>) {
		this.set("tuning", { ...$state.snapshot(this.prefs.tuning), [material]: { ...this.prefs.tuning[material], ...patch } });
	}

	toggleId(key: "closed" | "pinned", id: string, on: boolean) {
		const list = this.prefs[key].filter((other) => other !== id);
		this.set(key, on ? [...list, id] : list);
	}
}

export const desktop = new DesktopSettings();
