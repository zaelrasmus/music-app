import { startVisualizer, type VisualizerFrame } from "$lib/api/visualizer";

/** Bands in a frame. */
export const BINS = 64;

/** Points in a frame's waveform. */
export const WAVEFORM_POINTS = 256;

/** A frame older than this means the feed stopped: draw silence, not a freeze. */
const STALE_MS = 400;

const SILENCE: VisualizerFrame = {
  bins: new Array<number>(BINS).fill(0),
  left: 0,
  right: 0,
  energy: 0,
  bass: 0,
  active: 0,
  waveform: new Array<number>(WAVEFORM_POINTS).fill(0),
};

/** Said once per session: a feed that cannot start is not worth a toast per open. */
let warned = false;

/**
 * The visualizer's view of the audio feed.
 *
 * Views never own one: the window has one core session, so they share the
 * hub's (`$lib/visualizer-hub.svelte`), which starts and stops it.
 *
 * Holds the latest frame the core pushed (about 30 a second); the drawing
 * loop samples it at its own rate and smooths between frames. Anything that
 * goes wrong -- the command not registered, no Tauri at all, frames that stop
 * arriving -- reads as silence, so the bars rest instead of the view failing.
 *
 * # Every start is matched by a stop
 *
 * The core cannot tell when a JS `Channel` is dropped, so a feed nobody
 * stopped keeps analysing until the app quits. Starts and stops therefore run
 * one after another on a chain: a stop always reaches a session that has
 * finished starting, a start never overlaps the session before it, and a
 * start that completes after the view already left is stopped at once.
 */
export class VisualizerFeed {
  #frame: VisualizerFrame | null = null;
  #at = 0;
  #stop: (() => Promise<void>) | null = null;
  /** Bumped by every start and stop, so a start that resolves late knows it was cancelled. */
  #generation = 0;
  #chain: Promise<void> = Promise.resolve();

  /** Starts the feed. Call `stop` before starting again. */
  start() {
    const generation = ++this.#generation;
    this.#frame = null;
    this.#chain = this.#chain.then(async () => {
      if (generation !== this.#generation) return;
      try {
        const stop = await startVisualizer((frame) => {
          if (generation !== this.#generation) return;
          this.#frame = frame;
          this.#at = performance.now();
        });
        if (generation !== this.#generation) {
          // The view left while the command was in flight.
          await stop().catch(() => {});
          return;
        }
        this.#stop = stop;
      } catch (e) {
        if (!warned) {
          warned = true;
          console.debug("visualizer feed unavailable; drawing resting bars", e);
        }
      }
    });
  }

  /** Stops the feed; the bars settle from wherever they were. */
  stop() {
    this.#generation++;
    this.#frame = null;
    this.#chain = this.#chain.then(async () => {
      const stop = this.#stop;
      this.#stop = null;
      if (stop) await stop().catch(() => {});
    });
  }

  /** The latest frame, or silence when there is none or it went stale. */
  sample(now: number): VisualizerFrame {
    const frame = this.#frame;
    if (!frame || now - this.#at > STALE_MS || frame.bins.length === 0) return SILENCE;
    return frame;
  }
}
