import { SvelteMap } from "svelte/reactivity";
import { coverGradient } from "$lib/cover";
import { covers } from "$lib/covers.svelte";
import { readArtworkPalette } from "$lib/fullscreen/artwork-palette";
import { oklch, oklchParts, paletteFor, type Oklch } from "$lib/fullscreen/palette";
import { drawsAsArtist, type Playlist } from "$lib/playlists.svelte";
import { playlistLook } from "$lib/playlist-look.svelte";

/**
 * What the playlist page's backdrop and the toolbar's Hint read from the
 * playlist's cover (refresh S36a, S43c, S44b), ported from the lab's
 * `coverTones` onto the app's covers: the picture the user set
 * (`coverKey`), else an artist playlist's borrowed avatar, else the
 * generated gradient the cover shows. The only colour on the page comes
 * from here.
 *
 * - `colour`, the Colour backdrop (Spotify's way): the cover's dominant
 *   colour with its OKLCH lightness capped at `COLOUR_CAP`, so white text
 *   holds over it.
 * - `light` and `light2`, the Hint's glow and its second spot: the
 *   dominant and second colours, lifted to at least `LIGHT_FLOOR`, as a
 *   light is. A picture's colours come from the fullscreen player's reading
 *   (`readArtworkPalette`), so both read a cover the same way.
 * - `blur`, the Blurred cover backdrop: the picture pre-blurred once into a
 *   64px canvas (overscanned); with Even light (the default) its saturation
 *   lifted 20% and its light evened out around `PICTURE_L` with hue and
 *   chroma kept (a dark corner behind the header would turn the page's
 *   profile upside down), without it the picture as drawn; shown scaled to
 *   cover the column: a heavy blur with nothing recomputed while it scrolls.
 *   Each picture is read once per Even light setting, so switching it reads
 *   the picture again (the other reading shows meanwhile).
 * - `grey`: the blurred picture's brightest (98th percentile) as a grey.
 *   `headAlpha` turns it into how much of the window's surface goes over
 *   the picture, one even shade, the alpha that brings that brightest to
 *   the user's Header shade (`playlistLook`, 88 by default, `HEAD_TARGET`),
 *   so every cover peaks at the same level; a cover already darker gets
 *   none. The header's text sits straight on the picture (no patch behind
 *   it), so the target is what keeps it AA. Computed where it is drawn, so a
 *   new target applies at once. Below the header the page's sheet darkens
 *   it further (`playlist-backdrop.svelte`).
 *
 * A gradient needs no reading: its two colours are known (`coverGradient`'s
 * hues, the same hash as `paletteFor`), and it is its own blur. A picture
 * that cannot be read (a remote avatar without CORS, a load error) falls
 * back to the gradient. Until a picture's tones arrive (a decode, a frame or
 * two) there are none, and the page draws no backdrop.
 *
 * An opened search result has no library playlist, so `imageTones` reads
 * its cover's address instead. Its cover shows the remote picture whether
 * or not it can be read, so an unreadable one gives no tones (no backdrop)
 * rather than the gradient, whose colours would not be the picture's.
 *
 * The levels assume the dark theme's surface (`SURFACE`); in the light
 * theme the shade (and the sheet) lightens the picture instead.
 */
export type CoverTones = {
  /** The Colour backdrop's colour. */
  colour: string;
  /** The Hint glow's colour. */
  light: string;
  /** The second spot's colour. */
  light2: string;
  /** The Blurred cover backdrop's layer, a CSS background. */
  blur: string;
  /** The blurred cover's brightest, a grey (sRGB 0-255): `headAlpha`'s input. */
  grey: number;
};

/** The Colour backdrop's lightness cap (S36a): white text keeps ~8:1 over it. */
const COLOUR_CAP = 0.42;
/** The glow's least OKLCH lightness: a dark cover's colour still reads as light (S43c). */
const LIGHT_FLOOR = 0.72;
/**
 * The default Header shade (`playlistLook.headShade`): the grey (sRGB
 * 0-255) the brightest of a blurred cover is brought down to behind the
 * header: its brightest part, and the brightest
 * grey white text and the muted text (the foreground, grey 245, at 78% over
 * the ground) keep 4.5:1 over. Over grey g the muted text is
 * 0.78 × 245 + 0.22 × g: at 91, 211.1 against 91 is 4.54:1 (92: 4.48:1, under).
 * 88 leaves room for the alpha's rounding to whole % (≤ +1.3 grey): muted
 * 4.73:1, white 6.52:1. A higher target is the user's choice, which
 * Fine-tune allows.
 */
export const HEAD_TARGET = 88;
/** The dark theme's surface as a grey. */
const SURFACE = 7;
const BLUR = 64;
/** The blurred picture's mean OKLCH lightness once evened out, and how much of each pixel's distance from it is kept. */
const PICTURE_L = 0.6;
const PICTURE_SPREAD = 0.45;

const capped = (c: Oklch) => oklch({ ...c, l: Math.min(c.l, COLOUR_CAP) });
const lit = (c: Oklch) => oklch({ ...c, l: Math.max(c.l, LIGHT_FLOOR) });

const toLinear = (v: number) => {
  const s = v / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
};

/** The grey (0-255) with a relative luminance. */
function greyOf(luminance: number): number {
  const s = luminance <= 0.0031308 ? 12.92 * luminance : 1.055 * luminance ** (1 / 2.4) - 0.055;
  return s * 255;
}

/** The surface's alpha bringing a grey down to `target`; none for a cover already darker. */
function alphaFor(grey: number, target: number): number {
  return Math.min(0.9, Math.max(0, (grey - target) / (grey - SURFACE)));
}

/** The surface's alpha over a blurred cover, 0-1: its brightest brought down to the grey `target`. */
export function headAlpha(tones: CoverTones, target: number): number {
  return alphaFor(tones.grey, target);
}

/** sRGB 0-255 to OKLCH (Björn Ottosson's matrices). */
function toOklch(r8: number, g8: number, b8: number): Oklch {
  const r = toLinear(r8);
  const g = toLinear(g8);
  const b = toLinear(b8);
  const l_ = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m_ = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s_ = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  const l = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const a = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const bb = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
  return { l, c: Math.hypot(a, bb), h: ((Math.atan2(bb, a) * 180) / Math.PI + 360) % 360 };
}

/** OKLCH to sRGB 0-255, clipped. */
function toRgb({ l, c, h }: Oklch): [number, number, number] {
  const a = c * Math.cos((h * Math.PI) / 180);
  const b = c * Math.sin((h * Math.PI) / 180);
  const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const linear = [
    4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
    -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
    -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
  ];
  return linear.map((v) => {
    const x = Math.min(1, Math.max(0, v));
    const s = x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055;
    return Math.round(s * 255);
  }) as [number, number, number];
}

/** A generated cover's tones, from its seed: known without reading anything. */
function gradientTones(seed: string): CoverTones {
  const p = paletteFor(seed);
  const from: Oklch = { l: 0.66, c: 0.16, h: p.hue };
  const to: Oklch = { l: 0.48, c: 0.19, h: p.hue2 };
  return {
    colour: capped(from),
    light: lit(from),
    light2: lit(to),
    blur: coverGradient(seed),
    grey: greyOf(0.66 ** 3),
  };
}

/** The picture blurred (and evened out with `even`), as a data URL, and its brightest grey; null when it cannot be read. */
async function blurred(url: string, even: boolean): Promise<{ blur: string; grey: number } | null> {
  try {
    const image = new Image();
    image.crossOrigin = "anonymous";
    image.decoding = "async";
    image.src = url;
    await image.decode();

    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = BLUR;
    const ctx = canvas.getContext("2d", { willReadFrequently: true });
    if (!ctx) return null;
    ctx.filter = even ? "blur(7px) saturate(1.2)" : "blur(7px)";
    // Overscanned, so the blur does not pull in transparent edges.
    ctx.drawImage(image, -20, -20, BLUR + 40, BLUR + 40);

    // Throws a SecurityError when the canvas is tainted.
    const pixels = ctx.getImageData(0, 0, BLUR, BLUR);
    const data = pixels.data;
    const lch: Oklch[] = [];
    for (let i = 0; i < data.length; i += 4) lch.push(toOklch(data[i], data[i + 1], data[i + 2]));
    const meanL = lch.reduce((sum, p) => sum + p.l, 0) / lch.length;
    const lums: number[] = [];
    lch.forEach((p, k) => {
      const [r, g, b] = even
        ? toRgb({ ...p, l: PICTURE_L + (p.l - meanL) * PICTURE_SPREAD })
        : [data[k * 4], data[k * 4 + 1], data[k * 4 + 2]];
      data.set([r, g, b, 255], k * 4);
      lums.push(0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b));
    });
    ctx.putImageData(pixels, 0, 0);
    lums.sort((a, b) => a - b);
    return {
      blur: `url("${canvas.toDataURL()}") center / cover no-repeat`,
      grey: greyOf(lums[Math.floor(lums.length * 0.98)]),
    };
  } catch {
    return null;
  }
}

/** A picture's tones, or null when it cannot be read. */
async function pictureTones(url: string, even: boolean): Promise<CoverTones | null> {
  const [palette, picture] = await Promise.all([readArtworkPalette(url), blurred(url, even)]);
  if (!picture) return null;
  // A picture with no colour of its own (grey) still blurs; its light stays white.
  const one = palette ? oklchParts(palette.vivid) : { l: 1, c: 0, h: 0 };
  const two = palette ? oklchParts(palette.vivid2) : one;
  return {
    colour: capped(one),
    light: lit(one),
    light2: lit(two),
    blur: picture.blur,
    grey: picture.grey,
  };
}

/** Read pictures by Even light and URL (`readKey`), failures included (null), kept for the session. */
const read = new SvelteMap<string, CoverTones | null>();
const started = new Set<string>();

/** The picture a playlist's cover shows, if any: its own, else an artist playlist's avatar. */
function pictureOf(playlist: Playlist): string | null {
  const own = covers.url(playlist.coverKey);
  if (own) return own;
  return drawsAsArtist(playlist) ? playlist.artistRules[0].avatarUrl : null;
}

const readKey = (url: string, even: boolean) => `${even ? "even" : "plain"}|${url}`;

/**
 * A picture's tones once read (null: unreadable) at the current Even light;
 * while that reading is under way, the other setting's if it was read (a
 * switch keeps the backdrop up), else undefined (then reactive).
 */
function readTones(url: string): CoverTones | null | undefined {
  const even = playlistLook.look.evenLight;
  const key = readKey(url, even);
  if (!read.has(key)) {
    if (!started.has(key)) {
      started.add(key);
      // Written after the read, never while deriving.
      void pictureTones(url, even).then((tones) => read.set(key, tones));
    }
    const other = readKey(url, !even);
    return read.has(other) ? (read.get(other) ?? null) : undefined;
  }
  return read.get(key) ?? null;
}

/** The playlist cover's tones; undefined while its picture is being read (then reactive). */
export function playlistTones(playlist: Playlist): CoverTones | undefined {
  const seed = `playlist::${playlist.name}`;
  const url = pictureOf(playlist);
  if (!url) return gradientTones(seed);
  const tones = readTones(url);
  if (tones === undefined) return undefined;
  return tones ?? gradientTones(seed);
}

/**
 * The tones of a cover drawn from an image address and a seed (`CoverArt`'s
 * `src` and `seed`): no address, the seed's gradient; an address, its
 * picture's, undefined while it is read and for good when it cannot be.
 */
export function imageTones(url: string | null, seed: string): CoverTones | undefined {
  if (!url) return gradientTones(seed);
  return readTones(url) ?? undefined;
}
