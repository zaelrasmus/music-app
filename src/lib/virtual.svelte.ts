import {
  Virtualizer,
  elementScroll,
  observeElementOffset,
  observeElementRect,
  type VirtualItem,
} from "@tanstack/svelte-virtual";
import { untrack } from "svelte";

export type { VirtualItem };

/**
 * Row virtualisation, driven by runes.
 *
 * ## Why not `createVirtualizer`
 *
 * `@tanstack/svelte-virtual` ships a Svelte adapter, and it is not the right
 * fit here. It exposes the virtualizer as a Svelte *store*, which was the only
 * option when it was written — its own devDependency is Svelte 4. Consuming it
 * from a runes component means `$virtualizer` auto-subscription, and updating
 * its options as a list grows means an `$effect` that both reads the store and
 * calls `setOptions` on it. `setOptions` fires `onChange`, `onChange` writes
 * the store, and the effect that read the store runs again: a loop that has to
 * be broken by hand with untracked reads.
 *
 * The adapter is a thin wrapper over `@tanstack/virtual-core` — which the same
 * package re-exports in full — so this takes the core directly and holds the
 * instance in a plain closure variable that nothing tracks. The only reactive
 * values are the two the template actually needs.
 *
 * `_didMount` and `_willUpdate` are underscore-prefixed but are the core's
 * intended integration points: the official adapter calls exactly these, and
 * they are what every framework adapter is built on.
 */
export type RowVirtualizer = {
  /** The rows to render right now, with their offsets. */
  readonly items: VirtualItem[];
  /** The height the spacer must have for the scrollbar to be honest. */
  readonly totalSize: number;
  /**
   * The `scrollMargin` the published `items` were laid out with.
   *
   * Their `start` counts from the scroll element's top, so a row is placed
   * inside the list at `start - scrollMargin`. Published with the items rather
   * than read from the caller, so the two never disagree for a frame.
   */
  readonly scrollMargin: number;
  /**
   * Whether the list is being scrolled right now.
   *
   * Goes false 150ms after the last scroll event. Exposed because hover
   * effects have to be told to stop animating while rows are flying past --
   * see the note on `data-scrolling` in `virtual-list.svelte`.
   */
  readonly scrolling: boolean;
  /**
   * Attach to each rendered row to measure its real height.
   *
   * Rows here are not a fixed height — a search result's title wraps to two
   * lines when it is long — and an estimate that is wrong by a few pixels per
   * row compounds into a scrollbar that lies by a screenful over a thousand
   * tracks.
   */
  measure: (node: HTMLElement) => void;
  scrollToIndex: (index: number, options?: { align?: "start" | "center" | "end" | "auto" }) => void;
  /**
   * Back to the first row.
   *
   * Not to 0: the list is not always the first thing in its scroller. A page's
   * head sits above it in the same one, and scrolling to 0 would bring the
   * title back down and un-dock the toolbar on every keystroke in a filter
   * typed into that toolbar. So the target is where the first row shows right
   * under whatever the scroller keeps clear at its top (`scrollMargin` less
   * the element's `scroll-padding-top`, the pinned toolbar's end), and never
   * further down than the list already is: a list not scrolled past its head
   * does not move at all. A scroller holding only the list has both at 0.
   *
   * Through the virtualizer rather than by assigning `scrollTop`, because it
   * keeps bookkeeping the raw property would leave stale: the offset it
   * *intended* to land on, and `scrollAdjustments` — the running correction
   * built up from rows measuring taller than their estimate. Left behind, that
   * correction is re-applied by the next row that measures and quietly scrolls
   * the list away from the top again.
   */
  scrollToTop: () => void;
};

export function virtualRows(config: {
  /** How many rows there are. Read reactively. */
  count: () => number;
  /** The scrolling element. Read reactively — it is bound after init. */
  scrollElement: () => HTMLElement | null | undefined;
  /**
   * A row's height before it has been measured.
   *
   * A number when every row is the same shape. A function when one list holds
   * several — the queue panel puts headings, tracks and notes in a single
   * list, and a heading estimated as a track leaves the scrollbar noticeably
   * wrong until enough of it has been measured.
   */
  estimateSize: number | ((index: number) => number);
  /**
   * A stable identity for the row at `index`.
   *
   * Worth supplying whenever rows differ in height and the list can shift.
   * Measured heights are cached against whatever identifies a row, and by
   * default that is its position — so when the queue pops a track and
   * everything moves up one, the height measured for a heading gets applied
   * to the track that took its place, and the list jumps.
   */
  getItemKey?: (index: number) => string | number;
  /**
   * The list's offset inside the scroll element, px. Read reactively.
   *
   * Everything in the scroller above the list: a page's head, a selection
   * bar. The virtualizer reads its scroll offset against row positions, so
   * without this it counts the rows as starting at the scroller's top and
   * renders the wrong window of them by the head's height.
   */
  scrollMargin?: () => number;
  /**
   * Rows kept mounted beyond the viewport.
   *
   * Enough that a flick of the wheel lands on rendered rows rather than on
   * blanks, and small enough that the DOM stays short.
   */
  overscan?: number;
}): RowVirtualizer {
  let items = $state<VirtualItem[]>([]);
  let totalSize = $state(0);
  let scrollMargin = $state(0);
  let scrolling = $state(false);

  // Deliberately not `$state`: nothing renders the instance, and making it
  // reactive is what creates the feedback loop described above.
  let instance: Virtualizer<HTMLElement, HTMLElement> | null = null;

  const publish = (virtualizer: Virtualizer<HTMLElement, HTMLElement>) => {
    items = virtualizer.getVirtualItems();
    totalSize = virtualizer.getTotalSize();
    scrollMargin = virtualizer.options.scrollMargin;
    // The core already notifies on this changing -- it is one of the three
    // things its `maybeNotify` watches -- so reading it here costs nothing.
    scrolling = virtualizer.isScrolling;
  };

  $effect(() => {
    const element = config.scrollElement();
    if (!element) return;

    const virtualizer = new Virtualizer<HTMLElement, HTMLElement>({
      // Untracked, or this effect depends on the row count and the teardown
      // below runs on every list change -- discarding every measured height
      // and resetting the scroll position, which is the exact outcome the
      // second effect exists to avoid. The count is kept current there.
      count: untrack(config.count),
      // Untracked for the same reason: the head above the list changes
      // height, and that must not cost the measured rows either.
      scrollMargin: untrack(() => config.scrollMargin?.() ?? 0),
      getScrollElement: () => element,
      // Seeded from the element, because the core does not do it itself: its
      // offset observer only registers listeners, so a virtualizer built onto
      // an element that is *already* scrolled believes it is at the top until
      // something scrolls. It then renders the first rows while the viewport
      // is showing the middle of the list -- which looks like an empty list.
      //
      // Reached whenever a list is unmounted and remounted under a scroller
      // that keeps its position: switching a view away and back, or a filter
      // that empties the list and then fills it again.
      initialOffset: () => element.scrollTop,
      estimateSize: (index) =>
        typeof config.estimateSize === "function"
          ? config.estimateSize(index)
          : config.estimateSize,
      overscan: config.overscan ?? 6,
      ...(config.getItemKey ? { getItemKey: config.getItemKey } : {}),
      observeElementRect,
      observeElementOffset,
      scrollToFn: elementScroll,
      onChange: (virtualizer) => publish(virtualizer),
    });

    instance = virtualizer;
    const unmount = virtualizer._didMount();
    virtualizer._willUpdate();
    publish(virtualizer);

    return () => {
      unmount();
      instance = null;
    };
  });

  // Kept separate from the effect above so a list growing, or the head above
  // it changing height, does not tear down and rebuild the virtualizer — which
  // would lose every measured row height and reset the scroll position.
  $effect(() => {
    const count = config.count();
    const margin = config.scrollMargin?.() ?? 0;
    const virtualizer = instance;
    if (!virtualizer) return;

    virtualizer.setOptions({ ...virtualizer.options, count, scrollMargin: margin });
    virtualizer._willUpdate();
    publish(virtualizer);
  });

  return {
    get items() {
      return items;
    },
    get totalSize() {
      return totalSize;
    },
    get scrollMargin() {
      return scrollMargin;
    },
    get scrolling() {
      return scrolling;
    },
    measure: (node: HTMLElement) => instance?.measureElement(node),
    scrollToIndex: (index, options) => instance?.scrollToIndex(index, options),
    scrollToTop: () => {
      const virtualizer = instance;
      const element = virtualizer?.scrollElement;
      if (!virtualizer || !element) return;

      // `auto` and anything unparsable is no padding.
      const clear = parseFloat(getComputedStyle(element).scrollPaddingTop) || 0;
      const top = Math.max(0, virtualizer.options.scrollMargin - clear);
      virtualizer.scrollToOffset(Math.min(element.scrollTop, top));
    },
  };
}

/**
 * A track row's height before it is measured, in pixels.
 *
 * One number shared by every list that shows tracks, because they all render
 * the same row: 40px of artwork inside 12px of padding, plus a hairline. Each
 * rendered row still reports its real height — a title that wraps to two lines
 * is taller — so this only has to be close, and only matters for the rows
 * nobody has scrolled to yet.
 */
export const ROW_HEIGHT = 64;

/**
 * A search result row's height before it is measured, in pixels.
 *
 * Taller than a library row: the artwork is a 16:9 thumbnail rather than a
 * square, and the title is shown in full rather than truncated, because the
 * tail of an upload's name is often the only thing separating an edit from the
 * original.
 */
export const SEARCH_ROW_HEIGHT = 88;
