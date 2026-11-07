import { fullscreen } from "$lib/fullscreen/fullscreen.svelte";
import { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";
import { player } from "$lib/player.svelte";

/**
 * The audio feed behind the player bar's rhythm backdrop.
 *
 * The core runs one visualizer session for the whole window: a second start
 * replaces the first listener, and a stop ends the session whoever started
 * it. The fullscreen visualizer has its own feed, so the bar must never stop
 * or start while fullscreen is open -- its stop could land after the
 * visualizer's start and blank it. Instead the bar leaves its session alone
 * while fullscreen is open (the visualizer takes it over, or not), and once
 * fullscreen has closed and its own stop has gone through, starts a fresh
 * one after `SETTLE_MS`.
 *
 * Otherwise the feed runs only while it has something to show: playing, and
 * the window visible. A pause stops it; the frames go stale and the bars
 * settle flat on their own ballistics.
 *
 * Call during component initialisation; the feed lives as long as the
 * component.
 */

/** Long enough for the fullscreen visualizer's stop to reach the core first. */
const SETTLE_MS = 600;

export function useRhythmFeed(): VisualizerFeed {
  const feed = new VisualizerFeed();
  let visible = $state(typeof document === "undefined" || !document.hidden);
  // Not `$state`: what we last asked the core for, read and written only by the effect.
  let running = false;
  /** Fullscreen was open since the last start, so the session may be someone else's or gone. */
  let displaced = false;

  $effect(() => {
    const update = () => (visible = !document.hidden);
    document.addEventListener("visibilitychange", update);
    return () => document.removeEventListener("visibilitychange", update);
  });

  $effect(() => {
    const wanted = player.state === "playing" && visible;
    if (fullscreen.open) {
      displaced = true;
      return;
    }

    if (!wanted) {
      if (running) feed.stop();
      running = false;
      return;
    }
    if (running && !displaced) return;

    const timer = setTimeout(
      () => {
        // Stop first so the feed's own chain never overlaps two sessions.
        if (running) feed.stop();
        feed.start();
        running = true;
        displaced = false;
      },
      displaced ? SETTLE_MS : 0,
    );
    return () => clearTimeout(timer);
  });

  $effect(() => {
    return () => {
      // Never while fullscreen is open: the session may be the visualizer's now.
      if (running && !fullscreen.open) feed.stop();
      running = false;
    };
  });

  return feed;
}
