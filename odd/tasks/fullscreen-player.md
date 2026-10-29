# Feature: fullscreen-player

A fullscreen player inside the desktop app window with three modes (lyrics,
queue, visualizer), designed in the design lab (`design/`) as several
directions to compare. Branch: `feature/fullscreen-player` from `main`
(`a595b3b`). Lab only: nothing in `src/` or `src-tauri/` changes.

## Specs

- S1 Fullscreen in the window. User: "i wanna add a new feature. A fullscreen
  in the window". It fills the app window (not the OS screen), over the rail
  and the player bar, under the window's own controls.
- S2 Three modes, with the user's references. User: "i have three ideas and
  references, and with three modes: First with the lyrycs: [ref A], then with
  the queue: [ref B], and then with a visualizer: [ref C], i wanna add these
  three modes but in my app".
  - Ref A (lyrics): cover, title + heart, artist, seek bar and transport on the
    left half; synced lyrics on the right half, active line bright and large,
    other lines dimmed and blurred; a three-icon mode switch (disc, mic, list)
    bottom-centre of the right half; an exit-fullscreen icon bottom-right;
    background a dark, blurred tint of the cover.
  - Ref B (queue): same left half; right half "NOW PLAYING · From 4GET. radio"
    with the current track row; top-right "radio" icon, "Reset", "Clear".
  - Ref C (visualizer): cover centred and large, title + heart, artist, mode
    switch above the seek bar, transport at the bottom, a faint wave glow along
    the bottom edge.
- S3 Creativity. User: "i need your creativity for how to build a great UI and
  UX too for my app. Especially with a visualizer."
- S4 Lab, several designs. User: "Use the lab for make the design and show
  multiples designs".

Facts the designs must respect (from the app, not the user):

- F1 Lyrics are line-synced only (`LyricLine { atMs, text }`, LRC); no word
  timing exists. Empty text marks an instrumental gap; unsynced lyrics have
  `atMs: null`; an optional romaji track shares the timestamps
  (`src/lib/bindings/LyricLine.ts`, `TrackLyrics.ts`).
- F2 The Rust engine has no spectrum or waveform tap today
  (`src-tauri/core/src/engine.rs`); a visualizer needs one in the native app.
  The lab fakes it.

## Tasks

- [x] T1 (S1, S2, F1, F2) Shared lab groundwork: fake synced lyrics, fake
      audio analyser, cover palette, fullscreen state (open, mode, direction,
      URL params), entry from the player bar and exit, keyboard, a
      "Fullscreen" section in the lab panel (the panel takes several sections).
      Route: inline. No test runner in the lab (no RED); checks: `bun run
      check` 0/0, `bun run build` ok, headless Edge shot
      `.lab-shots/fs-t1-shell.png` shows the overlay over the whole window
      and the lab section. Commit: see `git log` (feat(design): fullscreen
      player groundwork)
- [ ] T2 (S1-S3) Direction 01 "Stage": the references, refined. Route: worker.
      Commit: -
- [ ] T3 (S1-S3) Direction 02 "Immersive": content first, chrome that hides.
      Route: worker. Commit: -
- [ ] T4 (S1-S3) Direction 03 "Studio": information-dense, instrument panels.
      Route: worker. Commit: -
- [ ] T5 (S1-S4) Review every direction x mode in screenshots, polish,
      REPLICATION.md rows, `bun run check` + `bun run build`, README section.
      Route: inline. Commit: -

## Log

- L1 (2026-10-29) User: "i wanna add a new feature. A fullscreen in the
  window, i have three ideas and references, and with three modes: First with
  the lyrycs: C:\Users\kiza2\AppData\Roaming\Lumen\data\clipboard-images\a286380c152e372a4857096accb057663b89c27fd65d58d7fadd8618a3e0b5db.png
  , then with the queue: C:\Users\kiza2\AppData\Roaming\Lumen\data\clipboard-images\7589fafbcfc1c60c126ef40c4d3d15f6fe013eef6a75d3618b47ac9ae91cebe6.png
  , and then with a visualizer: C:\Users\kiza2\AppData\Roaming\Lumen\data\clipboard-images\a5f8fb0cfc0325ace520c7cd19d296c838f1d39d6502db31410d5e177c24a771.png
  , i wanna add these three modes but in my app, i need your creativity for
  how to build a great UI and UX too for my app. Especially with a
  visualizer. Use the lab for make the design and show multiples designs"
- L2 (2026-10-29) "The lab" = the existing `design/` project (Svelte 5 +
  Tailwind 4, tokens.json, REPLICATION.md), not standalone HTML artboards.
  Three directions, each with all three modes, switchable from the lab panel.
  `src-tauri/Cargo.toml` had an unrelated uncommitted change before this
  feature; left untouched and never staged.
