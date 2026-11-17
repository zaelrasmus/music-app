import { Channel } from "@tauri-apps/api/core";
import { call } from "./ipc";

/**
 * The visualizer feed: what the audio engine is playing, analysed in the core
 * (`music-core` `visualizer.rs`) and streamed to the one window that asked for
 * it while the visualizer is on screen.
 *
 * Not a broadcast event: a `Channel` belongs to the caller, so nothing else in
 * the app pays for frames it does not draw, and closing the view stops the
 * analysis.
 */

/** One analysed frame, about 30 a second. Mirrors the core's `VisualizerFrame`. */
export type VisualizerFrame = {
  /** 64 levels, 0..1, low to high frequency, log-spaced. */
  bins: number[];
  /** Channel levels, 0..1. */
  left: number;
  right: number;
  /** Average of every band, 0..1. */
  energy: number;
  /** Average of the low bands, 0..1. */
  bass: number;
  /** 1 while audio arrives, falling to 0 after a pause. Multiply motion by it. */
  active: number;
  /**
   * 256 samples, -1..1, of the window the bands came from: mono, averaged
   * down to span about 21 ms, starting on a rising zero crossing. All zeros
   * while no audio arrives. For the Sound tab's scope.
   */
  waveform: number[];
};

/**
 * Starts the feed and calls `onFrame` for every frame until `stop` is called.
 * A second start replaces the first: only one view draws at a time.
 */
export async function startVisualizer(onFrame: (frame: VisualizerFrame) => void): Promise<() => Promise<void>> {
  const channel = new Channel<VisualizerFrame>();
  channel.onmessage = onFrame;
  await call("visualizer_start", { onFrame: channel });
  return () => call("visualizer_stop");
}
