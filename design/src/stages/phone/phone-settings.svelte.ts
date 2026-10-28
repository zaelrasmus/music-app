import { DEVICE_IDS, type DeviceId, type NavStyle } from "./devices";

/**
 * Phone stage settings, persisted to localStorage (`design-lab:phone`).
 *
 * URL params override them for this visit and are never saved, so a capture
 * URL does not change the lab you come back to:
 *
 *   ?stage=phone&device=s24&e2e=0&nav=buttons&rotate=1&icons=dark&zoom=100&second=pixel8
 *
 * A change made in the lab panel is an explicit choice: it is saved and drops
 * its own param from the URL, like the lab's `?bare`.
 */

export type StatusIcons = "auto" | "light" | "dark";
export type Zoom = "fit" | "100";

type Values = {
	device: DeviceId;
	customWidth: number;
	customHeight: number;
	rotate: boolean;
	edgeToEdge: boolean;
	nav: NavStyle;
	icons: StatusIcons;
	zoom: Zoom;
	second: boolean;
	secondDevice: DeviceId;
};

const KEY = "design-lab:phone";

const DEFAULTS: Values = {
	device: "pixel8",
	customWidth: 390,
	customHeight: 844,
	rotate: false,
	// The Android default since API 35, and what the app does (enableEdgeToEdge).
	edgeToEdge: true,
	nav: "gesture",
	icons: "auto",
	zoom: "fit",
	second: false,
	secondDevice: "s24",
};

export const CUSTOM_WIDTH = { min: 280, max: 800 };
export const CUSTOM_HEIGHT = { min: 480, max: 1280 };

/** URL param per setting. `second=<device>` also turns the second device on. */
const PARAMS: Record<keyof Values, string> = {
	device: "device",
	customWidth: "w",
	customHeight: "h",
	rotate: "rotate",
	edgeToEdge: "e2e",
	nav: "nav",
	icons: "icons",
	zoom: "zoom",
	second: "second",
	secondDevice: "second",
};

const oneOf =
	<T extends string>(choices: readonly T[]) =>
	(raw: unknown): T | undefined =>
		choices.includes(raw as T) ? (raw as T) : undefined;

const flag = (raw: unknown): boolean | undefined => {
	if (typeof raw === "boolean") return raw;
	if (raw === "1" || raw === "true" || raw === "") return true;
	if (raw === "0" || raw === "false") return false;
	return undefined;
};

const size =
	(range: { min: number; max: number }) =>
	(raw: unknown): number | undefined => {
		const value = typeof raw === "number" ? raw : typeof raw === "string" ? Number(raw) : NaN;
		return Number.isFinite(value) ? Math.round(Math.min(range.max, Math.max(range.min, value))) : undefined;
	};

const PARSE: { [K in keyof Values]: (raw: unknown) => Values[K] | undefined } = {
	device: oneOf(DEVICE_IDS),
	customWidth: size(CUSTOM_WIDTH),
	customHeight: size(CUSTOM_HEIGHT),
	rotate: flag,
	edgeToEdge: flag,
	nav: oneOf<NavStyle>(["gesture", "buttons"]),
	icons: oneOf<StatusIcons>(["auto", "light", "dark"]),
	zoom: oneOf<Zoom>(["fit", "100"]),
	// `second=0|1`, or `second=<device>`.
	second: (raw) => flag(raw) ?? (oneOf(DEVICE_IDS)(raw) ? true : undefined),
	secondDevice: oneOf(DEVICE_IDS),
};

function parse(source: (key: keyof Values) => unknown): Partial<Values> {
	const values: Partial<Values> = {};
	for (const key of Object.keys(PARSE) as (keyof Values)[]) {
		const value = PARSE[key](source(key));
		if (value !== undefined) (values as Record<string, unknown>)[key] = value;
	}
	return values;
}

function readSaved(): Partial<Values> {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		return parse((key) => saved[key]);
	} catch {
		return {};
	}
}

function readUrl(): Partial<Values> {
	const params = new URLSearchParams(location.search);
	return parse((key) => params.get(PARAMS[key]) ?? undefined);
}

class PhoneSettings {
	#saved = readSaved();
	#values = $state<Values>({ ...DEFAULTS, ...this.#saved, ...readUrl() });

	get device() { return this.#values.device; }
	set device(value) { this.#set("device", value); }

	get customWidth() { return this.#values.customWidth; }
	set customWidth(value) { this.#set("customWidth", value); }

	get customHeight() { return this.#values.customHeight; }
	set customHeight(value) { this.#set("customHeight", value); }

	get rotate() { return this.#values.rotate; }
	set rotate(value) { this.#set("rotate", value); }

	get edgeToEdge() { return this.#values.edgeToEdge; }
	set edgeToEdge(value) { this.#set("edgeToEdge", value); }

	get nav() { return this.#values.nav; }
	set nav(value) { this.#set("nav", value); }

	get icons() { return this.#values.icons; }
	set icons(value) { this.#set("icons", value); }

	get zoom() { return this.#values.zoom; }
	set zoom(value) { this.#set("zoom", value); }

	get second() { return this.#values.second; }
	set second(value) { this.#set("second", value); }

	get secondDevice() { return this.#values.secondDevice; }
	set secondDevice(value) { this.#set("secondDevice", value); }

	/** An explicit choice: applied, saved, and its URL override dropped. */
	#set<K extends keyof Values>(key: K, value: Values[K]) {
		this.#values[key] = value;
		this.#saved = { ...this.#saved, [key]: value };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the setting still applies for this visit.
		}
		const url = new URL(location.href);
		const param = PARAMS[key];
		if (url.searchParams.has(param)) {
			url.searchParams.delete(param);
			history.replaceState(history.state, "", url);
		}
	}
}

export const phone = new PhoneSettings();
