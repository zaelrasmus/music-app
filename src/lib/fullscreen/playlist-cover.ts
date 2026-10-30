import { covers } from "$lib/covers.svelte";
import { player } from "$lib/player.svelte";
import { playlistStore } from "$lib/playlists.svelte";
import { queueStore } from "$lib/queue.svelte";

/** The playlist that is playing, with its own artwork. */
export type PlaylistCover = { id: number; name: string; url: string };

/**
 * The playing playlist's cover, or null when there is none to offer.
 *
 * Null unless a playlist started the current context (`player.playlistContext`)
 * and the queue still calls the context by that name -- the library, recently
 * played, a search, or radio taking over all mean "not this playlist". Null
 * too when the playlist has no cover of its own (`coverKey` null): its
 * generated artwork says nothing the song's does not.
 *
 * Reads reactive state, so it is reactive inside `$derived`.
 */
export function playlistCover(): PlaylistCover | null {
  const from = player.playlistContext;
  if (!from || queueStore.contextName !== from.name) return null;

  // The opened playlist is reloaded after a cover change; the grid may lag it.
  const opened = playlistStore.open?.playlist;
  const playlist =
    opened?.id === from.id ? opened : playlistStore.playlists.find((p) => p.id === from.id);
  const url = covers.url(playlist?.coverKey);
  return playlist && url ? { id: playlist.id, name: playlist.name, url } : null;
}
