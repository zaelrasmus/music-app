# Feature: gpui-migration

Replace the desktop UI (Tauri + Svelte webview) with a native gpui-ce UI that
drives `music-core` directly. **Status: planned 2026-10-29, not started.**
To start in a new session from `main`; read this whole document first, then
`odd/tasks/gpui-ce-prototype.md` (evidence) and `odd/tasks/design-lab.md`
(design source). Android is out of scope: it stays Kotlin/Compose.

## Specs

- S1 Go-ahead. User (2026-10-29): "So we confirm GPUI is viable, but the
  migration i wanna do it in another session."
- S2 Desktop only. Decided in the research session: "Kotlin stays on Android.
  GPUI vs. Tauri is a **desktop-only** decision."
- S3 Base, accepted decision: "**Decision: gpui-ce.** Use it as the base you
  vendor, and treat Sonora's fork as a source of specific patches you can
  port." Pin: `gpui = { package = "gpui-ce", version = "=0.3.0" }   # exact
  pin, as in Lumen's I-6`; "**Start without the vendor folder.** Add it the
  day you write your first patch, as Lumen did."
- S4 Patches from Sonora, accepted: "Port one only after a prototype proves
  you need it. Never port it in advance." Candidates: paint-only transforms
  (`layer_translate`/`layer_scale`), text shadow, memory trimming. Apache-2.0
  fork only; Sonora's app code is GPL-3.0 and must not be copied.
- S5 Design source: the lab (`design/`) is where the UI is designed; the
  native UI reproduces it from `design/tokens.json` and `design/REPLICATION.md`
  (S1 of design-lab: "freedom", the user commits to the replication effort).

## Evidence (from gpui-ce-prototype, `## Results`)

Same 10,000 tracks, matched views, release builds, one run each:
gpui-ce 66 MB private idle vs Tauri 257 MB (Tauri's app process is 16.6 MB,
the rest is WebView2); 71 vs 527 MB after scrolling; CPU while scrolling
3.4 % vs 12.3 %; gpui-ce frame draw p99 4.5 ms, max 6.9 ms. Feel of hover and
transitions was judged by the user live ("everyhting its good").

Known gpui-ce limits (all logged in `design/REPLICATION.md`):
- opacity < 1 disables `backdrop_blur`; animate blur radius and tint instead;
- `backdrop_filter` is not transitionable; use `with_animation`;
- no paint-only transforms (scale via size transition, or port Sonora's
  `layer_scale`, S4);
- gradient stops are sRGB `Hsla`: out-of-gamut oklch covers shift colour;
- Windows renders media glyphs as emoji or boxes: ship lucide SVG assets;
- opacity < 1 costs an offscreen group per element: reveal by colour alpha;
- unset opacity transitions from 0; mounting cannot fade in with
  `.transitions()` alone.

## What exists today

- `src-tauri/core` (`music-core`): all domain logic, no Tauri dependency,
  enforced by `src-tauri/tests/architecture.rs` and `frontend_boundary.rs`.
  Ports the UI implements: `EventSink` (`core/src/events.rs:54`) and
  `PlayerEvents` (`core/src/player.rs:440`).
- `src-tauri/src/shell`: the Tauri adapter, ~2,200 lines; **120
  `#[tauri::command]`s** in 23 modules under `shell/commands/`, events in
  `shell/events.rs`, startup wiring in `src-tauri/src/lib.rs` (paths, db
  init, legacy settings import, preferences, scan lock, dev data,
  `MUSIC_APP_DATA_DIR` override).
- `src/`: the Svelte UI, 74 components, ~17,300 lines, 62 generated TS
  bindings in `src/lib/bindings`.
- Precedent for a second shell: `android/rust` (`music-ffi`) wraps the same
  core for Kotlin. A gpui-ce shell is a third adapter of the same shape, but
  in-process Rust: it calls the core's async functions directly, no FFI.
- Tauri features the new shell must replace (`src-tauri/tauri.conf.json`,
  `src-tauri/Cargo.toml`):
  - frameless window with custom title bar (`decorations: false`), 1180x760,
    min width 720 -> gpui-ce `TitlebarOptions { appears_transparent: true }`
    plus `.window_control_area(...)` (see REPLICATION.md row);
  - asset protocol for covers (`$APPDATA/covers/*`) -> `img()` from a file
    path (to check: cache and decode cost for many covers);
  - `externalBin` sidecars (ffmpeg, yt-dlp) -> the core resolves them through
    `AppPaths`; the new build must ship and locate them (to check);
  - `tauri-plugin-dialog` -> gpui-ce path prompts (to check API);
  - `tauri-plugin-opener` -> gpui-ce open URL / reveal (to check);
  - `tauri-plugin-store` (`settings.json`, imported once by
    `shell/legacy_settings.rs`) -> keep the import, drop the store;
  - installer and updater: the core has `updater.rs`; bundling was done by
    `tauri build` -> needs a new packaging path (high risk, item 5).

## Plan (to be confirmed at the start of the migration session)

Strategy: build the native shell **alongside** Tauri until it reaches
parity, screen by screen; remove Tauri only at the end. Each step is a
reviewable slice (~400 lines); chained PRs if the user wants PRs.

- P1 New crate `src-tauri/desktop` (or a top-level `desktop/`; decide, D1)
  depending on `music-core` by path, gpui-ce pinned `=0.3.0`. Opens a window
  with the core initialised exactly as `lib.rs` does (paths, db, preferences,
  `MUSIC_APP_DATA_DIR`). Toolchain: gpui-ce needs Rust 1.95 (D2).
- P2 Theme module generated from `design/tokens.json` (tokens -> Rust
  constants), so the lab and the native UI share one source (design-lab L2
  deferred this to "when the gpui-ce UI consumes the tokens": now).
- P3 Event plumbing: implement `EventSink` and `PlayerEvents` for gpui
  entities (core events -> `cx.notify()`), on the core's tokio runtime.
- P4 Library view + player bar (port of the prototype, real data), virtualised
  with `uniform_list`, real covers.
- P5 Playback controls end to end (play, seek, queue, volume, shuffle,
  repeat), media keys (`souvlaki` already in the core).
- P6 Remaining screens in the order the user uses them (search, playlists,
  queue, history, lyrics, settings sections, downloads, providers), each
  replacing its Tauri commands with direct core calls.
- P7 Window chrome: custom title bar, materials if designed in the lab,
  mini player window (`WindowKind::Floating`).
- P8 Packaging: sidecars, installer, updater (high risk, own slice, needs the
  user's decisions on installer technology).
- P9 Remove Tauri: delete `src-tauri/src/shell`, `src/`, the Tauri config
  and JS toolchain, update the architecture tests and README.

## Open decisions for the user

- D1 Where the native crate lives and whether `src-tauri/` is renamed once
  Tauri is gone.
- D2 Toolchain: bump the whole `src-tauri` workspace to Rust 1.95 (affects
  the core and, through `music-ffi`, the Android build) or keep the native
  crate in its own workspace with a local `rust-toolchain.toml` like the
  prototype.
- D3 Port the current UI first (parity) or the lab's redesigned UI directly.
- D4 Installer/updater technology for the native build (P8).
- D5 Phone accent colour token (from design-lab) if the redesign wants one.

## Resume here

1. Create `feature/gpui-migration` from `main` (`git switch -c
   feature/gpui-migration main`).
2. Read this document, then `prototypes/gpui-ce/README.md` and its `src/`
   (working gpui-ce 0.3.0 code: `uniform_list`, transitions, backdrop blur,
   cover gradients, frame overlay feature), then `design/README.md`.
3. Ask D1-D3 before the first write; record answers in `## Log`.
4. Measurement tooling to reuse: `prototypes/gpui-ce/scripts/measure.ps1`,
   `seed-tauri-library.py`, and `MUSIC_APP_DATA_DIR` for an isolated library.

## Log

- L1 User (2026-10-29): "Ok, everyhting its good. So we confirm GPUI is
  viable, but the migration i wanna do it in another session. You can write
  down all the necesary? When you are done merge to main"
- L2 Note: `MUSIC_APP_DATA_DIR` (`src-tauri/src/shell/data_override.rs`,
  `ea990a3`) was written for the experiment and reaches `main` with this
  merge. It is opt-in (unset keeps the previous behaviour) and is useful for
  the migration's measurements.
