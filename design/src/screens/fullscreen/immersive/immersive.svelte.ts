import { SvelteSet } from "svelte/reactivity";
import { formatTime, formatTotal } from "../../../data/format";

/**
 * Direction 02 "Immersive": state local to this direction. The scene the
 * visualizer draws persists (`design-lab:fullscreen-immersive`); `?scene=`
 * picks one for a single visit (screenshots). Likes are local, as the brief
 * asks: the fake library has no like state.
 */

export type Scene = "aurora" | "nebula" | "pulse";

export const SCENES: readonly Scene[] = ["aurora", "nebula", "pulse"];

export const SCENE_LABELS: Record<Scene, string> = {
	aurora: "Aurora",
	nebula: "Nebula",
	pulse: "Pulse",
};

const KEY = "design-lab:fullscreen-immersive";

function savedScene(): Scene {
	const fromUrl = new URLSearchParams(location.search).get("scene") as Scene | null;
	if (fromUrl && SCENES.includes(fromUrl)) return fromUrl;
	try {
		const raw = JSON.parse(localStorage.getItem(KEY) ?? "{}") as { scene?: unknown };
		if (SCENES.includes(raw.scene as Scene)) return raw.scene as Scene;
	} catch {
		// Unreadable: fall back to the default.
	}
	return "aurora";
}

class Immersive {
	#scene = $state<Scene>(savedScene());
	/** Track ids liked in this session. */
	readonly liked = new SvelteSet<number>();

	get scene(): Scene {
		return this.#scene;
	}

	set scene(value: Scene) {
		this.#scene = value;
		try {
			localStorage.setItem(KEY, JSON.stringify({ scene: value }));
		} catch {
			// Private mode: the choice still applies for this visit.
		}
	}

	toggleLike(id: number) {
		if (this.liked.has(id)) this.liked.delete(id);
		else this.liked.add(id);
	}
}

export const immersive = new Immersive();

/** "in 3:12" under an hour, "in 1 hr 4 min" beyond: when a queued track starts. */
export function startsIn(secs: number): string {
	if (secs < 3600) return `in ${formatTime(secs)}`;
	return `in ${formatTotal(secs)}`;
}

/** Glass surface shared by the dock and the floating pills. */
export const glass =
	"border border-border bg-background/55 shadow-[0_18px_60px_-12px_rgb(0_0_0/0.7),inset_0_1px_0_rgb(255_255_255/0.06)] backdrop-blur-2xl backdrop-saturate-150";
