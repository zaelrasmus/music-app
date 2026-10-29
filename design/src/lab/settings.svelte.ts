import type { Stage, Theme } from "./types";

/**
 * Lab-wide settings, persisted to localStorage and applied to <html>
 * (`data-theme`, `data-stage`).
 *
 * Stage on load: the URL wins (`?stage=desktop|phone|bare`, then `?bare`);
 * then the last explicit choice; on a first visit a viewport narrower than
 * 600px (a real phone) starts in `bare`, anything wider in `desktop`. Only an
 * explicit choice is saved, so the URL and the automatic picks never stick.
 */

const KEY = "design-lab:settings";
const STAGES: readonly Stage[] = ["desktop", "phone", "bare"];
const THEMES: readonly Theme[] = ["dark", "light"];

type Saved = { stage?: Stage; theme?: Theme; toolbarOpen?: boolean };

function read(): Saved {
	try {
		const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
		if (typeof raw !== "object" || raw === null) return {};
		const saved = raw as Record<string, unknown>;
		return {
			stage: STAGES.includes(saved.stage as Stage) ? (saved.stage as Stage) : undefined,
			theme: THEMES.includes(saved.theme as Theme) ? (saved.theme as Theme) : undefined,
			toolbarOpen: typeof saved.toolbarOpen === "boolean" ? saved.toolbarOpen : undefined,
		};
	} catch {
		return {};
	}
}

function initialStage(saved: Saved): Stage {
	const params = new URLSearchParams(location.search);
	const fromUrl = params.get("stage") as Stage | null;
	if (fromUrl && STAGES.includes(fromUrl)) return fromUrl;
	if (params.has("bare")) return "bare";
	if (saved.stage) return saved.stage;
	return innerWidth < 600 ? "bare" : "desktop";
}

class LabSettings {
	#saved: Saved = read();
	#stage = $state<Stage>(initialStage(this.#saved));
	#theme = $state<Theme>(this.#saved.theme ?? "dark");
	/** `?panel=0` hides the panel for one visit (screenshots) without saving it. */
	#toolbarOpen = $state<boolean>(
		new URLSearchParams(location.search).get("panel") === "0"
			? false
			: (this.#saved.toolbarOpen ?? this.#stage !== "bare"),
	);

	get stage(): Stage {
		return this.#stage;
	}

	/** An explicit choice: saved, and drops a URL stage (`?stage`, `?bare`) that would contradict it. */
	set stage(value: Stage) {
		this.#stage = value;
		this.#save({ stage: value });
		const url = new URL(location.href);
		const stale = [
			url.searchParams.has("stage") && url.searchParams.get("stage") !== value ? "stage" : null,
			value !== "bare" && url.searchParams.has("bare") ? "bare" : null,
		].filter((name) => name !== null);
		if (stale.length) {
			for (const name of stale) url.searchParams.delete(name);
			history.replaceState(history.state, "", url);
		}
	}

	get theme(): Theme {
		return this.#theme;
	}

	set theme(value: Theme) {
		this.#theme = value;
		this.#save({ theme: value });
	}

	get toolbarOpen(): boolean {
		return this.#toolbarOpen;
	}

	set toolbarOpen(value: boolean) {
		this.#toolbarOpen = value;
		this.#save({ toolbarOpen: value });
	}

	#save(patch: Saved) {
		this.#saved = { ...this.#saved, ...patch };
		try {
			localStorage.setItem(KEY, JSON.stringify(this.#saved));
		} catch {
			// Private mode or storage full: the setting still applies for this visit.
		}
	}
}

export const settings = new LabSettings();

/**
 * Reflect the settings on <html>. Call once during the root component's
 * initialisation (it registers an effect).
 */
export function applyLabSettings() {
	$effect(() => {
		const html = document.documentElement;
		html.dataset.theme = settings.theme;
		html.dataset.stage = settings.stage;
		// The browser UI on a phone follows the design's background.
		const background = getComputedStyle(html).getPropertyValue("--background").trim();
		const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]');
		if (meta && background) meta.content = background;
	});
}
