import { readSetting, writeSetting } from "$lib/settings.svelte";
import { DOCKED_BAR } from "$components/page/page-look";

/**
 * The title bar's height, from Standard up to twice it (refresh S41a).
 *
 * Only the number is stored. The named sizes are derived from it, so a
 * height set with Fine-tune that matches none of them simply selects none.
 */
export const TITLEBAR_RANGE = { min: 36, max: 72 } as const;

export type TitlebarSize = "standard" | "large" | "extraLarge";

/** The named heights, px. 48 and 60 are proposals, judged at the first tryout. */
export const TITLEBAR_SIZES: Record<TitlebarSize, number> = {
  standard: 36,
  large: 48,
  extraLarge: 60,
};

/**
 * `always`  — the bar is drawn over every page, at rest and scrolled.
 * `dynamic` — at rest the page shows through it; the bar appears once the
 *             page's toolbar sticks (refresh S42a).
 */
export type BarPresence = "always" | "dynamic";

/**
 * `bar`   — the page's toolbar docks into the bar's row as the list scrolls.
 * `below` — it sticks under the bar instead.
 */
export type WhenScrolling = "bar" | "below";

const PRESENCES: BarPresence[] = ["always", "dynamic"];
const WHEN_SCROLLING: WhenScrolling[] = ["bar", "below"];

class TitlebarStore {
  /** The user's height, px, in `TITLEBAR_RANGE`. */
  userHeight = $state<number>(TITLEBAR_SIZES.standard);
  presence = $state<BarPresence>("always");
  whenScrolling = $state<WhenScrolling>("bar");

  /**
   * What a toolbar docked at the bar's right end keeps clear, px from the
   * window's right edge: the window controls, the only buttons at the bar's
   * right end since the downloads button went. Measured by the bar.
   */
  buttonsEnd = $state(0);

  /**
   * Where the open page lies under the bar, px from the window's left and
   * right edges: the sidebar's width and what a docked right panel takes.
   * Measured by the layout; the strip drags the window outside it.
   */
  pageLeft = $state(0);
  pageRight = $state(0);

  /**
   * The bar as drawn, px.
   *
   * With the toolbar in the bar, the bar grows to fit it when the user's
   * height is smaller (refresh S41a). It follows the settings, never the
   * scroll position or the open view, so nothing moves while scrolling and
   * every page has the same bar.
   */
  get height(): number {
    const floor = this.whenScrolling === "bar" ? DOCKED_BAR : 0;
    return Math.min(Math.max(this.userHeight, floor), TITLEBAR_RANGE.max);
  }

  /** True when the docked toolbar, not the user's height, decides the bar. */
  get grown(): boolean {
    return this.height > this.userHeight;
  }

  /** The named size the stored height is, or null for a custom one. */
  get size(): TitlebarSize | null {
    const named = (Object.keys(TITLEBAR_SIZES) as TitlebarSize[]).find(
      (size) => TITLEBAR_SIZES[size] === this.userHeight,
    );
    return named ?? null;
  }

  async restore() {
    const [height, presence, whenScrolling] = await Promise.all([
      readSetting<number>("titlebarHeight", TITLEBAR_SIZES.standard),
      readSetting<BarPresence>("titlebarPresence", "always"),
      readSetting<WhenScrolling>("titlebarWhenScrolling", "bar"),
    ]);

    // Validated rather than trusted: this file is on disk and editable, and a
    // bar of 0 or 4000px is a window that cannot be dragged or cannot be used.
    this.userHeight = Number.isFinite(height) ? clamp(height) : TITLEBAR_SIZES.standard;
    this.presence = PRESENCES.includes(presence) ? presence : "always";
    this.whenScrolling = WHEN_SCROLLING.includes(whenScrolling) ? whenScrolling : "bar";
  }

  /** Live while a slider drags, so the bar follows the thumb. */
  previewHeight(height: number) {
    this.userHeight = clamp(height);
  }

  /** The height as a decision: applied and written down. */
  commitHeight(height: number) {
    this.userHeight = clamp(height);
    void writeSetting("titlebarHeight", this.userHeight);
  }

  setSize(size: TitlebarSize) {
    this.commitHeight(TITLEBAR_SIZES[size]);
  }

  setPresence(presence: BarPresence) {
    this.presence = presence;
    void writeSetting("titlebarPresence", presence);
  }

  setWhenScrolling(whenScrolling: WhenScrolling) {
    this.whenScrolling = whenScrolling;
    void writeSetting("titlebarWhenScrolling", whenScrolling);
  }
}

function clamp(height: number) {
  return Math.min(Math.max(Math.round(height), TITLEBAR_RANGE.min), TITLEBAR_RANGE.max);
}

export const titlebar = new TitlebarStore();
