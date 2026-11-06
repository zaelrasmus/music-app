import { coverSeed } from "../../../../data/cover";
import { type Palette, paletteFor } from "../../../../data/palette";
import { player } from "../../../../data/player.svelte";
import { onFrame } from "../../../fullscreen/shared/motion.svelte";
import { rightPanel } from "../right-panel.svelte";

/**
 * What the Sound tab's pieces share: one frame loop that only draws while
 * someone can see it, and the colours of the lit parts.
 */

/**
 * Whether a mounted Sound piece can be seen: the panel is open (a closed one
 * stays mounted, inert), the window is visible, and a host of the pieces is
 * the one showing: the Sound tab, or Details with its Sound section open
 * (S24c). The section unmounts the pieces when closed; the check here also
 * covers the close transition, while they are still mounted but going.
 */
export function soundOnScreen(): boolean {
	if (!rightPanel.open || document.hidden) return false;
	return rightPanel.tab === "sound" || (rightPanel.tab === "details" && rightPanel.soundOpen);
}

/**
 * `onFrame`, skipped while `soundOnScreen()` is false. A skipped frame keeps
 * the last picture; the next shown frame catches up, since `dt` is capped at
 * 0.1 s.
 */
export function onSoundFrame(draw: (now: number, dt: number) => void) {
	onFrame((now, dt) => {
		if (!soundOnScreen()) return;
		draw(now, dt);
	});
}

/**
 * The lab's "Sound colour" as a palette: the playing track's in Cover, null
 * in Mono (or with nothing playing). Reactive when read in a `$derived`, so
 * pieces can read it themselves and stay free of props (the meters' two
 * styles are swapped without touching their host).
 */
export function soundCover(): Palette | null {
	return rightPanel.soundColour === "cover" && player.track ? paletteFor(coverSeed(player.track)) : null;
}

/** The canvas colours for one frame: the theme's two greys, or the cover's palette. */
export type SoundInk = {
	/** The lit part's colours, low to high: one grey in Mono, a ramp in Cover. */
	ramp: string[];
	/** Peak caps, and the unlit rest at a low alpha: always the theme's foreground. */
	foreground: string;
};

/**
 * Read from the theme on the element each time it is called, so the light
 * theme gets dark marks with no theme table here (as the player bar's rhythm
 * backdrop does).
 */
export function soundInk(el: Element, cover: Palette | null): SoundInk {
	const style = getComputedStyle(el);
	const foreground = style.getPropertyValue("--foreground").trim() || "white";
	const muted = style.getPropertyValue("--muted-foreground").trim() || "gray";
	return {
		ramp: cover ? [cover.mid, cover.vivid, cover.vivid2] : [muted],
		foreground,
	};
}
