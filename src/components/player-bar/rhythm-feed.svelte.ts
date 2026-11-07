import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
import type { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";
import { player } from "$lib/player.svelte";
import { useVisualizer } from "$lib/visualizer-hub.svelte";

/**
 * The audio feed behind a rhythm backdrop: the player bar's, and the
 * sidebar's row spectrum.
 *
 * A subscription to the window's one visualizer session (`visualizerHub`),
 * held only while the backdrop has something to show: `shown()`, playing,
 * the window visible and fullscreen closed (fullscreen covers the bar and the
 * sidebar, and its visualizer subscribes on its own). A pause releases it;
 * the frames go stale and the bars settle flat on their own ballistics.
 *
 * Call during component initialisation; unmounting releases the
 * subscription.
 */
export function useRhythmFeed(shown: () => boolean = () => true): VisualizerFeed {
  let visible = $state(typeof document === "undefined" || !document.hidden);

  $effect(() => {
    const update = () => (visible = !document.hidden);
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  });

  return useVisualizer(() => shown() && player.state === "playing" && visible && !fullscreen.open);
}
