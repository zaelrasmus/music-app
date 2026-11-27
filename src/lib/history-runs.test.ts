// Run with `bun test src/lib/history-runs.test.ts`.
// @ts-ignore -- the project has no Bun types; svelte-check cannot resolve this.
import { describe, expect, test } from "bun:test";
import type { Play } from "./bindings/Play";
import { collapseRuns } from "./history-runs";

/** A play of `trackId` at `playedAt`; only the fields the runs read matter. */
function play(id: number, trackId: number, playedAt: number, day = "d1"): Play & { day: string } {
    return {
        id,
        playedAt,
        source: "library",
        playlistId: null,
        contextName: null,
        track: { id: trackId } as Play["track"],
        day,
    };
}

const byDay = (p: Play) => (p as Play & { day: string }).day;

describe("collapseRuns", () => {
    test("plays with no repeats stay one row each", () => {
        const plays = [play(3, 30, 300), play(2, 20, 200), play(1, 10, 100)];
        expect(collapseRuns(plays, byDay)).toEqual(plays.map((p) => ({ play: p, count: 1 })));
    });

    test("a run of three becomes one row, counted, at the newest play", () => {
        const newest = play(5, 7, 500);
        const plays = [newest, play(4, 7, 400), play(3, 7, 300), play(2, 9, 200)];
        const rows = collapseRuns(plays, byDay);
        expect(rows).toHaveLength(2);
        expect(rows[0]).toEqual({ play: newest, count: 3 });
        expect(rows[1]).toEqual({ play: plays[3], count: 1 });
    });

    test("repeats with another song between them stay separate", () => {
        const plays = [play(3, 7, 300), play(2, 9, 200), play(1, 7, 100)];
        expect(collapseRuns(plays, byDay).map((r) => [r.play.id, r.count])).toEqual([
            [3, 1],
            [2, 1],
            [1, 1],
        ]);
    });

    test("a run across two days splits at the day", () => {
        const plays = [play(4, 7, 400, "d2"), play(3, 7, 300, "d2"), play(2, 7, 200, "d1"), play(1, 7, 100, "d1")];
        expect(collapseRuns(plays, byDay).map((r) => [r.play.id, r.count])).toEqual([
            [4, 2],
            [2, 2],
        ]);
    });

    test("no plays, no rows", () => {
        expect(collapseRuns([], byDay)).toEqual([]);
    });
});
