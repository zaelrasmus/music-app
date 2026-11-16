import * as library from "$lib/api/library";
import { player } from "$lib/player.svelte";
import { queueStore } from "$lib/queue.svelte";
import { trackStore } from "$lib/tracks.svelte";

/** What the fullscreen player shows about the playing track. */
export type NowPlaying = {
  title: string;
  artist: string | null;
  album: string | null;
  durationSecs: number | null;
  coverKey: string | null;
  remoteThumbnailUrl: string | null;
  /** "local", "youtube" or "soundcloud": a local file is always in the library. */
  source: string;
};

/**
 * The playing track, described by whichever list can describe it.
 *
 * The same rule as the player bar's `nowPlaying`: `player.trackId` is the
 * identity, and the queue entry only counts when it agrees with it -- the two
 * arrive as separate events, and reading the queue unconditionally is what
 * once put the previous song's title over the new one. The library list is
 * second, a fetch by id the floor under both.
 *
 * Call during component initialisation; the getter is reactive.
 */
export function useNowPlaying(): { readonly track: NowPlaying | null } {
  let asked: number | null = null;
  let fetched = $state<{ id: number; track: NowPlaying } | null>(null);

  const track = $derived.by((): NowPlaying | null => {
    const id = player.trackId;
    if (id === null) return null;

    const queued = queueStore.current;
    if (queued?.trackId === id) {
      // The queue entry has no album; the library row may.
      const row = trackStore.tracks.find((t) => t.id === id);
      return { ...queued, album: row?.album ?? null };
    }

    const known = trackStore.tracks.find((t) => t.id === id);
    if (known) return known;

    return fetched?.id === id ? fetched.track : null;
  });

  $effect(() => {
    const id = player.trackId;
    if (id === null || track !== null || asked === id) return;
    asked = id;
    void library
      .trackDetails(id)
      .then((found) => {
        if (found) fetched = { id, track: found };
      })
      .catch(() => {
        if (asked === id) asked = null;
      });
  });

  return {
    get track() {
      return track;
    },
  };
}
