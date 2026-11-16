import type { Sort } from "$lib/sorting";
import type { Track } from "$lib/tracks.svelte";

const DAY_SECS = 24 * 3600;

/** Days since a moment the core sent in Unix seconds; never negative. */
export function daysSince(unixSecs: number, now = Date.now()): number {
  return Math.max(0, (now / 1000 - unixSecs) / DAY_SECS);
}

/** "Today", "3 days ago", "5 months ago" (the lab's `ago`). */
export function ago(days: number): string {
  if (days < 1) return "Today";
  if (days < 2) return "Yesterday";
  if (days < 14) return `${Math.floor(days)} days ago`;
  if (days < 60) return `${Math.floor(days / 7)} weeks ago`;
  if (days < 730) return `${Math.floor(days / 30)} months ago`;
  return `${Math.floor(days / 365)} years ago`;
}

/** "Just now", "5 hr ago", then days as `ago`. */
export function playedAgo(unixSecs: number, now = Date.now()): string {
  const hours = Math.max(0, now / 1000 - unixSecs) / 3600;
  if (hours < 1) return "Just now";
  if (hours < 24) return `${Math.floor(hours)} hr ago`;
  return ago(hours / 24);
}

/**
 * The sorted value, when the row does not already show it (refresh S29g):
 * title, artist and duration are on every row and Default is artist order,
 * so only the dates and counts the core sends get one. Date uploaded has no
 * value on the track record, so it gets none.
 */
export function sortDetail(track: Track, sort: Sort): { text: string; title: string } | null {
  switch (sort) {
    case "dateAdded": {
      const text = ago(daysSince(track.dateAdded));
      return { text, title: `Added ${text.toLowerCase()}` };
    }
    case "lastPlayed": {
      if (track.lastPlayed === null) return { text: "Never", title: "Never played" };
      const text = playedAgo(track.lastPlayed);
      return { text, title: `Last played ${text.toLowerCase()}` };
    }
    case "playCount": {
      const plays = track.playCount;
      const one = plays === 1;
      return { text: `${plays} ${one ? "play" : "plays"}`, title: `Played ${plays} ${one ? "time" : "times"}` };
    }
    default:
      return null;
  }
}
