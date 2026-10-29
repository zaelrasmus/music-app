# Feature: gpui-ce-prototype

Decide whether the desktop UI can move from Tauri to gpui-ce by building a
small prototype and measuring it against the Tauri build. **Status: closed
2026-10-29, merged into `main` by fast-forward; follow-up in
`odd/tasks/gpui-migration.md`.** Branch: `experiment/native-ui` from `main` (`e8c35c0`), shared
later with the design lab. Code: `prototypes/gpui-ce/`, a standalone Cargo
workspace with Rust 1.95 pinned locally (gpui-ce 0.3.0 needs 1.95; the global
default stays 1.94.1 for Tauri and Android).

## Specs

- S1 Branch. User: "before of the lab first i wanna make the test with
  GPUI-CE, for this change with the lab and GPUI make a separate branch"
- S2 Scope, accepted proposal: "a prototype on gpui-ce 0.3.0 on Windows with
  the player bar, the track list (uniform_list with about 10k rows), hover
  transitions and a backdrop-blur panel. Measure frame times and memory
  against your Tauri build."
- S3 Pin, accepted proposal: `gpui = { package = "gpui-ce", version =
  "=0.3.0" }   # exact pin, as in Lumen's I-6`, and "Start without the vendor
  folder."

## Tasks

- [x] T1 (S1, S3) Branch, scaffold `prototypes/gpui-ce` with the exact pin and
      a local toolchain; an empty window opens. Route: inline. Check: release
      build ok (13m 33s, rustc 1.95.0); window renders (PrintWindow capture);
      empty window idle 96.8 MB working set, 64.8 MB private. Commit: see
      `git log` (build(prototype): scaffold the gpui-ce prototype)
- [x] T2 (S2) Player bar, 10k-row track list with `uniform_list`, hover
      transitions. Route: worker mvr4qcn2-1-32ev (context backstop). Check:
      release build 0 warnings; captures `target/t2-layout.png`,
      `target/t2-playing.png` (parent viewed). Hover motion not verifiable from
      stills. Commit: with T3.
- [x] T3 (S2) Backdrop-blur panel over the list. Route: same worker. Check:
      `target/t3-queue-open.png` (parent viewed), blur confirmed by pixel
      sampling; list runs under a frosted player bar. Commit: see `git log`
      (feat(prototype): player bar, track list and frosted queue panel)
- [x] T5 (S2, L6) `MUSIC_APP_DATA_DIR` override in the Tauri shell, so a
      release build can load an isolated synthetic library. Route: inline,
      test-first (`src-tauri/src/shell/data_override.rs`). Experiment branch only.
      RED: `a_path_is_used_as_given` failed on the stub (left None). GREEN:
      `cargo test -p music-app --lib` 10 passed (incl. 4 dev_data tests).
      Live: release build logged the override, created the bench library,
      seeded 10,000 tracks, showed "10000 songs"; real `library.db`, WAL and
      `settings.json` unchanged (size, mtime, SHA-256). Not run: release with
      the variable unset (it would open the real library). Commit: see
      `git log` (feat(shell): let MUSIC_APP_DATA_DIR choose the data folder)
- [x] T4a (S2, L9) Match the prototype to the real library view and add the
      measurement tooling. Route: worker mvr6e7o1-2-y8ll (view), parent
      (opaque bar by default, `PROTO_FROST_BAR`, `frame-overlay` feature,
      `scripts/measure.ps1`, `scripts/seed-tauri-library.py`). Check: release
      build 0 warnings; `target/t4-proto-matched.png` vs `t4-tauri-bench.png`
      line up within a few px (parent viewed); covers within +-3 per channel
      except out-of-gamut tiles (up to ~50, gpui-ce stops are sRGB `Hsla`);
      `target/t4-bar-frost0.png` opaque bar (parent viewed). Remaining
      differences: Segoe UI not Inter, glyph icons not lucide SVGs, no
      scrollbar thumb, OS titlebar. Commit: see `git log` (feat(prototype):
      match the real library view and add T4 tooling)
- [x] T4 (S2) Measure frame times (gpui-ce frame overlay) and memory against
      the Tauri release build; record results here. Route: inline. Run
      2026-10-27 with the user's go-ahead (L10); results in `## Results`.
      Commit: see `git log` (docs(odd): record the gpui-ce measurements)

## Results (T4, 2026-10-27, Windows 11, 12 logical CPUs)

Same 10,000 synthetic tracks and matched views (T4a). Release builds. Each
app measured once: 10 s idle (paused), then 10 s of identical synthetic
wheel input over the list (`scripts/measure.ps1`). Scrolling verified by
captures (`target/t4-proto-overlay-scrolled.png`, `target/t4-tauri-scrolled.png`).

| | gpui-ce, opaque bar | gpui-ce, frosted bar | Tauri |
| --- | --- | --- | --- |
| Processes | 1 | 1 | 7 (1 app + 6 WebView2) |
| Private memory, idle | 66.3 MB | 79.1 MB | 256.8 MB |
| Private memory, after scroll | 70.6 MB | 83.1 MB | 527.4 MB |
| Working set, idle | 63.6 MB | 63.7 MB | 480.2 MB (sum overcounts shared pages) |
| CPU, idle (of all CPUs) | 0.29 % | 0.30 % | 0.12 % |
| CPU, scrolling (of all CPUs) | 3.42 % | 3.78 % | 12.27 % |

- gpui-ce frame draw time while scrolling (overlay build): p90 3.7 ms,
  p99 4.5 ms, max 6.9 ms over 1,015 frames; budget at 60 Hz is 16.7 ms.
- Tauri frame times: not measured. `--show-fps-counter` through
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` had no visible effect.
- Tauri breakdown at idle (private): app process (Rust core, audio, db)
  16.6 MB; WebView2 browser 37.3, GPU 99.7, renderer 77.1, utilities 21.0,
  crashpad 3.4 MB. The prototype has no core, so a real gpui-ce app would
  add roughly the 16.6 MB the core costs.
- Limits: one run per app (no variance); the two lists scroll different
  distances per wheel step; the Tauri app has a paused track loaded; the
  prototype uses Segoe UI and glyph icons (cheaper than Inter and SVGs);
  hover and transition smoothness are not captured by these numbers.

## Log

- L1 User (2026-10-27): "Understood, but before of the lab first i wanna make
  the test with GPUI-CE, for this change with the lab and GPUI make a separate
  branch"
- L2 Evidence: crates.io gpui-ce 0.3.0 (2026-10-20) requires Rust 1.95 and
  contains `transitions`, `blur`, `backdrop_blur`, `rounded_smoothing`
  (checked in the published crate). Platform crates `gpui_ce_platform` and
  `gpui_ce_windows` 0.3.0 are published; `gpui_ce_platform` also declares an
  Android backend (`gpui_ce_mobile`).
- L3 Environment: installing Rust 1.95 with `rustup toolchain install 1.95`
  also self-updated rustup 1.29.0 -> 1.29.2 (rustup's default). The global
  default toolchain is unchanged (stable 1.94.1).
- L4 Evidence: the real play button uses `hover:scale-105`
  (`src/components/player-bar.svelte:294`), a transform; gpui-ce has no
  paint-only transforms, so the prototype must show what replaces it.
- L5 Evidence (worker, T2-T3):
  - Opacity < 1 on a `backdrop_blur` element disables the blur for the whole
    fade (`gpui-ce-0.3.0/src/style.rs:1002`, `:1055`). Workaround: animate the
    blur radius and tint with `with_animation`, fade content separately.
  - `backdrop_filter` is not transitionable (`gpui_ce_macros-0.3.0/src/styles.rs:320-450`).
  - Unset opacity transitions from 0.0 (`style_transitions.rs:369`); a newly
    mounted element cannot fade in with `.transitions()` alone.
  - Play button `hover:scale-105` replaced by a size transition in a fixed
    40px slot; circle and glyph resize separately, not as one image. Needs a
    live look.
  - Windows renders several media glyphs as colour emoji or missing boxes;
    real icons will need SVG assets.
- L6 User (2026-10-27): chose "An isolated 10,000-track test library" for T4.
- L7 Evidence: the Tauri app always uses `app_data_dir()` (`src-tauri/src/lib.rs:37`);
  debug builds use `dev\` seeded from the real library (`shell/dev_data.rs`),
  which is the user's dev library, so it is not used. The legacy settings
  import only reads `settings.json` (`shell/legacy_settings.rs`). Decision:
  an env override, T5.
- L8 Evidence (T4 setup):
  - gpui-ce's frame overlay needs its `profiler` feature; the prototype has an
    optional `frame-overlay` feature. With the overlay on, gpui-ce redraws
    every frame (1,081 frames in ~18 s with nothing changing), so overlay
    builds are valid for frame times only, never for CPU or memory.
  - First overlay reading (input did not reach the list, see next): CUR 3.5 ms,
    p90 4.5 ms, p99 4.9 ms over 531 frames.
  - Synthetic wheel input went to the Windows lock screen (`LockApp`, topmost)
    because the session was locked. `scripts/measure.ps1` now makes the app
    topmost and refuses to send input unless the cursor is over the measured
    window. Scroll and idle measurements need an unlocked session.
- L9 Evidence (T4 fairness): the bench Tauri app (`target/t4-tauri-bench.png`)
  shows an icon rail, ~80 px rows with per-track gradient covers, title over
  artist, no # or Album columns, newest first. Its list is virtualized too
  (`src/components/library-view.svelte:10`). The prototype's 50 px plain rows
  would flatter gpui-ce, so it is being matched to the real view first
  (worker mvr6e7o1-2-y8ll), covers ported from `core/src/placeholder_art.rs`.
- L10 User (2026-10-27): "Yes, run it now" for the T4 measurement run.
