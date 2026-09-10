/**
 * When autoplay should get a station ready — and when it must do nothing.
 *
 * A plain module rather than part of `radio.svelte.ts` because this is the half
 * that can be wrong in ways nothing would notice: preparing a station for a
 * queue somebody asked to repeat, or firing the same fetch twice, or quietly
 * never firing at all. Runes cannot be evaluated outside a Svelte build, so a
 * decision living inside the store is one that can only be checked by using the
 * app. Here it is an ordinary function with ordinary inputs.
 *
 * Note what is *not* decided here: when to play. That is not a judgement at
 * all — the coordinator says so, with `player-ended`, and it says it only where
 * a track finished with nothing after it. Deciding it from queue shape instead
 * was the original mistake: it put recommendations into the queue, where they
 * played *before* the rest of a playlist rather than after it.
 */

/** Everything the decision depends on, and nothing else. */
export type QueueShape = {
  /** Whether something is playing at all. */
  hasCurrent: boolean;
  /** Manual queue length. */
  manual: number;
  /** Context rows the event actually carried. */
  upNext: number;
  /** Context rows it could not fit — the two together are the remainder. */
  contextRemaining: number;
};

export type RadioConditions = {
  enabled: boolean;
  /** A fetch is already in flight. */
  fetching: boolean;
  /** "off", "one" or "all". */
  repeat: string;
  loopQueue: boolean;
  /** A station already fetched and waiting for the queue to end. */
  ready: boolean;
  /** Consecutive stations that produced nothing new. */
  fruitless: number;
  /** The limit those are counted against. */
  fruitlessLimit: number;
};

export type RadioAction =
  /** Do nothing. */
  | { kind: "wait"; because: string }
  /**
   * Fetch a station now and hold it.
   *
   * Nothing is queued and nothing plays. The point of doing it early is that
   * a fetch costs four to six seconds, and the moment it is needed is the
   * moment the music would otherwise stop.
   */
  | { kind: "prefetch" };

/**
 * Whether to get a station ready for a queue in this state.
 *
 * The order of the guards is the design:
 *
 * 1. Off, already working, or already holding one — nothing to do.
 * 2. **Repeat or loop** — nothing, ever. Both mean the queue never ends, so it
 *    will never ask for a station and fetching one is pure waste. Checked
 *    before the remainder because under repeat the remainder can legitimately
 *    read zero: a context of one track repeating has nothing "upcoming" and
 *    still never ends.
 * 3. Nothing playing — there is no seed to build a station around.
 * 4. Something is still scheduled — the end is not near, so there is time.
 * 5. Otherwise: this is the last track. Fetch, and wait to be asked.
 */
export function decide(queue: QueueShape, now: RadioConditions): RadioAction {
  if (!now.enabled) return { kind: "wait", because: "autoplay is off" };
  if (now.fetching) return { kind: "wait", because: "a station is already being fetched" };
  if (now.ready) return { kind: "wait", because: "a station is already waiting" };

  if (now.repeat !== "off") return { kind: "wait", because: `repeat is ${now.repeat}` };
  if (now.loopQueue) return { kind: "wait", because: "the queue is looping" };

  if (!queue.hasCurrent) return { kind: "wait", because: "nothing is playing" };

  const scheduled = queue.manual + queue.upNext + queue.contextRemaining;
  if (scheduled > 0) return { kind: "wait", because: `${scheduled} still to play` };

  if (now.fruitless >= now.fruitlessLimit) {
    return { kind: "wait", because: "the last few stations returned nothing new" };
  }

  return { kind: "prefetch" };
}
