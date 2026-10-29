import { SIZE_PRESETS } from "./chrome";

/**
 * Window geometry on the fake desktop: the main window's restored rectangle,
 * maximized state, extra window positions and z-order. Persisted to
 * localStorage (`design-lab:desktop-windows`) when a gesture or a lab action
 * ends, never on every pointer move.
 *
 * URL capture aid (not saved until the user moves the window):
 *   ?size=1280x800   main window size, centred
 *   ?maximized=1     main window maximized
 */

export type Point = { x: number; y: number };
export type Rect = Point & { w: number; h: number };
/** The area windows may use: the desktop minus the taskbar or dock. */
export type WorkArea = { w: number; h: number };

const KEY = "design-lab:desktop-windows";

function isRect(value: unknown): value is Rect {
	if (typeof value !== "object" || value === null) return false;
	const r = value as Record<string, unknown>;
	return [r.x, r.y, r.w, r.h].every((n) => typeof n === "number" && Number.isFinite(n));
}

function isPoint(value: unknown): value is Point {
	if (typeof value !== "object" || value === null) return false;
	const p = value as Record<string, unknown>;
	return [p.x, p.y].every((n) => typeof n === "number" && Number.isFinite(n));
}

type Saved = { main?: Rect; maximized?: boolean; extras: Record<string, Point> };

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return { extras: {} };
		const saved = raw as Record<string, unknown>;
		const extras: Record<string, Point> = {};
		if (typeof saved.extras === "object" && saved.extras !== null) {
			for (const [id, point] of Object.entries(saved.extras)) if (isPoint(point)) extras[id] = point;
		}
		return {
			main: isRect(saved.main) ? saved.main : undefined,
			maximized: typeof saved.maximized === "boolean" ? saved.maximized : undefined,
			extras,
		};
	} catch {
		return { extras: {} };
	}
}

function sizeParam(value: string | null): { w: number; h: number } | undefined {
	const match = value?.match(/^(\d{3,4})x(\d{3,4})$/);
	return match ? { w: Number(match[1]), h: Number(match[2]) } : undefined;
}

const saved = read();
const params = new URLSearchParams(location.search);
const paramSize = sizeParam(params.get("size"));
const paramMaximized = params.get("maximized");

export const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

class DesktopWindows {
	/** The main window's restored rectangle (outer frame, title bar included). */
	main = $state<Rect>(paramSize ? { x: 0, y: 0, ...paramSize } : (saved.main ?? { x: 0, y: 0, ...SIZE_PRESETS[1] }));
	maximized = $state<boolean>(paramMaximized !== null ? paramMaximized === "1" : (saved.maximized ?? false));
	/** Hidden by its minimize control; not saved. */
	minimized = $state(false);
	/** Extra window positions by id; missing ids get a default spot. */
	extras = $state<Record<string, Point>>(saved.extras);
	/** Window ids, back to front. */
	order = $state<string[]>(["main"]);
	/** False until the main window has a position (saved, or centred once the desktop is measured). */
	placed = !paramSize && saved.main !== undefined;

	front(id: string) {
		if (this.order.at(-1) === id) return;
		this.order = [...this.order.filter((other) => other !== id), id];
	}

	/** First placement: centre the restored rectangle, keeping the maximized state (`?maximized=1`). */
	place(work: WorkArea) {
		const w = Math.min(this.main.w, Math.max(320, work.w - 32));
		const h = Math.min(this.main.h, Math.max(240, work.h - 32));
		this.main = { w, h, x: Math.round((work.w - w) / 2), y: Math.max(0, Math.round((work.h - h) / 2)) };
		this.placed = true;
	}

	/** Centre the main window in `work` at `size`, shrinking it to fit if needed, and restore it. */
	center(work: WorkArea, size: { w: number; h: number } = this.main) {
		this.main = { ...this.main, w: size.w, h: size.h };
		this.place(work);
		this.maximized = false;
	}

	reset(work: WorkArea) {
		this.extras = {};
		this.minimized = false;
		this.center(work, SIZE_PRESETS[1]);
		this.save();
	}

	save() {
		try {
			localStorage.setItem(
				KEY,
				JSON.stringify({
					main: $state.snapshot(this.main),
					maximized: this.maximized,
					extras: $state.snapshot(this.extras),
				}),
			);
		} catch {
			// Storage unavailable: positions last for this visit only.
		}
	}
}

export const windows = new DesktopWindows();
