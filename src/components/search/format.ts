/**
 * The Search page's small formats, shared by its rows and its opened pages.
 */

/** Whole minutes and seconds; hours only when there are hours (a ten-hour loop is not "600:00"). */
export function formatDuration(secs: number | null): string | null {
  if (secs === null) return null;

  const total = Math.round(secs);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;

  const pad = (n: number) => String(n).padStart(2, "0");
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${minutes}:${pad(seconds)}`;
}

/** 1.5M rather than 1535000969: the magnitude is what matters. */
export function formatCount(count: number): string {
  if (count < 1_000) return `${count}`;
  if (count < 1_000_000) return `${(count / 1_000).toFixed(1)}K`;
  if (count < 1_000_000_000) return `${(count / 1_000_000).toFixed(1)}M`;
  return `${(count / 1_000_000_000).toFixed(1)}B`;
}

/** SoundCloud counts plays, YouTube views. */
export function countNoun(provider: string): string {
  return provider === "soundcloud" ? "plays" : "views";
}

/** Followers on SoundCloud, subscribers on YouTube. */
export function followerNoun(provider: string): string {
  return provider === "soundcloud" ? "followers" : "subscribers";
}

/** The history's source mark: "YTM", "YT", "SC". YT Music is a way of searching YouTube, so only a search knows it. */
export function sourceMark(source: string): string {
  if (source === "ytmusic") return "YTM";
  if (source === "soundcloud") return "SC";
  return "YT";
}

export function providerName(provider: string): string {
  return provider === "soundcloud" ? "SoundCloud" : "YouTube";
}

export const songs = (n: number) => `${n} ${n === 1 ? "song" : "songs"}`;

/**
 * An artist page's catalogue by name: YouTube Music and a plain channel are
 * the same provider and two different catalogues (`ArtistSource`).
 */
export function catalogName(source: string): string {
  if (source === "youtubeMusic") return "YouTube Music";
  return source === "soundcloud" ? "SoundCloud" : "YouTube";
}

/** YouTube Music and SoundCloud count plays; a channel's uploads count views. */
export function catalogCountNoun(source: string): string {
  return source === "youtube" ? "views" : "plays";
}

/** A day, from unix seconds: "Jan 14, 2022". */
export function formatDay(secs: number): string {
  return new Date(secs * 1000).toLocaleDateString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  });
}

export const plural = (n: number, noun: string) => `${n} ${n === 1 ? noun : `${noun}s`}`;
