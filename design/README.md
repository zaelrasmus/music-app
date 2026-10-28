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
| `src/data/` | Fake data for the screens | T4 |
| `src/App.svelte` | Wires stages to screens | T1 |
| `tokens.json`, `tools/` | Tokens and their compiler | T1, then whoever designs |
| `REPLICATION.md` | Replication log | whoever designs |

### Contracts

- **Desktop stage** `DesktopStage.svelte`: props
  `{ children: Snippet; extras?: ExtraWindow[] }` (`ExtraWindow` in
  `src/lab/types.ts`: `{ id, title, width, height, content: Snippet }`).
  **Title bar:** Windows- or macOS-style title bars are drawn by the stage
  above the content. In the "custom" style the stage overlays only the window
  controls on top of the content and sets `--lab-titlebar-height: 36px` on the
  content, so the screen can reserve that space; in other styles the variable
  is `0px`.
- **Phone stage** `PhoneStage.svelte`: props `{ children: Snippet }`. Sets
  `--safe-top`, `--safe-bottom`, `--safe-left`, `--safe-right` on the content
  container. Bare mode sets them from `env(safe-area-inset-*)`.
- **Screens** fill their container. `DesktopApp` reserves
  `var(--lab-titlebar-height)` at the top; `PhoneApp` pads with `--safe-*`.
- **Toolbar section** (stages): `const controls = useLabControls()` during
  init, then `controls.set(snippet)` on mount; cleared on destroy. Build the
  snippet from `Section`, `Segmented`, `Select`, `Toggle`, `Slider`
  (`src/lab/ui`).
