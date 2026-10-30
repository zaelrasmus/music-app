import { paletteFromColours, type Oklch, type Palette } from "$lib/fullscreen/palette";

/**
 * The palette of a cover image, from its pixels.
 *
 * The image is drawn into a small canvas (`SIZE` x `SIZE`) and every pixel
 * goes into one of `BUCKETS` hue buckets, weighted by its chroma, so vivid
 * pixels count and greys barely do. The heaviest bucket is the first colour;
 * the next two are the heaviest whose hues sit at least `APART` degrees from
 * the ones already picked. Colours are averaged in OKLab, so a bucket's
 * colour is the one its pixels share, not a hue wrapped the wrong way round.
 *
 * Reading pixels needs the image's server to allow it: the image is loaded
 * with `crossOrigin = "anonymous"`. Covers from the app's asset protocol
 * answer with the window's origin and read fine; a remote thumbnail whose
 * host sends no CORS header fails to load that way (a canvas would be
 * tainted). Any failure -- no CORS, a load error, a cover with no colour at
 * all -- resolves to `null`, and the caller keeps the seed palette. Nothing
 * here throws or logs.
 *
 * Answers are cached by URL, failures included, so a track that comes back
 * costs nothing and a cover that cannot be read is not tried on every visit.
 */

const SIZE = 40;
const BUCKETS = 24;
const APART = 40;
/** Below this chroma a pixel is grey: it adds lightness to nothing. */
const GREY = 0.04;
/** A cover with less than this share of coloured pixels has no colours worth showing. */
const COLOURED = 0.03;
const CACHE_LIMIT = 64;

const cache = new Map<string, Promise<Palette | null>>();

export function readArtworkPalette(url: string): Promise<Palette | null> {
  const known = cache.get(url);
  if (known) return known;
  const reading = read(url);
  cache.set(url, reading);
  // The oldest answer goes first; a Map keeps insertion order.
  if (cache.size > CACHE_LIMIT) cache.delete(cache.keys().next().value as string);
  return reading;
}

async function read(url: string): Promise<Palette | null> {
  try {
    const image = new Image();
    image.crossOrigin = "anonymous";
    image.decoding = "async";
    image.src = url;
    await image.decode();

    const canvas = document.createElement("canvas");
    canvas.width = SIZE;
    canvas.height = SIZE;
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    if (!ctx) return null;
    ctx.drawImage(image, 0, 0, SIZE, SIZE);
    // Throws a SecurityError when the canvas is tainted.
    const colours = dominant(ctx.getImageData(0, 0, SIZE, SIZE).data);
    return colours.length > 0 ? paletteFromColours(colours) : null;
  } catch {
    return null;
  }
}

/** sRGB 0..255 to OKLab (Björn Ottosson's matrices). */
function oklab(r8: number, g8: number, b8: number): [number, number, number] {
  const linear = (v: number) => {
    const c = v / 255;
    return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  const r = linear(r8);
  const g = linear(g8);
  const b = linear(b8);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}

type Bucket = { weight: number; l: number; a: number; b: number };

/** Up to three dominant vivid colours, strongest first; none for a grey cover. */
function dominant(pixels: Uint8ClampedArray): Oklch[] {
  const buckets: Bucket[] = Array.from({ length: BUCKETS }, () => ({ weight: 0, l: 0, a: 0, b: 0 }));
  let seen = 0;
  let coloured = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    if (pixels[i + 3] < 200) continue;
    seen++;
    const [l, a, b] = oklab(pixels[i], pixels[i + 1], pixels[i + 2]);
    const c = Math.hypot(a, b);
    // Near-black and near-white pixels carry no reliable hue.
    if (c < GREY || l < 0.25 || l > 0.97) continue;
    coloured++;
    const hue = (Math.atan2(b, a) * 180) / Math.PI;
    const bucket = buckets[Math.floor((((hue % 360) + 360) % 360) / (360 / BUCKETS)) % BUCKETS];
    bucket.weight += c;
    bucket.l += l * c;
    bucket.a += a * c;
    bucket.b += b * c;
  }
  if (seen === 0 || coloured / seen < COLOURED) return [];

  const picked: Oklch[] = [];
  const ranked = buckets.filter((k) => k.weight > 0).sort((x, y) => y.weight - x.weight);
  const top = ranked[0]?.weight ?? 0;
  for (const k of ranked) {
    if (picked.length === 3) break;
    // A sliver of a colour is not one of the cover's colours.
    if (k.weight < top * 0.08) break;
    const a = k.a / k.weight;
    const b = k.b / k.weight;
    const h = (((Math.atan2(b, a) * 180) / Math.PI) % 360 + 360) % 360;
    const far = picked.every((p) => {
      const d = Math.abs(p.h - h) % 360;
      return Math.min(d, 360 - d) >= APART;
    });
    if (far) picked.push({ l: k.l / k.weight, c: Math.hypot(a, b), h });
  }
  return picked;
}
