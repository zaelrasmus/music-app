/**
 * The fullscreen player's state: whether it is open and which mode it shows.
 *
 * The mode survives a restart (localStorage, like a view preference: the one
 * you left in is the one you come back to). Being open does not -- launching
 * the app straight into a screen that hides the library would read as the
 * library being gone.
 */

export type FullscreenMode = "lyrics" | "queue" | "visualizer";

export const MODES: readonly FullscreenMode[] = ["lyrics", "queue", "visualizer"];

export const MODE_LABELS: Record<FullscreenMode, string> = {
  lyrics: "Lyrics",
  queue: "Queue",
  visualizer: "Visualizer",
};

const KEY = "music-app:fullscreen-mode";

function savedMode(): FullscreenMode {
  try {
    const saved = localStorage.getItem(KEY) as FullscreenMode | null;
    return saved && MODES.includes(saved) ? saved : "lyrics";
  } catch {
    return "lyrics";
  }
}

class FullscreenStore {
  open = $state(false);
  #mode = $state<FullscreenMode>(savedMode());

  /**
   * Keyboard events the fullscreen player already acted on.
   *
   * Both it and the layout listen on the window, in an order neither
   * controls. Without this, the Escape that leaves fullscreen would reach the
   * layout a moment later and close the lyrics panel behind it as well.
   */
  #handled = new WeakSet<Event>();

  get mode(): FullscreenMode {
    return this.#mode;
  }

  set mode(value: FullscreenMode) {
    this.#mode = value;
    try {
      localStorage.setItem(KEY, value);
    } catch {
      // Storage refused: the choice still holds for this session.
    }
  }

  /** Opens, optionally in `mode`. */
  enter(mode?: FullscreenMode) {
    if (mode) this.mode = mode;
    this.open = true;
  }

  exit() {
    this.open = false;
  }

  toggle() {
    if (this.open) this.exit();
    else this.enter();
  }

  /** Marks a key event as the fullscreen player's. */
  claim(event: Event) {
    this.#handled.add(event);
  }

  /** Whether the fullscreen player acted on this key event. */
  claimed(event: Event): boolean {
    return this.#handled.has(event);
  }
}

export const fullscreen = new FullscreenStore();
