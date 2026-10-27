# gpui-ce prototype

A throwaway experiment that answers one question: can the desktop UI move
from Tauri to [gpui-ce](https://github.com/gpui-ce/gpui-ce) without losing
the smooth, CSS-like feel? It is not part of the app and shares no code with
`src-tauri`.

Tracked in `odd/tasks/gpui-ce-prototype.md`.

## What it contains

The dark desktop layout: sidebar, library list, player bar. Colours come from
the `.dark` tokens in `src/routes/layout.css` (`src/theme.rs`).

- A player bar, laid out like `src/components/player-bar.svelte`. Playing
  advances the progress bar every 250 ms.
- A track list of 10,000 synthetic rows, virtualized with `uniform_list`. A
  click selects a row; a double click, or a click on the selected row, plays it.
- Hover transitions, the gpui-ce equivalent of Tailwind's `transition-colors`,
  on rows, nav items and ghost buttons.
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
| `tracks.rs` | Synthetic tracks, built per index |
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
| `PROTO_PLAY=6` | Start playing row index 6. |

`scripts/capture.ps1` captures the window with `PrintWindow` (a plain screen
capture of this DirectX window comes out black):

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/capture.ps1 \
  -Process gpui-ce-prototype -Out target/shot.png
```

## Pinning

`gpui-ce` and `gpui_ce_platform` are pinned exactly (`=0.3.0`). There is no
`vendor/` folder yet: one is added only when the first patch is needed,
following the Lumen pattern (import unmodified, then marked patches on top).
