import type { Oklch } from "$lib/fullscreen/palette";

/**
 * Immersive's colour maths (adaptive immersion T2, S5): the theme's neutral
 * tokens steeped in the playing cover's hue, as the chosen artboard
 * `design/adaptive-immersion/03-steeped.html` computes them (its `P`,
 * `compute()` and `ensure()`). Pure: no DOM, so it can be tested on its own;
 * `useAdaptiveColour` publishes the result on the document root.
 *
 * Steeped, at Intensity 100 (`t` 1; lower scales every lean toward today's
 * neutrals, 0 is today's tokens):
 * - Surfaces: the ground, sidebar, title bar, cards and popovers keep their
 *   lightness and take OKLCH C `STEEP_BG` of the hue.
 * - Primary text: near-white (near-black in light) at C `STEEP_FG`.
 * - Muted text, icons, labels and the title bar's text: C `SECONDARY`.
 * - Borders, inputs and hairlines: their ink mixed `STEEP_BORDER` toward the
 *   colour, at their own alpha.
 * - Hover, playing, current and selected fills (`--accent`, `--sidebar-accent`,
 *   and the components' `bg-fill-*` / `bg-select-*` fills through `--fill-ink`,
 *   `--select-ink` and `--fill-boost`): the colour is their ink and their
 *   alpha grows by `FILL_BOOST`.
 * Play (`--primary`), the focus ring, destructive, `--signal`, the tag
 * colours, `--muted` / `--secondary` (slider tracks) and the charts stay.
 *
 * Every tinted text is lifted (`ensure`): its lightness moves away from its
 * ground 0.01 at a time until it has 4.5:1 on the worst surface it sits on,
 * those surfaces drawn as the artboard draws them (its fills at their grown
 * alpha, the Ambient tint and wash at full) plus the cards and popovers, and
 * the app's fills the artboard does not draw (a toolbar control pressed or
 * open, a card's and a menu item's hover).
 *
 * Each part can be switched off (Fine-tune, S6): its tokens are then not
 * returned, so the stylesheet's apply, and the remaining text is lifted
 * against what is really drawn.
 */

export type Theme = "dark" | "light";

/** Steeped's parts, each on or off in Fine-tune. */
export type ImmersionPart = "surfaces" | "primary" | "muted" | "borders" | "fills";
export type ImmersionParts = Record<ImmersionPart, boolean>;
export const IMMERSION_PARTS: ImmersionPart[] = ["surfaces", "primary", "muted", "borders", "fills"];

/** The tokens each part overrides; the names `src/routes/layout.css` declares (and registers). */
export const PART_TOKENS: Record<ImmersionPart, string[]> = {
  surfaces: ["--background", "--sidebar", "--titlebar", "--card", "--popover"],
  primary: [
    "--foreground",
    "--card-foreground",
    "--popover-foreground",
    "--secondary-foreground",
    "--accent-foreground",
    "--sidebar-foreground",
    "--sidebar-accent-foreground",
  ],
  muted: ["--muted-foreground", "--titlebar-foreground"],
  borders: ["--border", "--input", "--sidebar-border"],
  fills: ["--accent", "--sidebar-accent", "--fill-ink", "--select-ink", "--fill-boost"],
};

/** Every token Immersive may override. */
export const IMMERSIVE_TOKENS: string[] = IMMERSION_PARTS.flatMap((part) => PART_TOKENS[part]);

/** The artboard's Steeped parameters (`P`). */
const STEEP_BG = 0.018;
const STEEP_FG = 0.012;
/** Secondary text's chroma, at the muted grey's own lightness. */
const SECONDARY = 0.06;
const STEEP_BORDER = 0.6;
/** How much of the colour the fills mix into their ink. */
const FILL_SHARE = 1;
/** How much the fills' alpha grows (0.75: a 4% hover becomes 7%). */
const FILL_BOOST = 0.75;

/** Layer 2's strengths at Intensity 100, as fractions (`BAR_WASH`, `PANEL_TINT` in `adaptive.svelte.ts`). */
const BAR_WASH = 0.06;
const PANEL_TINT = 0.05;

/** What text needs (WCAG AA), and a focus ring. */
const TEXT_AA = 4.5;
const RING_AA = 3;

type ThemeTokens = {
  bg: number;
  card: number;
  popover: number;
  fg: number;
  accentFg: number;
  secondaryFg: number;
  muted: number;
  titlebar: number;
  primary: number;
  ring: number;
  /** The borders' and the accent fills' ink: white on dark, black on light. */
  borderL: number;
  borderA: number;
  inputA: number;
  sidebarBorderA: number;
  accentA: number;
  sidebarAccentA: number;
  /** Which way a lift moves text: lighter on dark, darker on light. */
  dir: 1 | -1;
  /** The colour as an ink: the code's floor on dark; on light drawn darker so it can sit under text. */
  inkL: (l: number) => number;
};

/** The lightness (C 0) and alpha of the neutrals: `src/routes/layout.css` `:root` and `.dark`. */
const THEMES: Record<Theme, ThemeTokens> = {
  dark: {
    bg: 0.115,
    card: 0.185,
    popover: 0.19,
    fg: 0.97,
    accentFg: 0.98,
    secondaryFg: 0.97,
    muted: 0.63,
    titlebar: 0.66,
    primary: 0.98,
    ring: 0.98,
    borderL: 1,
    borderA: 0.1,
    inputA: 0.14,
    sidebarBorderA: 0.09,
    accentA: 0.07,
    sidebarAccentA: 0.08,
    dir: 1,
    inkL: (l) => Math.max(l, 0.72),
  },
  light: {
    bg: 0.975,
    card: 1,
    popover: 1,
    fg: 0.16,
    accentFg: 0.16,
    secondaryFg: 0.22,
    muted: 0.5,
    titlebar: 0.45,
    primary: 0.16,
    ring: 0.16,
    borderL: 0,
    borderA: 0.11,
    inputA: 0.14,
    sidebarBorderA: 0.09,
    accentA: 0.05,
    sidebarAccentA: 0.06,
    dir: -1,
    inkL: (l) => Math.min(l, 0.55),
  },
};

type Rgb = [number, number, number];

/** One tinted text's contrast on its worst surface. */
export type ContrastCheck = {
  name: string;
  colour: Oklch;
  ratio: number;
  need: number;
  /** The surface it is worst on. */
  at: string;
  /** How far its lightness was moved to reach `need`. */
  lift: number;
};

export type ImmersiveTheme = {
  /** Token name to its value, for the parts switched on. */
  tokens: Record<string, string>;
  checks: ContrastCheck[];
};

/**
 * The tokens Immersive publishes for a cover colour (`adaptive.colour`, already
 * lifted and never near grey), a theme, an Intensity (0-100) and the parts on.
 */
export function steeped(colour: Oklch, theme: Theme, intensity: number, parts: ImmersionParts): ImmersiveTheme {
  const T = THEMES[theme];
  const t = Math.min(Math.max(intensity, 0), 100) / 100;
  const h = colour.h;
  const grey = (l: number): Oklch => ({ l, c: 0, h });
  const surface = (l: number): Oklch => ({ l, c: parts.surfaces ? STEEP_BG * t : 0, h });

  // The colour as the fills' ink; with fills off they draw what they draw today.
  const fillT = parts.fills ? t : 0;
  const ink: Oklch = { l: T.inkL(colour.l), c: colour.c, h };
  const grow = 1 + FILL_BOOST * fillT;

  const bg = surface(T.bg);
  const card = surface(T.card);
  const popover = surface(T.popover);
  const fg: Oklch = { l: T.fg, c: parts.primary ? STEEP_FG * t : 0, h };
  const bgR = rgbOf(bg);
  const fgR = rgbOf(fg);
  const fillR = rgbOf(mix(fg, ink, FILL_SHARE * fillT));
  const selR = rgbOf(mix(grey(T.primary), ink, FILL_SHARE * fillT));
  const accentR = rgbOf(mix(grey(T.borderL), ink, FILL_SHARE * fillT));
  const glowR = rgbOf(colour);
  const borderR = rgbOf(mix(grey(T.borderL), ink, STEEP_BORDER * t));

  // The surfaces, opaque, as the browser composites them (the artboard's, plus cards and popovers).
  const S: Record<string, Rgb> = {};
  S.ground = bgR;
  S.card = rgbOf(card);
  S.popover = rgbOf(popover);
  S.popoverHover = over(S.popover, accentR, T.accentA * grow);
  S.rowHover = over(bgR, fillR, 0.04 * grow);
  S.rowPlay = over(bgR, fillR, 0.055 * grow);
  S.rowSel = over(bgR, selR, 0.1 * grow);
  S.navHover = over(bgR, fillR, 0.05 * grow);
  S.navCurrent = over(bgR, fillR, 0.09 * grow);
  S.btnFill = over(bgR, fgR, 0.08);
  S.btnHover = over(bgR, fillR, 0.12 * grow);
  S.btnOpen = over(bgR, fillR, 0.16 * grow);
  S.cardHover = over(bgR, fillR, 0.06 * grow);
  S.menuHover = over(S.popover, fillR, 0.06 * grow);
  const panel = over(bgR, fgR, 0.03);
  S.panelTop = over(panel, glowR, PANEL_TINT * t);
  S.panelFoot = over(panel, glowR, (PANEL_TINT / 2) * t);
  S.qHover = over(S.panelTop, fillR, 0.06 * grow);
  S.tabOn = over(S.panelTop, fillR, 0.1 * grow);
  S.barWash = over(bgR, glowR, BAR_WASH * t);
  const pick = (...names: string[]): [string, Rgb][] => names.map((n) => [n, S[n]]);

  const checks: ContrastCheck[] = [];
  const lift = (name: string, lch: Oklch, surfaces: [string, Rgb][], need = TEXT_AA): Oklch => {
    const fixed = ensure(lch, surfaces, need, T.dir);
    checks.push({ name, colour: fixed.lch, need, lift: fixed.lift, ...worst(rgbOf(fixed.lch), surfaces) });
    return fixed.lch;
  };

  const tokens: Record<string, string> = {};

  if (parts.surfaces) {
    tokens["--background"] = css(bgR);
    tokens["--sidebar"] = css(bgR);
    tokens["--titlebar"] = css(bgR);
    tokens["--card"] = css(S.card);
    tokens["--popover"] = css(S.popover);
  }

  const primarySurf = pick(
    "ground",
    "card",
    "popover",
    "popoverHover",
    "rowHover",
    "rowPlay",
    "rowSel",
    "navHover",
    "navCurrent",
    "btnFill",
    "btnHover",
    "btnOpen",
    "cardHover",
    "menuHover",
    "panelTop",
    "qHover",
    "tabOn",
    "barWash",
  );
  if (parts.primary) {
    const text = css(rgbOf(lift("Primary", fg, primarySurf)));
    tokens["--foreground"] = text;
    tokens["--card-foreground"] = text;
    tokens["--popover-foreground"] = text;
    tokens["--sidebar-foreground"] = text;
    const accentFg = css(rgbOf(lift("Primary on accent", { ...fg, l: T.accentFg }, primarySurf)));
    tokens["--accent-foreground"] = accentFg;
    tokens["--sidebar-accent-foreground"] = accentFg;
    tokens["--secondary-foreground"] = css(rgbOf(lift("Secondary button", { ...fg, l: T.secondaryFg }, primarySurf)));
  }

  if (parts.muted) {
    const secSurf = pick(
      "ground",
      "card",
      "popover",
      "popoverHover",
      "rowHover",
      "rowPlay",
      "rowSel",
      "navHover",
      "navCurrent",
      "btnFill",
      "btnHover",
      "btnOpen",
      "cardHover",
      "menuHover",
      "panelTop",
      "panelFoot",
      "qHover",
      "tabOn",
      "barWash",
    );
    tokens["--muted-foreground"] = css(rgbOf(lift("Muted", { l: T.muted, c: SECONDARY * t, h }, secSurf)));
    tokens["--titlebar-foreground"] = css(
      rgbOf(lift("Title bar", { l: T.titlebar, c: SECONDARY * t, h }, pick("ground", "navHover"))),
    );
  }

  if (parts.borders) {
    tokens["--border"] = css(borderR, T.borderA);
    tokens["--input"] = css(borderR, T.inputA);
    tokens["--sidebar-border"] = css(borderR, T.sidebarBorderA);
  }

  if (parts.fills) {
    tokens["--accent"] = css(accentR, T.accentA * grow);
    tokens["--sidebar-accent"] = css(accentR, T.sidebarAccentA * grow);
    // The components' fills keep their alpha in the class; the ink and the boost come from here.
    tokens["--fill-ink"] = css(fillR);
    tokens["--select-ink"] = css(selR);
    tokens["--fill-boost"] = String(+grow.toFixed(4));
  }

  // The focus ring stays today's (Steeped keeps it); checked on what now lies under it.
  const ringSurf = pick("ground", "rowSel", "btnFill");
  checks.push({ name: "Focus ring", colour: grey(T.ring), need: RING_AA, lift: 0, ...worst(rgbOf(grey(T.ring)), ringSurf) });

  return { tokens, checks };
}

// ==== Colour maths (OKLab to sRGB, as the artboard and `$lib/fullscreen/palette`) ====

function encode(x: number): number {
  const v = Math.min(1, Math.max(0, x));
  return Math.round((v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055) * 255);
}

function decode(v: number): number {
  const s = v / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function linear({ l, c, h }: Oklch): Rgb {
  const r = (h * Math.PI) / 180;
  const a = c * Math.cos(r);
  const b = c * Math.sin(r);
  const L = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const M = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const S = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
  return [
    4.0767416621 * L - 3.3077115913 * M + 0.2309699292 * S,
    -1.2684380046 * L + 2.6097574011 * M - 0.3413193965 * S,
    -0.0041960863 * L - 0.7034186147 * M + 1.707614701 * S,
  ];
}

function inGamut(v: Rgb): boolean {
  return v.every((x) => x >= -1e-4 && x <= 1 + 1e-4);
}

/** sRGB 0-255; out of gamut, chroma is reduced (hue and lightness kept). */
export function rgbOf(lch: Oklch): Rgb {
  let v = linear(lch);
  if (!inGamut(v)) {
    let lo = 0;
    let hi = lch.c;
    for (let k = 0; k < 24; k++) {
      const m = (lo + hi) / 2;
      if (inGamut(linear({ ...lch, c: m }))) lo = m;
      else hi = m;
    }
    v = linear({ ...lch, c: lo });
  }
  return v.map(encode) as Rgb;
}

function toLab({ l, c, h }: Oklch): Rgb {
  return [l, c * Math.cos((h * Math.PI) / 180), c * Math.sin((h * Math.PI) / 180)];
}

/** `color-mix(in oklab, a, b t)`. */
function mix(a: Oklch, b: Oklch, t: number): Oklch {
  const A = toLab(a);
  const B = toLab(b);
  const m = A.map((x, k) => x + (B[k] - x) * t);
  return { l: m[0], c: Math.hypot(m[1], m[2]), h: ((Math.atan2(m[2], m[1]) * 180) / Math.PI + 360) % 360 };
}

/** An ink at an alpha over an opaque surface, as the browser blends it (sRGB). */
function over(base: Rgb, ink: Rgb, a: number): Rgb {
  return base.map((x, k) => Math.round(x * (1 - a) + ink[k] * a)) as Rgb;
}

function luminance([r, g, b]: Rgb): number {
  return 0.2126 * decode(r) + 0.7152 * decode(g) + 0.0722 * decode(b);
}

/** The WCAG contrast ratio of two opaque colours. */
export function contrast(x: Rgb, y: Rgb): number {
  const a = luminance(x);
  const b = luminance(y);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

function css(rgb: Rgb, a = 1): string {
  return `rgb(${rgb[0]} ${rgb[1]} ${rgb[2]}${a < 1 ? ` / ${+(a * 100).toFixed(2)}%` : ""})`;
}

/** A colour's worst ratio over its surfaces, and which surface. */
function worst(rgb: Rgb, surfaces: [string, Rgb][]): { ratio: number; at: string } {
  let ratio = Infinity;
  let at = "";
  for (const [name, s] of surfaces) {
    const v = contrast(rgb, s);
    if (v < ratio) {
      ratio = v;
      at = name;
    }
  }
  return { ratio, at };
}

/** Moves a tinted ink's lightness away from its ground, 0.01 at a time, until it meets `need` on every surface. */
function ensure(lch: Oklch, surfaces: [string, Rgb][], need: number, dir: 1 | -1): { lch: Oklch; lift: number } {
  let x = { ...lch };
  let lift = 0;
  while (worst(rgbOf(x), surfaces).ratio < need && lift < 0.6) {
    x = { ...x, l: Math.min(0.99, Math.max(0, x.l + dir * 0.01)) };
    lift += 0.01;
  }
  return { lch: x, lift };
}
