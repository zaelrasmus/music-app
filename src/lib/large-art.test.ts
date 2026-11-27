// Run with `bun test src/lib/large-art.test.ts`.
// @ts-ignore -- the project has no Bun types; svelte-check cannot resolve this.
import { describe, expect, test } from "bun:test";
import { largeArtCandidates } from "./large-art";

describe("largeArtCandidates", () => {
    test("a YouTube Music cover is asked for at 1400px, flags kept", () => {
        const url = "https://lh3.googleusercontent.com/abc=w544-h544-l90-rj";
        expect(largeArtCandidates(url)).toEqual([
            "https://lh3.googleusercontent.com/abc=w1400-h1400-l90-rj",
            url,
        ]);
    });

    test("a square-sized Google URL is enlarged too", () => {
        const url = "https://yt3.ggpht.com/abc=s88-c-k-c0x00ffffff-no-rj";
        expect(largeArtCandidates(url)[0]).toBe("https://yt3.ggpht.com/abc=s1400-c-k-c0x00ffffff-no-rj");
    });

    test("a SoundCloud thumbnail tries the original, then its 500px copy", () => {
        // The original's extension is not in the thumbnail's URL, and the
        // wrong one is a 404 rather than a redirect, so both are tried.
        for (const size of ["large", "t300x300"]) {
            const url = `https://i1.sndcdn.com/artworks-000123-abc-${size}.jpg`;
            expect(largeArtCandidates(url)).toEqual([
                "https://i1.sndcdn.com/artworks-000123-abc-original.jpg",
                "https://i1.sndcdn.com/artworks-000123-abc-original.png",
                "https://i1.sndcdn.com/artworks-000123-abc-t500x500.jpg",
                url,
            ]);
        }
    });

    test("a SoundCloud original is left as it is", () => {
        const url = "https://i1.sndcdn.com/artworks-000123-abc-original.png";
        expect(largeArtCandidates(url)).toEqual([url]);
    });

    test("a YouTube video thumbnail falls back from maxres to sd to hq", () => {
        const url = "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg?sqp=-oaymwE&rs=AOn4";
        expect(largeArtCandidates(url)).toEqual([
            "https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg",
            "https://i.ytimg.com/vi/dQw4w9WgXcQ/sddefault.jpg",
            "https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg",
            url,
        ]);
    });

    test("a webp video thumbnail is found by its id", () => {
        const url = "https://i9.ytimg.com/vi_webp/dQw4w9WgXcQ/mqdefault.webp";
        expect(largeArtCandidates(url)[0]).toBe("https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg");
    });

    test("anything else is left exactly as it is", () => {
        for (const url of [
            "asset://localhost/covers/ab12.jpg",
            "https://example.com/cover.jpg",
            "https://lh3.googleusercontent.com/no-size-here",
            "not a url",
        ]) {
            expect(largeArtCandidates(url)).toEqual([url]);
        }
    });
});
