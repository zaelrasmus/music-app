import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { toast } from "svelte-sonner";
import { coreSettings } from "$lib/settings.svelte";
import { player } from "$lib/player.svelte";
import type { QueueState } from "$lib/queue.svelte";
import { decide } from "$lib/radio-decision";

/** A batch of recommendations the backend has already filed as saved rows. */
type Station = {
  trackIds: number[];
  seededBy: string;
};

/** Fired by the coordinator when a track ended with nothing after it. */
const ENDED_EVENT = "player-ended";

/**
 * Give up after this many stations in a row that add nothing new.
 *
 * The failure this prevents is a quiet loop: a seed whose station is entirely
 * tracks already played returns nothing usable, and without a limit the app
 * would fetch it again at the end of every track — four seconds of yt-dlp at a
 * time, forever.
 */
const FRUITLESS_LIMIT = 3;

/** What the context is called while a station is playing. */
function stationName(seededBy: string) {
  return `Radio · ${seededBy}`;
}

/**
 * Keeps the music going *after* a playlist finishes.
 *
 * ## The shape of it, and the mistake it replaced
 *
 * A station is fetched while the last track is still playing, and then held.
 * Nothing is queued and nothing plays until the coordinator says the queue ran
 * out on its own — `player-ended`, which fires only where a track finished with
 * nothing after it, and never on a deliberate stop.
 *
 * The first version put recommendations into the **manual queue** as soon as
 * nothing was scheduled behind the current track. That was wrong twice over.
 * The manual queue is checked *before* the context advances, so those tracks
 * played ahead of the rest of a playlist; and it survives a context change, so
 * a station prepared while one song played would jump the whole playlist
 * started after it. Somebody who puts a playlist on wants the playlist.
 *
 * So a station is never a queue entry. It becomes its own context, replacing a
 * playlist that has already finished — which also means anything manually
 * queued still plays first, exactly as it would have.
 *
 * ## Why it subscribes rather than being called
 *
 * It reads the same events the queue panel does instead of being poked from
 * `queue.svelte.ts`. That keeps the dependency pointing one way: a store the
 * queue had to call into would be a cycle, and a cycle whose two halves are
 * both created at module load is the kind that fails only in a production
 * build.
 */
class RadioStore {
  /** Whether to keep playing when the queue runs out. */
  enabled = $state(false);
  /** A station is being fetched right now. */
  busy = $state(false);
  /** What the station in hand — or playing — was built around. */
  seededBy = $state<string | null>(null);

  /**
   * A station fetched and waiting for the queue to end.
   *
   * Not `$state`: nothing renders it, and holding it back is the whole point.
   */
  #ready: number[] = [];

  /**
   * Every track this session's stations have already offered.
   *
   * Sent to the backend as the exclusion list. Without it the same seed returns
   * the same twenty-five songs every time, and autoplay becomes a short loop —
   * which is how this feature fails in the players that get it wrong.
   */
  #offered = new Set<number>();

  /** Consecutive stations that produced nothing new. */
  #fruitless = 0;

  /** One fetch at a time, and never two for the same moment. */
  #fetching = false;

  /**
   * The context the last event described, and the one this store started.
   *
   * A context that is not ours means the listener deliberately put something
   * else on, which is a new listening session by any useful measure — so the
   * exclusions are dropped. Its own stations must not count as that, or each
   * station would forget the one before it and start repeating.
   */
  #context: string | null = null;
  #ours: string | null = null;

  async restore() {
    this.enabled = (await coreSettings())?.autoplayRadio ?? false;
    if (this.enabled) await this.#lookNow();
  }

  /** Subscribes to the queue and to the end of it. */
  async watch() {
    const onQueue = await listen<QueueState>("player-queue", (e) => {
      void this.#onQueue(e.payload);
    });
    const onEnded = await listen(ENDED_EVENT, () => {
      void this.#onEnded();
    });

    return () => {
      onQueue();
      onEnded();
    };
  }

  async setEnabled(enabled: boolean) {
    this.enabled = enabled;
    try {
      await invoke("set_autoplay_radio", { enabled });
    } catch (e) {
      console.debug("could not save the autoplay choice", e);
    }

    if (!enabled) {
      this.#ready = [];
      this.seededBy = null;
      this.#fruitless = 0;
      return;
    }

    // Turning it on while the last track of a queue is playing should get a
    // station ready now rather than miss this queue entirely.
    await this.#lookNow();
  }

  /**
   * Asks the coordinator to re-emit the queue, so the decision happens now.
   *
   * This only ever *reads*: the re-emitted event goes through the same handler
   * as every other one. It exists because the decision is made on an event, and
   * the two moments that turn this feature on — restoring the setting at launch
   * and the switch in settings — are not events.
   */
  async #lookNow() {
    try {
      await invoke("request_queue_state");
    } catch (e) {
      console.debug("could not ask for the queue", e);
    }
  }

  async #onQueue(queue: QueueState) {
    if (queue.contextName !== this.#context) {
      this.#context = queue.contextName;
      // Its own station is not somebody changing their mind.
      if (queue.contextName !== this.#ours) this.reset();
    }

    const action = decide(
      {
        hasCurrent: queue.current !== null,
        manual: queue.manual.length,
        upNext: queue.upNext.length,
        contextRemaining: queue.contextRemaining,
      },
      {
        enabled: this.enabled,
        fetching: this.#fetching,
        repeat: player.repeat,
        loopQueue: player.loopQueue,
        ready: this.#ready.length > 0,
        fruitless: this.#fruitless,
        fruitlessLimit: FRUITLESS_LIMIT,
      },
    );

    if (action.kind !== "prefetch") return;

    const current = queue.current;
    if (!current) return;

    // The track about to become history must never come back in its own
    // station.
    this.#offered.add(current.trackId);
    await this.#fetch(current.trackId);
  }

  /**
   * The queue ran out by itself. Play what was made ready.
   *
   * Fetching here as a fallback costs the silence the pre-fetch exists to
   * avoid, and is still right: the alternative is doing nothing because a
   * pre-fetch was missed — a queue that never had a "last track" event, or one
   * whose fetch was still in flight when the music stopped.
   */
  async #onEnded() {
    if (!this.enabled) return;
    if (player.repeat !== "off" || player.loopQueue) return;

    if (this.#ready.length === 0) {
      const seed = player.trackId;
      if (seed === null) return;
      await this.#fetch(seed);
    }

    await this.#play();
  }

  /** Starts the station in hand as its own context. */
  async #play() {
    const station = this.#ready;
    this.#ready = [];
    if (station.length === 0) return;

    // A context, not queue entries. This replaces a playlist that has already
    // finished, and leaves the manual queue to the listener.
    const name = stationName(this.seededBy ?? "what you were playing");
    this.#ours = name;
    this.#context = name;
    await player.playQueue(station, 0, name);
  }

  async #fetch(seedId: number) {
    this.#fetching = true;
    this.busy = true;
    try {
      const station = await invoke<Station>("station_for", {
        trackId: seedId,
        exclude: [...this.#offered],
      });

      const fresh = station.trackIds.filter((id) => !this.#offered.has(id));
      for (const id of fresh) this.#offered.add(id);

      if (fresh.length === 0) {
        this.#fruitless += 1;
        return;
      }

      this.#fruitless = 0;
      this.#ready = fresh;
      this.seededBy = station.seededBy;
    } catch (e) {
      // Counted as fruitless so a provider that is down, or a local file that
      // can seed nothing, does not mean a fetch attempt at the end of every
      // single track.
      this.#fruitless += 1;

      // Said once, on the first failure only. A toast at the end of every track
      // would be worse than the silence it is reporting.
      if (this.#fruitless === 1) {
        toast(`Nothing more to play: ${String(e)}`);
      }
    } finally {
      this.#fetching = false;
      this.busy = false;
    }
  }

  /**
   * Forgets what has been offered.
   *
   * The exclusions are what stop a station repeating itself, and they are also
   * what would keep good music out for the rest of the day once the listener
   * has moved on to something else entirely.
   */
  reset() {
    this.#ready = [];
    this.#offered.clear();
    this.#fruitless = 0;
    this.seededBy = null;
    this.#ours = null;
  }
}

export const radio = new RadioStore();
