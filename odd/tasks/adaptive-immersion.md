# Adaptive colour: more immersion

With adaptive colour on, the playing song's colour also touches text and
hover states, slightly, so the app feels immersed in what is playing.
Design first, then build.

## Specs

- **S1 The idea.** User: "for the final, i want to add more immersive colors
  or elements when adaptive colors are on." Then: "I was expecting changing
  slightly color font or hovering color to add more immersion. What you
  think?"
- **S2 Readability first.** Tinted text keeps WCAG AA on every surface it
  sits on; primary text stays near-white (only secondary text, labels and
  hover/selected fills take the colour); a grey cover changes nothing, as
  today.
- **S3 Design first.** User chose "Design directions first": two or three
  immersion levels on the design canvas, on the real layout.
- **S5 Chosen: Steeped.** User handoff: "Implement the design artboard
  design/adaptive-immersion/03-steeped.html ... Title: Steeped. Tradeoff:
  Most immersive: every grey leans to the cover like a generated theme;
  loses the neutral ground, so tags, the offline signal and red stop
  standing out, and each song change shifts all the chrome. Implement it in
  the project's real stack. Use the artboard as the visual spec". Built as
  a new adaptive colour level after Ambient (Settings → Appearance →
  Adaptive colour: Off / Accents / Ambient / Immersive), so today's levels
  stay as they are; it includes Ambient.
- **S4 Revisits refresh S45d** (`odd/tasks/desktop-ui-refresh.md:812`,
  "Layer 3 skipped (L98): no colour on body text, selection / focus"): the
  user now asks for colour in text and hover; the design shows how far.

## Tasks

| ID | Specs | Route | Commit |
|---|---|---|---|
| T1 | S1-S4 | worker (design) | this commit |
| T2 | S1, S2, S4, S5 | worker | |

## Log

- **L1** (2026-11-26) User: "i tried and its good. Good job, for the final,
  i want to add more immersive colors or elements when adaptive colors are
  on. You undersant me?" Asked where; user: "I was expecting changing
  slightly color font or hovering color to add more immersion. What you
  think?" and chose design directions first.
- **L2** Today (`src/lib/adaptive.svelte.ts`): levels `off`, `accents`
  (Layer 1: seek, volume, playing bars, rhythm, lyrics spotlight, EQ),
  `ambient` (Layer 2: player bar wash, right panel tint); Intensity 0-100;
  colour lifted to OKLCH L >= 0.72; Layer 3 (text, selection, focus,
  toggles, Play, window background) kept neutral by S45d.
- **L3** (2026-11-26) T1: design directions in `design/adaptive-immersion/`
  (1280 x 800, whole window, dark by default): `01-whisper.html` (only
  secondary text and hover/selected fills lean toward the colour),
  `02-glow.html` (as Whisper, plus the playing title, current sidebar item,
  links and focus rings in the colour, lifted for AA), `03-steeped.html`
  (every grey leans toward the hue, like a theme from the cover). Each has
  the 4 swatches, Intensity, Theme, Show hover/focus, a contrast readout and
  Copy as prompt; AA at the defaults for every swatch and theme, and the
  near-grey swatch equals Intensity 0 (today's tokens).
- **L4** (2026-11-26) The user chose `design/adaptive-immersion/03-steeped.html`
  (Steeped) through the canvas handoff; Whisper and Glow stay as
  alternatives. The parent builds it as a new level after Ambient (S5),
  which the user had not ruled on: it keeps today's levels unchanged.
