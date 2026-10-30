import type { LyricKind } from "../../../data/lyrics";
import { player } from "../../../data/player.svelte";
import { fullscreen } from "../fullscreen.svelte";

/**
 * Screenshot aids for this direction, applied the first time it is created (the shell has
 * no URL for these states):
 * - `?lyrics=synced|unsynced|instrumental` sets the lab's lyrics override;
 * - `?at=12` seeks to 12 s (e.g. inside the intro's instrumental gap);
 * - `?upnext=0` clears up next (the empty queue).
 * Lab only: the native app has no equivalent.
 */
let applied = false;

export function applyShotParams() {
	if (applied) return;
	applied = true;
	const params = new URLSearchParams(location.search);
	const lyrics = params.get("lyrics") as LyricKind | null;
	if (lyrics === "synced" || lyrics === "unsynced" || lyrics === "instrumental") fullscreen.lyricsState = lyrics;
	const at = Number(params.get("at"));
	if (params.has("at") && Number.isFinite(at)) player.seek(at);
	if (params.get("upnext") === "0") player.clearUpNext();
}
