import { VisualizerFeed } from "$lib/fullscreen/visualizer-feed";

/**
 * The one visualizer feed every view in the window shares.
 *
 * The core runs one visualizer session per window: a second start replaces
 * the first listener, and any stop ends the session whoever started it. So
 * the views that draw the music (the fullscreen visualizer, the player bar's
 * rhythm, the sidebar's row spectrum) never start or stop the core
 * themselves. They subscribe here; the first subscriber starts the one
 * session, the last one to leave stops it, and in between every subscriber
 * samples the same latest frame from the same `VisualizerFeed`, each at its
 * own rate and with its own smoothing.
 *
 * Nothing is analysed while nobody subscribes. A subscriber that leaves and
 * one that arrives in the same moment may stop and restart the session; the
 * feed's own chain keeps that in order, and the views read silence for the
 * frame or two in between.
 */
class VisualizerHub {
  /** The shared feed: sample it, never start or stop it. */
  readonly feed = new VisualizerFeed();
  #subscribers = 0;

  /** Starts the session if this is the first subscriber. Returns the release; calling it twice releases once. */
  subscribe(): () => void {
    if (this.#subscribers++ === 0) this.feed.start();
    let released = false;
    return () => {
      if (released) return;
      released = true;
      if (--this.#subscribers === 0) this.feed.stop();
    };
  }
}

export const visualizerHub = new VisualizerHub();

/**
 * Subscribes for as long as `wanted()` is true and the calling component
 * lives; unmounting releases, whatever else is open. Returns the shared feed.
 *
 * Call during component initialisation.
 */
export function useVisualizer(wanted: () => boolean): VisualizerFeed {
  $effect(() => {
    if (!wanted()) return;
    return visualizerHub.subscribe();
  });
  return visualizerHub.feed;
}
