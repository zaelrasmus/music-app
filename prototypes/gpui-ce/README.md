# gpui-ce prototype

A throwaway experiment that answers one question: can the desktop UI move
from Tauri to [gpui-ce](https://github.com/gpui-ce/gpui-ce) without losing
the smooth, CSS-like feel? It is not part of the app and shares no code with
`src-tauri`.

Tracked in `odd/tasks/gpui-ce-prototype.md`.

## What it contains

- A player bar, laid out like `src/components/player-bar.svelte`.
- A track list of 10,000 synthetic rows, virtualized with `uniform_list`.
- Hover transitions, the gpui-ce equivalent of Tailwind's `transition-colors`.
- A frosted panel over the list using `backdrop_blur`.

## Run it

```sh
cd prototypes/gpui-ce
cargo run --release
```

`rust-toolchain.toml` selects Rust 1.95, which gpui-ce 0.3.0 requires. The
global default toolchain is left alone, so `src-tauri` and the Android build
are unaffected. The first build compiles all of gpui-ce and takes several
minutes.

## Pinning

`gpui-ce` and `gpui_ce_platform` are pinned exactly (`=0.3.0`). There is no
`vendor/` folder yet: one is added only when the first patch is needed,
following the Lumen pattern (import unmodified, then marked patches on top).
