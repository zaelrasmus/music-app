import type { Play } from "./bindings/Play";

/** A shown history row: the newest play of a run, and how many plays the run holds. */
export type PlayRun = { play: Play; count: number };

/**
 * Back-to-back plays of one song, shown as one row (history S1).
 *
 * `plays` are newest first. A run is plays of the same track next to each
 * other that share `day`'s key, so a run over midnight splits at the day
 * heading. The row keeps the newest play: its time and where it came from.
 * Nothing is dropped from the log; this is only what is drawn.
 */
export function collapseRuns(plays: readonly Play[], day: (play: Play) => string = () => ""): PlayRun[] {
    const rows: PlayRun[] = [];
    let lastDay: string | null = null;
    for (const play of plays) {
        const key = day(play);
        const run = rows.at(-1);
        if (run && run.play.track.id === play.track.id && key === lastDay) {
            run.count++;
        } else {
            rows.push({ play, count: 1 });
        }
        lastDay = key;
    }
    return rows;
}
