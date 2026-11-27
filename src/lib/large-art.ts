/**
 * Larger copies of a provider thumbnail, best first, ending with the URL itself.
 *
 * A search keeps the thumbnail a list needs, which is soft once it fills a
 * fullscreen hero or the details panel. Every provider here serves bigger
 * copies of the same image at a predictable address, so a large view asks for
 * those and falls back down the list when one does not exist.
 *
 * Mirrors `covers::large_variants` in the Rust core, which does the same for
 * the copy a saved track keeps.
 */
export function largeArtCandidates(url: string): string[] {
    let parsed: URL;
    try {
        parsed = new URL(url);
    } catch {
        return [url];
    }

    const host = parsed.hostname;
    const candidates: string[] = [];

    if (host.endsWith("googleusercontent.com") || host.endsWith("ggpht.com")) {
        const larger = googleSized(url);
        if (larger) candidates.push(larger);
    } else if (host.endsWith("sndcdn.com") && SOUNDCLOUD_SIZE.test(url)) {
        for (const original of SOUNDCLOUD_ORIGINALS) {
            candidates.push(url.replace(SOUNDCLOUD_SIZE, `-${original}`));
        }
        candidates.push(url.replace(SOUNDCLOUD_SIZE, `-t${SOUNDCLOUD_LARGE}.$2`));
    } else if (/^i\d?\.ytimg\.com$/.test(host)) {
        // `/vi/<id>/hqdefault.jpg?sqp=…` or `/vi_webp/<id>/…`. maxres is
        // missing for many videos, so sd and hq follow it.
        const id = parsed.pathname.match(/^\/vi(?:_webp)?\/([^/]+)\//)?.[1];
        if (id) {
            for (const name of ["maxresdefault", "sddefault", "hqdefault"]) {
                candidates.push(`https://i.ytimg.com/vi/${id}/${name}.jpg`);
            }
        }
    }

    return [...new Set([...candidates, url])];
}

/**
 * The width under which a "large" copy is really YouTube's missing-image
 * placeholder (120x90), which it serves in place of a maxres it does not have.
 */
export const PLACEHOLDER_WIDTH = 120;

/** What a large view asks Google's image host for, in pixels: the largest it serves. */
const GOOGLE_LARGE = 1400;

/** SoundCloud's largest fixed size, tried after the uploaded original. */
const SOUNDCLOUD_LARGE = "500x500";

/**
 * The uploaded artwork, at whatever size it was uploaded. Its extension is not
 * in the thumbnail's URL and the wrong one is a 404, not a redirect (measured),
 * so both are tried; JPEG first, as most uploads are.
 */
const SOUNDCLOUD_ORIGINALS = ["original.jpg", "original.png"];

/** `-large.jpg`, `-t300x300.png` and the other sized names SoundCloud uses. */
const SOUNDCLOUD_SIZE = /-(large|t\d+x\d+|crop|small|tiny|badge|mini)\.(jpg|jpeg|png)/;

/** `…=w120-h120-l90-rj` or `…=s120` with the size fields enlarged, flags kept. */
function googleSized(url: string): string | null {
    const at = url.lastIndexOf("=");
    if (at === -1) return null;
    const params = url.slice(at + 1).split("-");
    let changed = false;
    const sized = params.map((part) => {
        const field = /^([whs])\d+$/.exec(part)?.[1];
        if (!field) return part;
        changed = true;
        return `${field}${GOOGLE_LARGE}`;
    });
    return changed ? `${url.slice(0, at)}=${sized.join("-")}` : null;
}
