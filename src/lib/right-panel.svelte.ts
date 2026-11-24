import { readSetting, writeSetting } from "$lib/settings.svelte";
import { titlebar } from "$lib/titlebar.svelte";

/**
 * The right panel: one panel beside the open view with icon tabs (refresh
 * S7, S10), ported from the lab's `right-panel.svelte.ts`. It replaces the
 * queue panel and the lyrics overlay; Details is the playing track (port
 * L17); Sound is always a tab of its own, the equalizer's home (port T19).
 *
 * Remembered (port S10): whether it is open, its tab and its width.
 * Settings → Appearance → Right panel: where its tabs sit (`tabsPlace`) and
 * what lies behind the Lyrics tab (`lyricsBackdrop`).
 * Constants: Hybrid behaviour with a 600px minimum content width (S7), no
 * cover tint on Queue (S15).
 */

export const TABS = ["queue", "lyrics", "details", "sound"] as const;
export type PanelTab = (typeof TABS)[number];

export const TAB_LABELS: Record<PanelTab, string> = {
  queue: "Queue",
  lyrics: "Lyrics",
  details: "Details",
  sound: "Sound",
};

/**
 * Where the docked panel's tabs sit (refresh S41d; floating is always a card):
 * `bar`   — "In the title bar": a region of the window that runs up under
 *           the bar, its tabs in the bar's row, flush right and full height
 *           like the sidebar on the left, set apart by a 3% tone only.
 * `below` — "Below it": a card under the bar, inset `CARD_GAP`, rounded, on a
 *           4% lift.
 */
export type TabsPlace = "bar" | "below";

const TABS_PLACES: TabsPlace[] = ["bar", "below"];

/**
 * What lies behind the Lyrics tab (refresh S11, S17), the one place in the
 * panel where colour means something:
 * `spotlight` — no colour: a soft band of light on the sung line.
 * `mono`      — the cover blurred, in greyscale: texture, no colour.
 * `cover`     — the cover blurred, in its colours (the old lyrics screen's).
 * `plain`     — nothing behind the words.
 */
export type LyricsBackdrop = "spotlight" | "mono" | "cover" | "plain";

const LYRICS_BACKDROPS: LyricsBackdrop[] = ["spotlight", "mono", "cover", "plain"];

/** The Queue tab's two ends of one timeline: what comes next, what already played (refresh S9). */
export type QueueView = "next" | "history";

/**
 * The width range, px. 280 is the floor; with the tabs in the title bar a
 * docked panel's floor is what the bar's row needs (`minWidth`), so the tabs
 * never drop under the bar in the normal case. The user's report: "when its
 * smaller the icons stays under the bar".
 */
export const MIN_WIDTH = 280;
export const MAX_WIDTH = 480;
export const DEFAULT_WIDTH = 320;

/** A tab's icon and the gap between tabs in a raised header, px. */
export const TAB_ICON = 16;
export const RAISED_TAB_GAP = 2;
/** A tab's side padding: 7px when there is room, never under 3px. */
export const TAB_PAD = 7;
export const TAB_PAD_MIN = 3;
/** The close button and the gap before it, px: in a row of its own only (not in the bar's row). */
export const CLOSE_ROOM = 28 + 8;
/** Air between a raised header and the bar's buttons, px. */
export const RESERVE_AIR = 4;

/**
 * A raised header's row in the bar, less the reserve: the 8px start and
 * every tab as an icon at `padding`, 102px for four tabs at the narrowest
 * padding. No close button there, as in the design lab: next to the
 * window's own close it was a misclick waiting to happen (user: "the close
 * button for the right panel its neccesary to be there in terms UX?", then
 * "i want to remove it like in the lab"). The player bar's Queue and Lyrics
 * buttons (Ctrl+Q, Ctrl+L) close the panel as they open it.
 */
export function barRowRoom(padding: number) {
  return 8 + TABS.length * (TAB_ICON + 2 * padding) + (TABS.length - 1) * RAISED_TAB_GAP;
}

/** Hybrid (S7): docked while the content keeps this much width, floating over it otherwise. */
export const MIN_CONTENT = 600;

/** A card's distance from the window's edges and, docked, from the open view, px. */
export const CARD_GAP = 8;
/** A card's header, px: its tab row is centred in it (the page's pinned toolbar lines up with it, S42d). */
export const CARD_HEADER = 44;

/** Open and close, ms; reduced motion fades for 100 ms instead. Tuning, not a preference. */
export const DURATION = 220;

class RightPanelStore {
  open = $state(false);
  tab = $state<PanelTab>("queue");
  width = $state(DEFAULT_WIDTH);
  tabsPlace = $state<TabsPlace>("bar");
  lyricsBackdrop = $state<LyricsBackdrop>("spotlight");

  /** True while the edge is dragged: the width follows the pointer without a transition. */
  resizing = $state(false);

  /** Whether the panel lies over the view right now; set by the panel, which measures it. */
  floatingNow = $state(false);

  /** Whether the panel runs up under the title bar right now; set by the panel, read by the bar. */
  raisedNow = $state(false);

  /** Kept across tab switches; not remembered, so a restart opens on Up next. */
  queueView = $state<QueueView>("next");

  async restore() {
    const [open, tab, width, tabsPlace, lyricsBackdrop] = await Promise.all([
      readSetting<boolean>("rightPanelOpen", false),
      readSetting<PanelTab>("rightPanelTab", "queue"),
      readSetting<number>("rightPanelWidth", DEFAULT_WIDTH),
      readSetting<TabsPlace>("rightPanelTabs", "bar"),
      readSetting<LyricsBackdrop>("rightPanelLyricsBg", "spotlight"),
    ]);

    // Validated rather than trusted: this file is on disk and editable, and a
    // tab that no longer exists is a panel that opens on nothing.
    this.open = open === true;
    this.tab = TABS.includes(tab) ? tab : "queue";
    this.width = clamp(Number.isFinite(width) ? width : DEFAULT_WIDTH);
    this.tabsPlace = TABS_PLACES.includes(tabsPlace) ? tabsPlace : "bar";
    this.lyricsBackdrop = LYRICS_BACKDROPS.includes(lyricsBackdrop) ? lyricsBackdrop : "spotlight";
  }

  setOpen(open: boolean) {
    this.open = open;
    void writeSetting("rightPanelOpen", open);
  }

  setTab(tab: PanelTab) {
    this.tab = tab;
    void writeSetting("rightPanelTab", tab);
  }

  setTabsPlace(place: TabsPlace) {
    this.tabsPlace = place;
    void writeSetting("rightPanelTabs", place);
  }

  setLyricsBackdrop(backdrop: LyricsBackdrop) {
    this.lyricsBackdrop = backdrop;
    void writeSetting("rightPanelLyricsBg", backdrop);
  }

  /** Open on `tab`, whatever shows now. */
  show(tab: PanelTab) {
    this.setTab(tab);
    this.setOpen(true);
  }

  /** True when `tab` is the one on screen; for `aria-pressed` on the buttons that open it. */
  showing(tab: PanelTab): boolean {
    return this.open && this.tab === tab;
  }

  /** A tab's own key or button: open on it, or close the panel when it already shows. */
  toggle(tab: PanelTab) {
    if (this.showing(tab)) {
      this.setOpen(false);
      return;
    }
    this.show(tab);
  }

  /** A one-shot request for the Queue tab's sleep timer footer (`takeSleepRequest`). */
  #sleepRequest = $state(0);
  #sleepTaken = 0;

  /**
   * The player bar's sleep status: open the Queue tab with the timer's
   * choices unfolded. The timer is the tab's fixed footer (refresh S28a), so
   * there is nothing to scroll to. Never a toggle: it is a status you check,
   * so a second click must not hide it.
   */
  focusSleepTimer() {
    this.setTab("queue");
    this.setOpen(true);
    this.#sleepRequest += 1;
  }

  /**
   * True once per `focusSleepTimer()` call. Reactive: read in an effect, the
   * footer reruns when a new request comes while it is already mounted.
   */
  takeSleepRequest(): boolean {
    if (this.#sleepRequest === this.#sleepTaken) return false;
    this.#sleepTaken = this.#sleepRequest;
    return true;
  }

  /** What a raised header leaves free on its right: the window controls, and a little air. */
  get reserve(): number {
    return titlebar.buttonsEnd + RESERVE_AIR;
  }

  /**
   * The docked panel's floor. With the tabs in the bar: what the bar's row
   * needs for every tab as an icon, measured from the live window buttons,
   * so it still fits if they change size. With the downloads button gone
   * ("i was thinking in delete the download button completely") that is
   * 132px of buttons and 4 of air: 238px for four tabs (no close button in that row), so this normally
   * resolves to `MIN_WIDTH` and only matters for wider buttons. Never past
   * `MAX_WIDTH`; were the buttons ever that wide, the tabs drop to a row
   * under the bar instead. Below it: `MIN_WIDTH`. Floating ignores it: a
   * floating panel is always a card.
   */
  get minWidth(): number {
    if (this.tabsPlace !== "bar") return MIN_WIDTH;
    return Math.min(Math.max(MIN_WIDTH, Math.ceil(this.reserve + barRowRoom(TAB_PAD_MIN))), MAX_WIDTH);
  }

  /**
   * The width a docked panel takes: the stored one, raised to `minWidth`.
   * The stored width is not rewritten, so switching Tabs to "Below it" goes
   * back to a narrower one; the next resize stores what shows.
   */
  get dockedWidth(): number {
    return Math.max(this.width, this.minWidth);
  }

  /** The space a docked panel leaves on each side: a card's gap, or none. */
  get gap(): number {
    return this.tabsPlace === "below" ? CARD_GAP : 0;
  }

  /**
   * Hybrid's rule, given the width the open view and a docked panel share.
   * The panel's width counts whether it is open or not, so opening it never
   * flips the decision halfway through its own animation.
   */
  floats(available: number): boolean {
    return available - this.dockedWidth - 2 * this.gap < MIN_CONTENT;
  }

  /** Live during a drag: clamped (docked, to `minWidth`), and not yet a decision. */
  drag(width: number) {
    this.width = clamp(width, this.floatingNow ? MIN_WIDTH : this.minWidth);
  }

  /** The drag ended, or a key moved the edge. */
  commit() {
    this.resizing = false;
    void writeSetting("rightPanelWidth", this.width);
  }

  resetWidth() {
    this.width = DEFAULT_WIDTH;
    void writeSetting("rightPanelWidth", this.width);
  }
}

function clamp(width: number, min = MIN_WIDTH) {
  return Math.min(Math.max(Math.round(width), min), MAX_WIDTH);
}

export const rightPanel = new RightPanelStore();
