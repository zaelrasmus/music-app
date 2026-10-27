# gpui-ce prototype

A throwaway experiment that answers one question: can the desktop UI move
from Tauri to [gpui-ce](https://github.com/gpui-ce/gpui-ce) without losing
the smooth, CSS-like feel? It is not part of the app and shares no code with
`src-tauri`.

Tracked in `odd/tasks/gpui-ce-prototype.md`.

## What it contains

The dark desktop layout: icon rail, library view, player bar. Colours come
from the `.dark` tokens in `src/routes/layout.css` (`src/theme.rs`).

The library view copies the real one (`src/components/library-view.svelte`,
`track-row.svelte`) so T4 compares like with like: the same header controls,
64px rows with a gradient cover, title over artist and the duration, newest
first (track 9999 at the top), and a client area the size of the Tauri
window's content area (1180x724).

- A player bar, laid out like `src/components/player-bar.svelte`. Playing
  advances the progress bar every 250 ms.
- A track list of 10,000 synthetic rows, virtualized with `uniform_list`. A
  click selects a row; a double click, or a click on the selected row, plays it.
- Cover placeholders: `coverGradient` from `src/lib/cover.ts`, ported via
  `src-tauri/core/src/placeholder_art.rs` (`src/cover.rs`).
- Hover transitions, the gpui-ce equivalent of Tailwind's `transition-colors`,
  on rows, rail buttons, header pills and ghost buttons. A hovered row also
  shows a play glyph over its cover and swaps the duration for menu dots.
- The play button's `hover:scale-105 active:scale-95`, approximated by resizing
  the circle inside a fixed slot (gpui-ce has no transforms).
- Frosted surfaces using `backdrop_blur`: the player bar, which the list scrolls
  underneath, and an "Up next" panel over the list, toggled by the `≡` button
  at the right of the player bar. The panel fades with `with_animation`; see
  `src/queue_panel.rs` for why not an opacity transition.

| Module | Contents |
| --- | --- |
| `app.rs` | Root view, state, playback ticker |
| `theme.rs` | Colour tokens and timings |
| `tracks.rs` | Synthetic tracks, built per index; list order |
| `cover.rs` | Placeholder cover gradients |
| `sidebar.rs`, `track_list.rs`, `player_bar.rs`, `queue_panel.rs` | The regions |

## Run it

```sh
cd prototypes/gpui-ce
cargo run --release
```

`rust-toolchain.toml` selects Rust 1.95, which gpui-ce 0.3.0 requires. The
global default toolchain is left alone, so `src-tauri` and the Android build
are unaffected. The first build compiles all of gpui-ce and takes several
minutes.

Environment variables, for screenshots:

| Variable | Effect |
| --- | --- |
| `PROTO_QUEUE_OPEN=1` | Start with the queue panel open. |
| `PROTO_QUEUE_OPACITY=0.5` | Hold the open panel at that point of its fade. |
| `PROTO_PLAY=6` | Start playing track index 6 (the list shows 9999 first). |
| `PROTO_FROST_BAR=1` | Frosted player bar with the list running underneath. Off by default: the real bar is opaque. |
| `PROTO_FRAME_OVERLAY=1` | gpui-ce's frame overlay (draw-time percentiles). Needs `--features frame-overlay`; the overlay redraws every frame, so use it for frame times only, never CPU or memory. |

`scripts/capture.ps1` captures the window with `PrintWindow` (a plain screen
capture of this DirectX window comes out black):

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/capture.ps1 \
  -Process gpui-ce-prototype -Out target/shot.png
```

## Measuring against the Tauri app (T4)

1. Build the Tauri app in release (`bun run tauri build --no-bundle`).
2. Start it once with `MUSIC_APP_DATA_DIR` set to an empty folder, so it
   creates its database there, then close it. The real library is not used.
3. `python -I scripts/seed-tauri-library.py <that folder>` inserts the same
   10,000 tracks this prototype shows. It refuses the real data folder and a
   library that already has tracks.
4. With each app running in turn, `scripts/measure.ps1 -Process <name>`
   samples memory over the whole process tree (WebView2 children included),
   CPU at idle, and CPU during a scripted wheel scroll. It makes the window
   topmost and sends no input unless the cursor is over that window, so the
   session must be unlocked. It moves the mouse while it runs.

## Pinning

`gpui-ce` and `gpui_ce_platform` are pinned exactly (`=0.3.0`). There is no
`vendor/` folder yet: one is added only when the first patch is needed,
following the Lumen pattern (import unmodified, then marked patches on top).
