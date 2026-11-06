import { formatTotal } from "../../../data/format";

/**
 * The library's total length (S29g): the app's `formatTotal` up to two days,
 * then days and hours ("27 days 17 hr"), because "665 hr 13 min" makes the
 * reader do the division. Minutes stop mattering at that size.
 *
 * After the app: a change to `src/lib/duration.ts` (`formatTotal` there, or a
 * sibling the library header calls).
 */
export function formatLibraryTotal(secs: number): string | null {
	if (!Number.isFinite(secs) || secs < 48 * 3600) return formatTotal(secs);
	const hours = Math.round(secs / 3600);
	const days = Math.floor(hours / 24);
	const rest = hours % 24;
	return rest === 0 ? `${days} days` : `${days} days ${rest} hr`;
}
