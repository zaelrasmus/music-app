import { formatTotal } from "$lib/duration";

/**
 * The library's total length (refresh S29g): `formatTotal` up to two days,
 * then days and hours ("27 days 17 hr"), because "665 hr 13 min" makes the
 * reader do the division. Minutes stop mattering at that size.
 */
export function formatLibraryTotal(secs: number): string | null {
  if (!Number.isFinite(secs) || secs < 48 * 3600) return formatTotal(secs);
  const hours = Math.round(secs / 3600);
  const days = Math.floor(hours / 24);
  const rest = hours % 24;
  return rest === 0 ? `${days} days` : `${days} days ${rest} hr`;
}
