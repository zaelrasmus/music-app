# Design lab

A web page that replaces Figma for this app: the desktop and phone UI are
designed in code (Svelte 5 + Tailwind v4) with fake data, then rebuilt
natively in gpui-ce (desktop) and Compose (Android).

**Freedom first.** Design what looks right, even if it is hard to rebuild.
The cost is tracked, not avoided: every non-trivial effect gets a row in
[REPLICATION.md](REPLICATION.md) while you design it.

The lab is a standalone project. It imports nothing from `src/` or
`src-tauri/`; values it needs (the palette) are copied into `tokens.json`.

## Run

```sh
cd design
bun install
bun run dev      # http://localhost:5180 (fixed port, fails if taken)
bun run check    # svelte-check
bun run build    # static build in dist/
```

- **Use Chrome or Edge.** Backdrop blur, `oklch()` and the rest are tuned
  there; other browsers may differ.
- **Transparency is approximate.** A frosted window over a fake wallpaper only
  suggests Mica or Acrylic; the real thing depends on the OS and the native
  toolkit (see REPLICATION.md).

### On a real phone

`bun run dev` serves on the LAN (`vite --host`). Vite prints a `Network:` URL
such as `http://192.168.1.20:5180/`. Open it on a phone on the same network
(Windows may ask to allow Node/Bun through the firewall).

- `?bare` (e.g. `http://192.168.1.20:5180/?bare`) shows the phone app full
  screen, no frame, with the real safe areas (`env(safe-area-inset-*)`).
- A first visit on a screen narrower than 600px starts in bare mode anyway.
  An explicit choice in the lab panel wins from then on.

### The lab panel

Top-right. **Backtick** (the key left of `1`, on any keyboard layout) or the
small flask handle shows and hides it. It switches the stage (Desktop, Phone,
Bare) and the theme (Dark, Light), and shows the current stage's own
settings. Choices persist in `localStorage` (`design-lab:settings`).

The panel and its controls are lab chrome: fixed colours (`--lab-*` in
`src/styles/app.css`), never tokens, so they never blend into the design.

### The desktop stage

A fake desktop: a generated wallpaper (or **Pick image…**, kept in IndexedDB),
the app window, extra windows such as the mini player, and a look-only
taskbar (Windows) or dock (macOS). Looks matter; behaviour is approximate.

- Drag the window by its title bar (the empty top strip, any spot that is
  not a control), resize from edges and corners, double-click to maximize.
  Size presets and **Center** are in the panel. Geometry persists
  (`design-lab:desktop-windows`); **Reset positions** puts everything back.
- **Title bar**: the app draws its own (only the window controls are the
  stage's, over the content); the screen reserves `--lab-titlebar-height`,
  the desktop screen's "Title bar" section's Height (36-72px, default 36),
  grown while a toolbar docks in it. Its other settings (Always / Dynamic,
  Toolbar on scroll, Toolbar tone, Right panel) are the screen's.
- **Material**: Opaque, Mica (the wallpaper blurred and tinted behind the
  window) or Acrylic (blurs whatever is behind, other windows included),
  with Tint and Blur sliders. Screens paint
  `var(--window-surface, var(--background))`; the stage sets it to
  `transparent` for Mica and Acrylic.
- Extra windows come to the front on click, can be closed and reopened from
  the panel, and pinned on top.
- URL parameters set a state for one visit (for screenshots), e.g.
  `?stage=desktop&wallpaper=busy&titlebarHeight=48&material=acrylic&taskbar=1`.
  Also `tint`, `blur`, `extras`, `theme`, `size=1280x800`, `maximized=1`.

### The phone stage

An Android frame (Pixel 8 412×915, Galaxy S24 360×780, small 360×640, large
430×932, or custom) drawn at real CSS px (= dp), fitted to the window or at
100%. The panel's "Phone" section sets the device, rotation, edge-to-edge,
gesture or 3-button navigation, status icons, zoom and an optional second
device. With edge-to-edge on (Android's default since API 35) the app draws
under the bars and `--safe-*` equals their sizes; with it off, the bars sit
outside the app and `--safe-*` is 0. The caption under each phone shows the
current values. Capture URLs: `?stage=phone&device=s24&e2e=0&nav=buttons&rotate=1`
(not saved). The screens also accept `?nowplaying=1` and `?tab=playlists`.

### The screens

Starting points recreated from today's apps, meant to be redesigned freely:
the desktop library and player bar, a mini player, and the Android app's
tabs, docked mini player and full player. One fake player store
(`src/data/player.svelte.ts`) drives all of them, so they stay in sync. The
tracks are the gpui-ce prototype's synthetic library (same generator) and the
covers are the app's `coverGradient`.

### The fullscreen player

A fullscreen player inside the app window, with three modes (lyrics, queue,
visualizer), designed as three directions to compare
(`odd/tasks/fullscreen-player.md`):

- **01 Stage** (`src/screens/fullscreen/stage/`): the references refined.
  Cover and transport on the left, the mode on the right; the Halo
  visualizer around a spinning disc.
- **02 Immersive** (`immersive/`): the content fills the window; one glass
  dock that hides while you watch; three visualizer scenes (Aurora, Nebula,
  Pulse).
- **03 Studio** (`studio/`): an instrument panel: lyric sheet with
  timestamps and an offset, queue table with start times, a rack of
  spectrum, meters, spectrogram, scope and tempo.

Open it from the player bar (the cover or the button on the right) or with
**F**. Inside: **Esc** leaves, **1 / 2 / 3** (or L / Q / V) switch modes,
Space plays or pauses, Left / Right seek 5 s (Shift 15 s), Up / Down change
the volume, M mutes, N / P skip. The lab panel's **Fullscreen** section opens
it, picks the direction and mode, forces a lyrics state (synced, unsynced,
instrumental) and starts playback, which the visualizers need.

URL parameters for one visit: `?fullscreen=lyrics|queue|visualizer`,
`&direction=stage|immersive|studio`, `&playing=1`, `&panel=0` (hide the lab
panel), `&extras=0` (hide the mini player, which a pinned window draws over
the fullscreen player). Immersive also takes `&scene=aurora|nebula|pulse`.

Fake data behind it: `src/data/lyrics.ts` (line-synced only, like the app's
LRC; no word timing), `src/data/analyser.ts` (a beat-locked fake spectrum and
waveform; the real engine has no such feed yet, see REPLICATION.md) and
`src/data/palette.ts` (colours from the cover).

## Tokens

`tokens.json` is the one shared token file: colours (dark and light), radius,
spacing, fonts, font sizes, animation durations and easing curves. Edit it
while `bun run dev` runs and the page updates live, no restart. A JSON or
shape error keeps the last good CSS and shows Vite's error overlay.

How it works: a small Vite plugin (`vite.config.ts`, compiler in
`tools/tokens.ts`) writes `src/styles/tokens.generated.css` (gitignored) at
startup and on every change. `src/styles/app.css` imports it inside Tailwind.
Tokens compile to CSS only; Rust and Kotlin constants wait until a native UI
consumes them.

The theme is `data-theme="dark" | "light"` on `<html>`; Tailwind's `dark:`
variant follows it.

| tokens.json | CSS variable | Tailwind utility |
| --- | --- | --- |
| `color.background` `{ dark, light }` | `--background` (per theme), `--color-background` | `bg-background`, `text-background`, `border-background`... |
| `color.muted-foreground` | `--muted-foreground` | `text-muted-foreground` |
| `vars.tag-bg-l` `{ dark, light }` | `--tag-bg-l` (per theme) | none; use in `oklch(var(--tag-bg-l) ...)` |
| `radius.base` | `--radius` | `rounded-lg` = base |
| `radius.scale.xl: 1.4` | `--radius-xl: calc(var(--radius) * 1.4)` | `rounded-xl` |
| `spacing.unit` | `--spacing` | `p-4` = 4 x unit, `gap-2`, ... |
| `spacing.<name>` (optional) | `--spacing-<name>` | `p-<name>`, `w-<name>`, ... |
| `font.sans`, `font.mono` | `--font-sans`, `--font-mono` | `font-sans` (default), `font-mono` |
| `font.size.sm` `{ size, lineHeight }` | `--text-sm`, `--text-sm--line-height` | `text-sm` |
| `motion.duration.base` | `--transition-duration-base` | `duration-base` |
| `motion.easing.standard` | `--ease-standard` | `ease-standard` |
| `motion.default` `{ duration, easing }` | `--default-transition-duration`, `--default-transition-timing-function` | used by `transition`, `transition-colors`... |

Rules: names are lowercase with dashes; keys starting with `$` are notes and
ignored; every colour and every `vars` entry needs both `dark` and `light`.
Adding a colour adds its utilities. All theme-independent variables stay on
`:root`, so hand-written CSS can use `var(--ease-standard)` too.

## Folders and owners

| Path | What | Owner |
| --- | --- | --- |
| `src/lab/` | Lab shell: settings, toolbar, toolbar-section API (`controls.svelte.ts`), control primitives (`ui/`), shared types | T1 (scaffold) |
| `src/stages/desktop/` | Fake desktop: wallpapers, windows, title bars, materials, extra windows | T2 |
| `src/stages/phone/` | Phone frame: status bar, cutout, gesture bar, safe areas | T3 |
| `src/screens/` | The designs: `desktop/DesktopApp`, `desktop/MiniPlayer`, `phone/PhoneApp` | T4 |
| `src/screens/fullscreen/` | Fullscreen player: shell, lab section, one folder per direction | fullscreen-player |
| `src/data/` | Fake data for the screens | T4 |
| `src/App.svelte` | Wires stages to screens | T1 |
| `tokens.json`, `tools/` | Tokens and their compiler | T1, then whoever designs |
| `REPLICATION.md` | Replication log | whoever designs |

### Contracts

- **Desktop stage** `DesktopStage.svelte`: props
  `{ children: Snippet; extras?: ExtraWindow[] }` (`ExtraWindow` in
  `src/lab/types.ts`: `{ id, title, width, height, content: Snippet }`).
  **Title bar:** the stage overlays only the window controls on top of the
  content and sets `--lab-titlebar-height` (`titlebar.height` in
  `src/stages/desktop/titlebar.svelte.ts`: the user's 36-72px, or the
  screen's `titlebar.floor` when that is more) on the content, so the screen
  can reserve that space.
  **Material:** it also sets `--window-surface` on the content:
  `var(--background)` when opaque, `transparent` for Mica and Acrylic.
- **Phone stage** `PhoneStage.svelte`: props `{ children: Snippet }`. Sets
  `--safe-top`, `--safe-bottom`, `--safe-left`, `--safe-right` on the content
  container. Bare mode sets them from `env(safe-area-inset-*)`.
- **Screens** fill their container. `DesktopApp` paints
  `var(--window-surface, var(--background))` and reserves
  `var(--lab-titlebar-height)` at the top; `PhoneApp` pads with `--safe-*`.
  Avoid static `id`s: the phone stage can render the screen twice.
- **Toolbar section** (stages): `const controls = useLabControls()` during
  init, then `controls.set(snippet)` on mount; cleared on destroy. Build the
  snippet from `Section`, `Segmented`, `Select`, `Toggle`, `Slider`
  (`src/lab/ui`).
