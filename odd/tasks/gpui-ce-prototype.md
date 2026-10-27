# Feature: gpui-ce-prototype

Decide whether the desktop UI can move from Tauri to gpui-ce by building a
small prototype and measuring it against the Tauri build. **Status: started
2026-10-27.** Branch: `experiment/native-ui` from `main` (`e8c35c0`), shared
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
- [ ] T2 (S2) Player bar, 10k-row track list with `uniform_list`, hover
      transitions. Route: inline.
- [ ] T3 (S2) Backdrop-blur panel over the list. Route: inline.
- [ ] T4 (S2) Measure frame times (gpui-ce frame overlay) and memory against
      the Tauri release build; record results here. Route: inline.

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
