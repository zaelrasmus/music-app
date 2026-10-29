# Feature: design-lab

A web-only design lab that replaces Figma: design the desktop and phone UI in
code, with fake data, then rebuild it in gpui-ce and Compose. **Status:
first version closed 2026-10-29, merged into `main` by fast-forward.** Branch: `experiment/native-ui` (shared with
`odd/tasks/gpui-ce-prototype.md`). Code: `design/`, a standalone Vite +
Svelte 5 project with its own `package.json` (bun); it imports nothing from
`src/` or `src-tauri/`.

## Specs

- S1 Freedom. User: "The idea of the lab its for freedom. So even if i build
  something its not easily replicate in kotlin or gpui. But its still
  possible, im commited with the effort for that."
- S2 Web only. User: "Actually, i think its fair make entire the web and drop
  tauri, with native windows i mean the looks of the title bar, but behaviour
  its not neccesary, its just the looks, transparency its a exception. But
  extra windows also can be replicated in the browser"
- S3 Both form factors. User: "i found more intuitive using web technologies
  than figma, and this applies when designing the UI and looks for phone and
  desktop versions."
- S4 Contents, accepted proposal: "The lab would be a new `design/` folder
  with Vite and Svelte, fake data, the fake-desktop shell, a phone frame, the
  shared `tokens.json`, and the replication log."
- S5 Shell, accepted proposal:
  - "**Fake desktop.** The lab page shows a wallpaper image (Windows, macOS or
    any image) as the desktop, and your app window sits on top of it."
  - "**Transparent and frosted window.** Give that window a semi-transparent
    background with `backdrop-filter: blur(...)`. Against the wallpaper this
    looks like Mica or Acrylic, and you can switch wallpapers to test light
    and dark backgrounds."
  - "**Title bar.** Draw it as part of the design: custom buttons, or a mock
    of Windows or macOS controls."
  - "**Extra windows** (mini player, pop-ups): draw them as floating,
    draggable panels on the same fake desktop."
  - "**Phone.** Use the same page with a phone frame, plus `vite --host` to
    try it on your real phone."
  - "**Use Chrome or Edge.**" and "**Treat the transparency as approximate.**"
- S6 Replication log, accepted proposal: "Keep a **replication log** in the
  lab. For every non-trivial effect you design, write one line covering: the
  effect; how GPUI will build it (existing API / patch needed); how Compose
  will build it (existing API / library / custom); the fallback, if any."
- S7 Tokens, accepted proposal: "**One shared token file** (for example
  `design/tokens.json`) for colors, spacing, corner radius, font sizes,
  animation durations and easing curves."

## Tasks

- [x] T1 (S2, S4, S6, S7) Scaffold `design/`: Vite + Svelte 5 + TS + Tailwind
      v4 + Inter + lucide, `dev` served with `--host`; `tokens.json` compiled
      to CSS variables with live reload; stage switch (desktop / phone / bare)
      and the snippet contract the stages and screens plug into;
      `REPLICATION.md` seeded from the gpui-ce findings. Route: worker
      mvriwfzw-1-hf8a. Check: `bun run check` 0 errors 0 warnings, `bun run
      build` ok (parent re-ran both); live token reload proven on one server
      process; `design/.lab-shots/desktop.png` (parent viewed). Not captured:
      phone stage, light theme. Commit: see `git log` (feat(design): scaffold
      the design lab)
- [x] T2 (S2, S5) Desktop stage: wallpapers, draggable and resizable main
      window, title bar styles, window materials, extra floating windows.
      Route: worker mvrjfj8q-2-j8rb, stopped by the usage limit, resumed as
      mvu0ddtt-1-iq6s. Check: `bun run check` 0/0; captures
      `design/.lab-shots/t2-*.png` (parent viewed acrylic and custom+mica:
      T4 screen shows through, custom strip reserved). Not verified: drag,
      resize, z-order, picked image, persistence reloads. Commit: see
      `git log` (feat(design): fake desktop stage)
- [x] T3 (S3, S5) Phone stage: device frame, status bar, cutout, gesture bar,
      safe areas, bare mode for a real phone. Route: worker mvrjfj8z-3-a9n2
      (also `?stage=` in `lab/settings.svelte.ts`). Check: `bun run check` 0/0;
      captures `design/.lab-shots/t3-*.png` (parent viewed landscape); URL
      params are not saved. Not verified: light theme, panel interactions,
      real phone. Commit: see `git log` (feat(design): Android phone stage)
- [x] T4 (S1, S3, S4) Starting screens with fake data: desktop library and
      player bar, phone library, mini player and now playing. Route: worker
      mvrjfj97-4-96qr. Check: `bun run check` 0/0; generator parity with
      tracks.rs over all 10,000 tracks (same SHA-1 from TS and Python);
      `cover.ts` copied from `src/lib/cover.ts`; captures `t4-desktop.png`,
      `t4-phone-stage.png` (parent viewed). Not verified: hover, sheet motion,
      ticking, light theme. Differences from the apps: phone uses gradient
      covers and playing bars, static sort pills, 300 of 10,000 rows rendered.
      Commit: see `git log` (feat(design): starting screens with fake data)

## Log

- L1 User (2026-10-27): "start the lab"
- L2 Decision: tokens compile to CSS only for now. Generating Rust and Compose
  constants from `tokens.json` was proposed earlier but is not in S4; it
  waits until the gpui-ce or Compose UI actually consumes the tokens.
- L3 Decision: no downloaded wallpapers or images. Wallpapers are generated
  (CSS gradients) and the user can pick their own image from disk.
- L4 Integration (2026-10-29): REPLICATION.md gains the rows reported by T2,
  T3 and T4; README.md gains the desktop, phone and screens sections and the
  `--window-surface` contract; `vite.config.ts` stops watching `.lab-shots`
  (EBUSY noise from the capture profiles). `bun run check` 0/0, `bun run
  build` ok. Feature closed for this first version.
