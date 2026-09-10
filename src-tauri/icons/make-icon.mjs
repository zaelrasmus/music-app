/**
 * Draws the app icon.
 *
 * Kept in the repo rather than being a one-off, because an icon that only
 * exists as a PNG is an icon nobody can adjust: the next person who wants the
 * bars a shade thicker has to redraw it by hand. Run it with
 * `bun src-tauri/icons/make-icon.mjs`, then regenerate the set with
 * `bun run tauri icon src-tauri/icons/icon-source.png`.
 *
 * ## The design, and why
 *
 * The app's palette has **zero chroma on every neutral** — that is its whole
 * visual argument, written down at the top of `layout.css`: with no hue in the
 * chrome, the only coloured things on screen are the ones carrying meaning. An
 * icon with a violet gradient would be the first thing to break that, and it
 * would look like every other music app besides. So: near-black tile, one white
 * mark, and white is already what this app means by "primary" — the progress
 * fill, the playing marker.
 *
 * The mark is a **play triangle built out of level bars**. At 512px it reads as
 * an equaliser; at 16px the gaps close up and it reads as a play triangle. That
 * degradation is the point rather than a compromise — the silhouette is a
 * triangle at every size, so it survives being a taskbar button, and it says
 * "this is a player" without a single curve to lose.
 *
 * Drawn by signed-distance fields sampled 4×4 per pixel rather than with a
 * canvas library: it is thirty lines, it has no dependency to keep, and it
 * gives cleaner edges at 1024px than a rasteriser aimed at screens would.
 */
import fs from "fs";
import zlib from "zlib";
import path from "path";

const SIZE = 1024;
/** Samples per axis, per pixel. 16 samples is past the point of visible steps. */
const SS = 4;

// --- colours -------------------------------------------------------------
// Zero chroma, matching the app. The tile lifts very slightly from top to
// bottom so it reads as a surface rather than a hole punched in the desktop --
// the same reasoning the app uses for its own panels.
const TILE_TOP = [0x24, 0x24, 0x26];
const TILE_BOTTOM = [0x12, 0x12, 0x14];
/** `--primary-foreground` in the dark theme: near-white, not pure white. */
const MARK = [0xfa, 0xfa, 0xfa];

// --- geometry ------------------------------------------------------------
/**
 * Corner radius as a fraction of the tile.
 *
 * 0.235 is close to what Windows 11 and macOS use for app tiles. Squarer looks
 * dated; rounder starts to read as a circle at small sizes and loses the
 * distinction between this and a media-key overlay.
 */
const CORNER = 0.235;
/** How much of the tile the mark occupies, leaving optical breathing room. */
const MARK_WIDTH = 0.54;
const MARK_HEIGHT = 0.60;
/** Bars across the triangle. Six keeps a gap visible at 128px. */
const BARS = 6;
/**
 * Bar width as a fraction of the pitch between bar centres.
 *
 * Tuned against the 16px rendition rather than the 1024px one. Below 16px the
 * gaps cannot survive the downsample, so the bars merge -- and the *brightness*
 * of the merged triangle is this number: at 0.62 it averaged to a mid grey and
 * read as a dimmed button, at 0.72 it reads white. The gaps are still open at
 * 48px, which is the smallest size anything renders them at.
 */
const DUTY = 0.72;

/** Signed distance to a rounded rectangle. Negative inside. */
function roundedRect(px, py, cx, cy, halfW, halfH, r) {
  r = Math.min(r, halfW, halfH);
  const qx = Math.abs(px - cx) - (halfW - r);
  const qy = Math.abs(py - cy) - (halfH - r);
  const outside = Math.hypot(Math.max(qx, 0), Math.max(qy, 0));
  return outside + Math.min(Math.max(qx, qy), 0) - r;
}

/**
 * The bars, as rounded rectangles under a triangular envelope.
 *
 * Bar `i` is centred vertically and as tall as the play triangle is at that
 * x — full height at the left edge, tapering to nothing at the point. The last
 * bar is skipped: at the tip the envelope is thinner than the bar is wide, so
 * it would render as a dot detached from the shape.
 */
function bars() {
  const cx = SIZE / 2;
  const cy = SIZE / 2;
  const w = SIZE * MARK_WIDTH;
  const h = SIZE * MARK_HEIGHT;
  const left = cx - w / 2;

  // Nudged right by a fraction of the width. A triangle centred by its
  // bounding box always looks left-heavy, because its visual mass is at the
  // wide end -- the same correction a type designer makes for a caret.
  const shift = w * 0.06;

  const pitch = w / BARS;
  const barW = pitch * DUTY;
  const out = [];

  for (let i = 0; i < BARS - 1; i += 1) {
    const centreX = left + shift + pitch * (i + 0.5);
    // 1 at the left edge, 0 at the point.
    const taper = 1 - (pitch * (i + 0.5)) / w;
    const barH = h * taper;
    if (barH <= barW) continue;

    out.push({ cx: centreX, cy, halfW: barW / 2, halfH: barH / 2, r: barW / 2 });
  }
  return out;
}

// --- draw ----------------------------------------------------------------
const marks = bars();
const tileHalf = (SIZE * 0.94) / 2; // a hair of padding, so corners never clip
const tileR = SIZE * CORNER;
const pixels = Buffer.alloc(SIZE * SIZE * 4);

for (let y = 0; y < SIZE; y += 1) {
  for (let x = 0; x < SIZE; x += 1) {
    let tileHits = 0;
    let markHits = 0;

    for (let sy = 0; sy < SS; sy += 1) {
      for (let sx = 0; sx < SS; sx += 1) {
        const px = x + (sx + 0.5) / SS;
        const py = y + (sy + 0.5) / SS;

        if (roundedRect(px, py, SIZE / 2, SIZE / 2, tileHalf, tileHalf, tileR) <= 0) tileHits += 1;
        for (const m of marks) {
          if (roundedRect(px, py, m.cx, m.cy, m.halfW, m.halfH, m.r) <= 0) {
            markHits += 1;
            break;
          }
        }
      }
    }

    const samples = SS * SS;
    const tileA = tileHits / samples;
    const markA = markHits / samples;

    const t = y / (SIZE - 1);
    const ground = TILE_TOP.map((c, i) => c + (TILE_BOTTOM[i] - c) * t);
    // The mark is composited onto the tile, then the tile's own coverage
    // becomes the alpha -- so the mark can never spill past a rounded corner.
    const rgb = ground.map((c, i) => c + (MARK[i] - c) * markA);

    const at = (y * SIZE + x) * 4;
    pixels[at] = Math.round(rgb[0]);
    pixels[at + 1] = Math.round(rgb[1]);
    pixels[at + 2] = Math.round(rgb[2]);
    pixels[at + 3] = Math.round(tileA * 255);
  }
}

// --- PNG -----------------------------------------------------------------
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body) >>> 0);
  return Buffer.concat([len, body, crc]);
}

const CRC_TABLE = (() => {
  const table = new Int32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c;
  }
  return table;
})();

function crc32(buf) {
  let c = -1;
  for (const byte of buf) c = CRC_TABLE[(c ^ byte) & 0xff] ^ (c >>> 8);
  return c ^ -1;
}

const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(SIZE, 0);
ihdr.writeUInt32BE(SIZE, 4);
ihdr[8] = 8; // bit depth
ihdr[9] = 6; // colour type: RGBA
// 10, 11, 12: deflate, adaptive filtering, no interlace -- all zero.

// One filter byte per row. Filter 0 (none): the image is smooth gradients and
// hard edges, and `up`/`sub` buy little on a file this small.
const raw = Buffer.alloc(SIZE * (SIZE * 4 + 1));
for (let y = 0; y < SIZE; y += 1) {
  raw[y * (SIZE * 4 + 1)] = 0;
  pixels.copy(raw, y * (SIZE * 4 + 1) + 1, y * SIZE * 4, (y + 1) * SIZE * 4);
}

const png = Buffer.concat([
  Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
  chunk("IHDR", ihdr),
  chunk("IDAT", zlib.deflateSync(raw, { level: 9 })),
  chunk("IEND", Buffer.alloc(0)),
]);

const out = path.join(import.meta.dirname, "icon-source.png");
fs.writeFileSync(out, png);
console.log(`wrote ${out} (${SIZE}×${SIZE}, ${(png.length / 1024).toFixed(1)} KB)`);
console.log(`bars drawn: ${marks.length}`);
