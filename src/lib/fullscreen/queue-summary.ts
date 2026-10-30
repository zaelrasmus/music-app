import { formatTotal } from "$lib/duration";

/**
 * The queue's one-line summary: "Ends at 1:15 AM · 23 songs · 1 hr 24 min".
 *
 * Pure, so the arithmetic is separate from the stores it is fed from.
 */

type Timed = { durationSecs: number | null };

export type SummaryInput = {
  /** The playing track, or null. */
  current: Timed | null;
  positionSecs: number;
  /** The tracks queued by hand, then the context's preview. */
  queued: Timed[];
  /** Context tracks beyond the preview: counted, but their lengths are unknown. */
  hiddenCount: number;
  /** Repeat or a looping queue: the list never runs out. */
  endless: boolean;
};

export type Summary = {
  /** Songs still to hear, this one included. */
  songs: number;
  /** Seconds still to hear, the rest of this one included. */
  secs: number;
  /** Some lengths were unknown and stood in for by the average of the known ones. */
  estimated: boolean;
  endless: boolean;
};

/** What a track of unknown length is assumed to last when nothing is known. */
const TYPICAL_SECS = 210;

export function summarise(input: SummaryInput): Summary {
  const known: number[] = [];
  let unknown = input.hiddenCount;
  for (const track of input.queued) {
    if (track.durationSecs !== null && track.durationSecs > 0) known.push(track.durationSecs);
    else unknown += 1;
  }

  const currentLeft =
    input.current?.durationSecs != null ? Math.max(0, input.current.durationSecs - input.positionSecs) : 0;
  const average = known.length > 0 ? known.reduce((a, b) => a + b, 0) / known.length : TYPICAL_SECS;
  const secs = currentLeft + known.reduce((a, b) => a + b, 0) + unknown * average;

  return {
    songs: (input.current ? 1 : 0) + input.queued.length + input.hiddenCount,
    secs,
    estimated: unknown > 0 || (input.current !== null && input.current.durationSecs === null),
    endless: input.endless,
  };
}

/** "1:15 AM". */
export function formatClock(date: Date): string {
  return date.toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" });
}

/**
 * When the queue ends, `secs` from `now`: "at 1:15 AM", "tomorrow at
 * 5:20 PM", "in 3 days at 9:02 AM" (calendar days, not 24 h blocks).
 */
export function endsAt(now: number, secs: number): string {
  const end = new Date(now + secs * 1000);
  const days = Math.round(
    (new Date(end).setHours(0, 0, 0, 0) - new Date(now).setHours(0, 0, 0, 0)) / 86_400_000,
  );
  const day = days <= 0 ? "" : days === 1 ? "tomorrow " : `in ${days} days `;
  return `${day}at ${formatClock(end)}`;
}

/** "1 song", "23 songs". */
export function songs(count: number): string {
  return `${count} ${count === 1 ? "song" : "songs"}`;
}

/**
 * The summary as its parts, joined by the caller: "Ends at 1:15 AM",
 * "23 songs", "1 hr 24 min". An estimate says so ("Ends around", "about");
 * an endless list has no end time.
 */
export function summaryParts(summary: Summary, now: number): string[] {
  if (summary.songs === 0) return [];
  const parts: string[] = [];
  const total = formatTotal(summary.secs);
  if (summary.endless) {
    parts.push("On repeat");
  } else if (total) {
    const at = endsAt(now, summary.secs);
    parts.push(summary.estimated ? `Ends around ${at.replace(/^at /, "")}` : `Ends ${at}`);
  }
  parts.push(songs(summary.songs));
  if (total) parts.push(summary.estimated ? `about ${total}` : total);
  return parts;
}
