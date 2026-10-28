/** `m:ss`, as the desktop rows and player bar write it. */
export function formatTime(secs: number): string {
	if (!Number.isFinite(secs) || secs < 0) return "0:00";
	const total = Math.floor(secs);
	const m = Math.floor(total / 60);
	const s = total % 60;
	return `${m}:${String(s).padStart(2, "0")}`;
}

/** "665 hr 13 min": `formatTotal` from the app's `src/lib/duration.ts`. */
export function formatTotal(secs: number): string | null {
	if (!Number.isFinite(secs) || secs <= 0) return null;

	const total = Math.round(secs);
	const hours = Math.floor(total / 3600);
	const minutes = Math.round((total % 3600) / 60);

	if (hours === 0) return `${minutes} min`;
	return minutes === 0 ? `${hours} hr` : `${hours} hr ${minutes} min`;
}

/** "1 song", "10000 songs". */
export function songs(count: number): string {
	return `${count} ${count === 1 ? "song" : "songs"}`;
}
