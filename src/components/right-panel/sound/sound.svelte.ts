import { useRhythmFeed } from "$components/player-bar/rhythm-feed.svelte";
import { adaptive } from "$lib/adaptive.svelte";
import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
import { onFrame } from "$lib/fullscreen/motion.svelte";
import type { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";
import { rightPanel } from "$lib/right-panel.svelte";

/**
 * What the Sound tab's pieces share, ported from the lab's `sound.svelte.ts`:
 * the feed, and one frame loop that only draws while someone can see it.
 *
 * Mono (Sound colour, a constant, refresh S23a): the lab's Cover palette
 * does not ship here. Adaptive colour's Accents take its place: the EQ
 * curve, the spectrum and the meters' lit segments draw in `--adaptive`.
 */

/**
 * Whether a mounted Sound piece can be seen: the Sound tab shows in an open
 * panel (a closed one stays mounted, inert), the window is visible and
 * fullscreen does not cover it.
 */
export function soundOnScreen(): boolean {
  return rightPanel.showing("sound") && !document.hidden && !fullscreen.open;
}

/**
 * The window's one visualizer session (`visualizerHub`), held only while the
 * Sound tab shows and the music plays, with the player bar's rhythm rules
 * (window visible, fullscreen closed). A pause or a hidden tab releases it;
 * the frames go stale and the pieces settle on their own ballistics.
 *
 * Call during component initialisation; unmounting releases it.
 */
export function useSoundFeed(): VisualizerFeed {
  return useRhythmFeed(() => rightPanel.showing("sound"));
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
 * The theme's two greys, read on the element each time, so the light theme
 * gets dark marks with no theme table here (as the player bar's rhythm
 * backdrop does).
 */
export function soundInk(el: Element): { foreground: string; muted: string } {
  const style = getComputedStyle(el);
  return {
    foreground: style.getPropertyValue("--foreground").trim() || "white",
    muted: style.getPropertyValue("--muted-foreground").trim() || "gray",
  };
}

/**
 * The adaptive colour as computed on the element (it crossfades on a song
 * change) while Accents apply; null otherwise, and the pieces draw in Mono.
 */
export function soundAccent(el: Element): string | null {
  return (adaptive.accents && getComputedStyle(el).getPropertyValue("--adaptive").trim()) || null;
}
