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

- S5 Scope for the app (accepted recommendation, L7-L9): direction 01
  "Stage" as the base, plus Immersive's controls that fade when idle and
  Studio's one-line queue summary "Ends at {time} · {n} songs"; the lyric
  offset stays a small control. The visualizer is Halo simplified: solid bars
  in the cover's colours around the cover and at most a faint wave along the
  bottom; no glow layer, no beat rings, no particles, no spinning disc.
  User: "the studio its maybe a lil overcomplicated" and "The visualizer have
  so much glowing effects too, Thats not necesarry."
- S6 Where and when. User: "I want A, but with the visualizer, the gpui-ce
  migration will cost weeks. And i want this feature with the visualizer now,
  its true we need to build it twice, but its irrelevant since the migration
  to gpui-ce will cost weeks". A = the current Svelte/Tauri app, now, with
  lyrics, queue AND visualizer.
- S7 Real audio feed (follows from S6 and F2): `music-core` gains an analysis
  tap on the playing audio (spectrum bins and levels) that the Tauri shell
  forwards to the UI only while the visualizer is shown. It lives in the
  shared core so gpui-ce reuses it; playback must not glitch or slow down.

- S8 Feedback after the live check (L17). User: "Ok, its working Not bad. But
  i suggest some changes":
  - S8a Visualizer like ref D (`91e4191a...png`): "I need a look more closer
    to the reference ... The round cover and visualizer round dont convince
    me". Ref D: the cover centred as a rounded SQUARE with a thin border
    glowing in the cover's colours; title and artist under it; along the
    bottom, full-width translucent vertical bars from the spectrum, with a
    smooth glowing line wave over their tops; no ring of bars.
  - S8b "the lyrics have this glowing while the line its playing, its
    inconsistent so its better cut it off." Remove the active line's glow
    (supersedes L15).
  - S8c Queue like ref E (`15cfa203...png`): "its better in UX to include the
    history and things like this". Ref E: HISTORY (played tracks, dimmed),
    NOW PLAYING · From {context}, UP NEXT; top-right a radio toggle, Reset,
    Clear.
  - S8d "i need the cover art took part in the background with a blur like
    in the references and add the colors in the visualizer." The real cover
    art, blurred and darkened, as the fullscreen backdrop; the visualizer
    coloured from the cover.

- S9 Second round of feedback (L18).
  - S9a "with the lyrics theres a glowing letter-to-letter and its
    inconsistent. When a line turn, stay, a dynamic letter-to-letter read and
    lyrics its inconsistent." Remove the left-to-right sweep on the active
    line: the line is evenly bright.
  - S9b "with the visualizer, its reaching the top when the song its heavy
    in instrumental, the visualizer stays flat in the top. We need that be
    more dynamic and reactive. Maybe lowering the sensisitivity or something
    or increasing." Loud passages must not pin the bars at the top; quiet
    songs must still move.
  - S9c "choose if using the cover art for the song or the cover art of the
    playlist. This shouldn apply if its the library or recently played."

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
- [x] T2 (S1-S3; L3 contract + D1) Direction 01 "Stage": the references,
      refined. Route: background worker mvu1jncy-1-lsug, resumed as
      mvuafxyl-1-jkkc. No RED (no lab test runner). Checks: `bun run check`
      0/0; parent viewed `fs-stage-{lyrics,queue,visualizer}.png`; the
      worker shot every state at 1024/1440/1920. Not exercised: pointer
      interactions (hover, drag, wheel, undo toasts). Commit: see `git log`
      (feat(design): fullscreen direction 01 Stage)
- [x] T3 (S1-S3; L3 contract + D2) Direction 02 "Immersive": content first,
      chrome that hides. Route: background worker, surface
      `design/src/screens/fullscreen/immersive/**`. Commit: -
- [x] T4 (S1-S3; L3 contract + D3) Direction 03 "Studio": information-dense,
      instrument panels. Route: background worker mvu1jnzx-3-tt1m, resumed
      as mvuafykt-3-n4pi. No RED (no lab test runner). Checks: `bun run
      check` 0/0; parent viewed `fs-studio-{lyrics,queue,visualizer}.png`;
      the worker shot states (unsynced, instrumental, scrolled, offset, drag,
      empty, enlarged, Esc, paused, reduced) at 1024/1440/1920 via CDP.
      Deviations: dark theme pinned; History rows say "Played" (no play
      timestamps). Commit: see `git log` (feat(design): fullscreen
      direction 03 Studio)
- [x] T5 (S1-S4) Review every direction x mode in screenshots, polish,
      REPLICATION.md rows, `bun run check` + `bun run build`, README section.
      Route: inline. Parent shots `.lab-shots/fs-parent-im-*` (fresh, after
      the workers' stale ones; dock confirmed with a 1.5 s capture, it hides
      at 2.6 s idle as designed). REPLICATION.md: shared "Visualizer audio
      feed" row + "Fullscreen player" section (13 + 12 + 14 rows; the
      per-folder notes files removed). README: "The fullscreen player".
      `bun run check` 0/0, `bun run build` ok. Commit: see `git log`
      (docs(design): document the fullscreen player)

Phase 2: into the app (S5-S7).

- [x] T6 (S5) Direction 04 "Mix" in the lab: Stage + idle-fading controls +
      "Ends at" line + simplified Halo. Route: background worker
      mvv6dh96-1-si79. No RED (no lab test runner). Checks: `bun run check`
      0/0; parent viewed `fs-parent-mix-{vis,lyrics,queue}.png`; no
      shadowBlur / filter / additive blending in `MixHalo.svelte`. Kept: the
      soft colour glow on the active lyric line (Stage's lyrics, S5 keeps
      them; one line to remove). Commit: see `git log` (feat(design):
      fullscreen direction 04 Mix)
- [x] T7 (S7, F2) Map the engine for an analysis tap: where decoded samples
      pass, which thread, how frames already reach the UI
      (`engine.rs` `emit_frame`), what is safe to add. Route: explore
      mvv6dhko-2-nehp; map summarised in L10, full map in Engram
      "Map engine audio path for visualizer tap". Commit: none (read-only).
- [x] T8 (S7; L10 D1-D6) Core analysis tap + FFT, test-first, never blocking
      the audio thread. Risk: item 4 (concurrency on the real-time callback).
      Route: worker mvv6il76-3-f8f5 (timed out before reporting, see L11),
      verify mvv8mzj5-4-ziyu: no blocking defects; D1-D3, D6 met, D4 partly
      (a starved source pads zeros, so `active` stays 1 while bars settle).
      16 visualizer tests pass; lib suite otherwise only fails SoundCloud
      network tests; shell `cargo build` ok. RED not observed by the parent
      (worker report lost). Not verified: real hardware (glitches, CPU).
      Commit: see `git log` (feat(core): a visualizer feed from the audio
      engine)
- [x] T9 (S7; L10 D5, L15) Tauri bridge: start/stop the feed, forward frames
      to the UI, implementing the L15 contract. Route: background worker
      mvvh96mr-1-229p. RED: 4 lifecycle tests failed against stubs; GREEN:
      4 passed. Parent re-ran: music-app lib 14 passed, architecture 4,
      frontend_boundary 5; reviewed the generation lock (start / stop /
      dying loop change it under one mutex; the engine only sees an atomic
      switch). Known limits: a JS Channel dropped without `stop()` is not
      detectable from Rust (Tauri's send only fails when the webview is
      gone), so a page reload stops the session (`on_page_load`) and the
      UI must call `stop()`; one extra frame may follow a stop. Commit: see
      `git log` (feat(desktop): stream the visualizer feed to the window)
- [x] T10 (S5, S6; L15) Fullscreen player in `src/` (Svelte app), from the
      lab's 04 Mix: shell, lyrics, queue, visualizer on the real feed, entry
      from the player bar. Route: background worker mvvh96yh-2-1alm. No
      frontend test runner (no RED). Checks: `bun run check` 0 errors / 4
      warnings before and after (same pre-existing 4); `bun run build` ok;
      parent re-ran check + frontend_boundary 5 / architecture 4; parent
      traced `VisualizerFeed` start/stop orderings (every start reaches a
      stop, a late start stops itself). Deviations (no data in the app): no
      heart (no likes), no History (no play history), no undo for Remove
      (queue is server-confirmed); palette from `coverSeed`, not artwork
      pixels. NOT seen live (see L16). Commit: see `git log`
      (feat(desktop): the fullscreen player)

Phase 3: feedback from the live check (S8).

- [x] T11 (S8a-S8d) Rework the app's fullscreen player: square cover with a
      colour-glow border + bottom spectrum bars with a glowing line wave;
      remove the lyric glow; queue with History (from `recentlyPlayed`),
      "Now playing · From …", radio toggle; blurred cover backdrop; palette
      from the artwork pixels with the seed palette as fallback. Route:
      background worker mvvj63na-3-grlr. No frontend test runner. Checks:
      `bun run check` 0 errors / same 4 old warnings, `bun run build` ok;
      parent re-ran check + frontend_boundary 5; no glow left on the lyric
      line. History reads in play order above Now playing (as ref E); a
      History click plays the history list (like the History view). Not
      seen live. Commit: see `git log` (feat(desktop): rework the
      fullscreen player from feedback)

Phase 4: second feedback round (S9).

- [x] T12 (S9a) Remove the active lyric line's left-to-right sweep. Route:
      inline. Removed the `background-clip: text` gradient driven by
      `--fs-line-p`, its per-frame progress clock and the now unused
      `durationSecs` prop. Check: `bun run check` 0 errors / same 4 old
      warnings. Commit: see `git log` (fix(desktop): no sweep on the lyric
      line)
- [x] T13 (S9b) Automatic gain in the core analyser
      (`src-tauri/core/src/visualizer.rs`): the dB-to-height mapping follows
      the recent loudness instead of a fixed -12 dB top. Test-first. Route:
      background worker mvvldfk6-4-jwsk. A reference follows the loudest
      band (attack 8/s, release 0.3/s, minimum -40 dB, held on pause);
      bands span 45 dB under a top 3 dB above it, with a 1.4 curve. RED: 5
      tests failed on the fixed mapping (e.g. "frame 90: 31 of 64 bands at
      the top"); GREEN: 23 visualizer tests pass (parent re-ran); --lib 675
      passed; shell build ok; each constant mutation caught by a test.
      Channel levels unchanged. Tuning to judge by eye in the app. Commit:
      see `git log` (feat(core): automatic gain for the visualizer)
- [x] T14 (S9c, L19) Song cover or playlist cover in the fullscreen player:
      a toggle in fullscreen, remembered for every playlist; the player
      remembers which playlist started playback. Route: background worker
      mvvlfxcx-5-g05t. `playQueue` takes an optional `playlistId`, set by
      `playlistStore.play` (header Play, Shuffle and the playlist's track
      rows) and cleared by every other call; valid while the queue's
      `contextName` equals the recorded name. Toggle: a radiogroup on the
      cover (hover/focus), saved in localStorage. Checks: `bun run check` 0
      errors / same 4 old warnings, `bun run build` ok; parent reviewed the
      `playQueue` diff. Known: a playlist renamed mid-play loses the toggle;
      the playlist cover may arrive a moment after the song cover at start.
      Not seen live. Commit: see `git log` (feat(desktop): choose the song
      or the playlist cover in fullscreen)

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
- L4 (2026-10-29) All three workers stopped on a usage limit mid-task, with
  partial work intact (stage ~1.1k lines, root unwired; immersive ~1.8k, no
  visualizer; studio ~1.7k, no queue table or rack). User: "the limit was
  hit while working. You can resume?" Resumed each in its own session:
  stage mvuafxyl-1-jkkc, immersive mvuafy9y-2-6jfg, studio mvuafykt-3-n4pi.
- L5 (2026-10-29) T2 and T4 done. For T5: (1) all three directions pin
  `data-theme="dark"` (cover-tinted backdrops; light text fails AA) -- a
  design decision to report to the user; (2) the mini player extra window
  draws over the fullscreen player, which matches a real pinned OS window, so
  not a bug; screenshots use `&extras=0`; (3) workers added per-direction
  screenshot hooks (`stage-*` URL params, studio CDP script) -- decide
  whether to keep; (4) shared gaps worked around locally: like state,
  lyrics state / paused via URL, lyric offsetMs, upNext capped at 20.
- L6 (2026-10-29) T3 committed `a46f6f7`, T2 `cbbb0c0`, T4 `4ad6385`. All
  tasks done. Next is the user's decision: which direction (or mix) to take
  into the app. Not exercised by anyone: pointer interactions (hover, drag
  reorder, manual lyric scroll, tooltips, undo toasts) -- the user should try
  them in the lab. Lab-only screenshot hooks were kept (stage `stage-*` URL
  params, immersive `shot-params.ts`, studio's CDP script in `.lab-shots`).
- L7 (2026-10-30) User on the three directions: "the UI its very beatiful
  i must admit. But the studio its maybe a lil overcomplicated, but the
  visual and UI are looking good. I even kinda i want everything but i know i
  need scope. The visualizer have so much glowing effects too, Thats not
  necesarry. But in your opinion, in senior engineer and UX/UI what direction
  you recomend me or a mix?" Recommended: Stage base + two borrowings + Halo
  without glow (S5).
- L8 (2026-10-30) User: "Ok i like this aproach, we can start build it. But
  before, before the UI what need to do first?" Checked: the real app's queue
  already removes, reorders and clears (`src/lib/queue.svelte.ts:77-86`);
  lyrics already carry `offsetMs` (`src/lib/lyrics.svelte.ts:157`). Asked
  A (Svelte app now) or B (wait for gpui-ce).
- L9 (2026-10-30) User chose A with the visualizer (S6). Note: the audio tap
  is in `music-core`, shared with gpui-ce, so only the drawing is built twice.
- L10 (2026-10-30) T7 map (engine.rs): ffmpeg f32le stereo at the device
  rate -> rtrb -> on the cpal callback thread: Equalised -> Levelled
  (`pull_frame` ~1801: volume x track gain glide, silence counter measured
  BEFORE the gain so a muted player is not taken for an ended track) ->
  look-ahead Limiter -> rodio at unity -> mixer. Live state via atomics in
  `Shared`/`Chain` (:246, :527), handed to each track's `Levelled` in
  `append` (:2000). Progress reaches Svelte as `player-progress` at 5 Hz. No
  FFT crate; no `tauri::ipc::Channel` used yet. Parent design decisions for
  T8/T9:
  - D1 Tap point: in `pull_frame`, per frame, the value `sample * track_gain`
    (post-EQ, loudness-corrected, BEFORE the user volume and the limiter),
    for the same reason as the silence counter: lowering the volume or muting
    must not flatten the visualizer. Gated by one relaxed `AtomicBool` load
    per frame; when off, the audio path is byte-for-byte unchanged.
  - D2 Buffer: one fixed circular buffer owned by `Chain` (shared across
    tracks, so gapless handovers need nothing): stereo frames stored as
    `AtomicU32` f32 bits plus an `AtomicUsize` write position; relaxed stores
    on the callback, no allocation, no lock, never waits. The reader copies
    the latest window and accepts an occasional torn window.
  - D3 FFT: a small hand-written radix-2 real-input FFT in the core, pinned by
    tone tests. No new crate (avoids risk item 5; music-ffi and Android stay
    untouched).
  - D4 Analysis off the real-time thread, on demand by the reader: Hann
    window, 2048 points, 64 log-spaced bands mapped from dB to 0..1, left /
    right levels, with meter ballistics (fast up, slow down) kept in the core
    so gpui-ce reuses them. A write position that stops advancing (paused,
    stopped, starved) is treated as silence, so bars settle instead of
    freezing.
  - D5 Delivery (T9): a `tauri::ipc::Channel` passed to a
    `visualizer_start` command; a push loop at a fixed rate (~30 fps) while
    the channel lives; `visualizer_stop` and a closed channel turn the tap
    off. Not a broadcast event: the event contract test stays at 11.
  - D6 Frame shape: `bins` (64, 0..1), `left`, `right` (0..1), `energy`,
    `bass` (0..1), and `active` (0..1, falls to 0 when no samples arrive),
    matching the lab's `AnalyserFrame` names so the Svelte drawing ports
    directly.
- L11 (2026-10-30) T8 worker mvv6il76-3-f8f5 timed out (a bash command ran
  30 min) before reporting; its code is intact. Diagnosis: not a hang. The
  full `cargo test -p music-core` also runs ~44 real-audio / network tests in
  `core/tests/player_progress.rs` (~5 min a run). Parent runs: 668 lib tests
  pass (16 new visualizer tests in 0.39 s); lib
  `the_decode_a_reopen_rebuilds_is_the_same_audio` failed once in a full run
  (525.5 Hz vs 440) and passed 3/3 alone; player_progress failed
  differently each run (two stream tests needing the network; then the
  already-known flaky `gapless_measurably_shortens_the_handover`). Baseline of
  player_progress on HEAD without the tap (worktree
  `src-tauri/target/t8-base`) and an independent verify
  (mvv8mzj5-4-ziyu) launched before deciding.
- L12 (2026-10-30) Baseline without the tap (c40a2b7, no `VisualizerFeed`
  in engine.rs): player_progress 40 passed, 4 failed
  (`a_local_file_still_seeks_natively`, `a_saved_youtube_track_streams`,
  `a_stream_can_be_seeked_and_reports_the_real_position`,
  `a_streamed_track_is_cached_and_replays_without_the_network`). With the
  tap: 2 and 1 failures in two runs, all from the same network / timing
  family. The integration failures are pre-existing and environmental, not
  caused by T8. Baseline worktree removed.
- L21 (2026-11-01) User: "the open task write down in the repo as later".
  Every open item is listed in `odd/later.md` (project-wide list of later
  work).
- L20 (2026-11-01) User after the live check of T12-T14: "ok, it seems
  good. I can build and ship it?" Release checks: desktop build and tests
  ok; Svelte check 0 errors / 4 old warnings, build ok; Android core
  (`build-rust.sh x86_64 debug`) builds, its one warning (`media_controls.rs`
  unused `Receiver`) predates this branch; `src-tauri/Cargo.toml` differs
  only in line endings. User: "its working. Merge to main now". Feature
  CLOSED; `feature/fullscreen-player` fast-forwarded into local `main`, not
  pushed. Open, non-blocking: visualizer tuning by ear; flaky integration
  tests (L12); playlist cover unknown after a restart; lyric glow removed.
- L19 (2026-10-30) User chose "Toggle in the fullscreen player": a small
  button in fullscreen switches between the song's and the playlist's cover,
  remembered for next time, for every playlist; library, recently played and
  other contexts always show the song's cover. Design (parent): playback
  sources call `player.playQueue(ids, i, name)` with only a name, and names
  are not unique, so the frontend records the playlist id when a playlist
  starts playback (`playlistsStore.play` and track rows inside a playlist
  view) and treats it as valid only while the queue's `contextName` still
  equals that playlist's name (autoplay radio or another source replaces
  it). Frontend only, no core contract change. A restored session after an
  app restart does not know the playlist: song cover until it is replayed.
- L18 (2026-10-30) User: "to adjust, with the lyrics theres a glowing
  letter-to-letter and its inconsistent. When a line turn, stay, a dynamic
  letter-to-letter read and lyrics its inconsistent. Also with the
  visualizer, its reaching the top when the song its heavy in instrumental,
  the visualizer stays flat in the top. We need that be more dynamic and
  reactive. Maybe lowering the sensisitivity or something or increasing.
  And finally and suggest, choose if using the cover art for the song or the
  cover art of the playlist. This shouldn apply if its the library or
  recently played." Causes: S9a the sweep was `lyrics-pane.svelte` 335-342,
  an estimate since LRC has only line timing; S9b `visualizer.rs` maps band
  dB from a floor to a FIXED top of -12 dB (`BAND_TOP_DB`, `to_unit`), so
  loud masters clip at 1; S9c the player only knows the context's NAME
  (`playQueue(trackIds, startIndex, contextName)`), not which playlist, so
  the playlist cover cannot be found yet. Asked the user where the choice
  lives.
- L17 (2026-10-30) User after running the app: "Ok, its working Not bad. But
  i suggest some changes, first the visualizer. In not satisfied. I need a
  look more closer to the reference, here's the example:
  C:\Users\kiza2\AppData\Roaming\Lumen\data\clipboard-images\91e4191a0a02b9ff38eb6511b16df8590a878c5af75bdbaa4138ce1e029be25f.png,
  The round cover and visualizer round dont convince me, Also the lyrics
  have this glowing while the line its playing, its inconsistent so its
  better cut it off. And the queue panel i think its better in UX to include
  the history and things like this:
  C:\Users\kiza2\AppData\Roaming\Lumen\data\clipboard-images\15cfa2035a2d2384dc87e6a30eae997f2154e9a57c4f00f44e448e5ce40587cb.png
  . For finally, i need the cover art took part in the background with a
  blur like in the references and add the colors in the visualizer."
  Parent findings: history data exists (`recentlyPlayed(limit)` in
  `src/lib/api/library.ts`, ordered by `last_played DESC`, library-wide, not
  per queue); radio toggle exists (`src/lib/radio.svelte.ts`,
  `setAutoplayRadio`); ref E's "Reset" has no counterpart in the app, so it
  is left out unless the user names what it should do. Covers are `asset:`
  URLs (`covers.url`) or remote thumbnails; reading their pixels for a
  palette may be blocked by CORS (canvas tainting) -> fall back to the seed
  palette. The app is now ahead of the lab's 04 Mix; the lab is not updated.
- L16 (2026-10-30) T9 `cc48ce6`, T10 committed. Remaining: the user's live
  check in the running app: drag strip and window controls over the
  backdrop, frames arriving and settling on pause, CPU and audio glitches
  with the visualizer on, lyric sync and offset, drag reorder against the
  backend, Clear -> Undo, toasts above the overlay, 1024x700 to 1920x1080.
- L15 (2026-10-30) User: "resume the fullscreen player. And about the soft
  glow, for now keep it, i choice later". The active lyric line keeps its
  soft colour glow; the user decides later. Frontend contract for T9/T10,
  written by the parent in `src/lib/api/visualizer.ts`:
  `startVisualizer(onFrame) -> stop()`, commands `visualizer_start` (arg
  `onFrame: Channel<VisualizerFrame>`) and `visualizer_stop`, frame
  `{ bins: number[64], left, right, energy, bass, active }` (the core's
  `VisualizerFrame` serialized). A second start replaces the first.
- L14 (2026-10-30) T8 committed after verify. RESUME HERE: T9 Tauri bridge
  (D5; bins serialize as a JSON array; the lab's extra fields like
  waveform/beat do not exist, so Mix's bottom wave uses the low bins), then
  T10. Open user choice: the lyric line glow.
- L13 (2026-10-30) Superseded by L14. User: "limit almost hitting". State: T8
  code is UNCOMMITTED in the working tree (core/src/visualizer.rs new;
  engine.rs, lib.rs, player.rs modified); 668 lib tests pass. Waiting on
  verify mvv8mzj5-4-ziyu (if lost, relaunch it with the same task: verdict
  per D1-D6, real-time safety, ordering, gapless, FFT, shell build). Then:
  commit T8 alone (high risk) -> T9 Tauri bridge (D5) -> T10 Svelte
  fullscreen from `design/src/screens/fullscreen/mix/`. Open user choice:
  keep or drop the active lyric line's colour glow (Mix). Never stage
  src-tauri/Cargo.toml.
- L3 (2026-10-29) Direction briefs (parent design decisions answering S3).
  T2-T4 build them; the contract applies to all three.

  **Contract (every direction)**
  - Read first: `design/README.md` (Tokens, The screens), `design/REPLICATION.md`,
    and the T1 shell: `screens/fullscreen/FullscreenPlayer.svelte` (keyboard,
    idle, enter/leave transition are DONE there; do not duplicate),
    `fullscreen.svelte.ts`, `shared/motion.svelte.ts` (`onFrame`, `fitCanvas`,
    `reducedMotion`, `Idle`), `data/analyser.ts`, `data/lyrics.ts`,
    `data/palette.ts`, `data/player.svelte.ts`, `screens/shared/*`
    (CoverArt, ScrubBar, PlayingBars), `screens/desktop/PlayerBar.svelte`
    (transport idiom, labels).
  - Root: `<dir>/<Name>Fullscreen.svelte`, props `{ idle: boolean }`, fills
    its parent, paints its own opaque backdrop (the library must never show
    through). Must look right from 1024x700 to 1920x1080.
  - Window controls: the stage draws them over the top-right corner. Keep a
    clear zone of `var(--lab-titlebar-height)` tall by 150px wide there (the
    height can be 0px).
  - Every mode has: cover, title with a heart (local like state), artist, seek
    (`ScrubBar` or a richer seek of the direction's own), elapsed and total
    time, shuffle / previous / play-pause / next / repeat, volume, a mode
    switch (accessible: `role="tablist"` or radiogroup, labels, visible focus,
    shortcut hints 1/2/3), and an exit button (`Minimize2`, "Exit fullscreen
    (Esc)").
  - Lyrics: `lyricsFor(track, fullscreen.lyricsState === "auto" ? undefined :
    fullscreen.lyricsState)`, `activeLineIndex`, `lineProgress`. Design all of:
    synced (follows the song; a click on a line seeks to it), the instrumental
    gaps (empty lines) as a drawn element, unsynced (static readable page plus
    a small "Not synced" note, no following), instrumental track (a designed
    empty state), attribution "Lyrics from {origin}". Manual scroll pauses
    following and shows a "Back to the current line" control. Timing is per
    line only (F1): any motion inside a line is an estimate from
    `lineProgress` and must stay subtle, never a fake word-by-word karaoke.
  - Queue: `player.played`, the current track, `player.upNext` (entry k is at
    queue index `player.index + 1 + k`), `player.contextName` ("Playing from
    ..."), `player.remainingSecs` with `formatTotal`; actions: click to play
    (`jumpTo`), remove (`removeAt`), play next (`playNext`), reorder by drag
    (`move`) with a keyboard alternative, clear up next (`clearUpNext`); an
    empty up-next state.
  - Visualizer: `<canvas>` drawn in `onFrame`, data from
    `analyser.sample(now)`, colours from `paletteFor(coverSeed(track))`.
    Settles when paused (`frame.active` goes to 0) instead of freezing
    mid-motion. With `reducedMotion.current`: no camera motion, no flying
    particles, no flashes; a calm, slow version that still shows the music.
  - Colours: tokens for UI chrome and text (`bg-background`,
    `text-foreground`, `text-muted-foreground`, `bg-accent` ...); the cover
    palette only for backdrops and visual elements. Text keeps WCAG AA over
    the backdrop (add a scrim where needed). Motion uses the token durations
    and easings (`duration-quick`, `ease-standard`, `ease-emphasized` ...).
  - Icons: `@lucide/svelte/icons/<name>`. No new dependencies.
  - Edit only your own folder. Do not edit shared files; if the shell or data
    lacks something, write a local helper and report it. Replication: write
    `<dir>/REPLICATION-NOTES.md` with one row per non-trivial effect in
    REPLICATION.md's table format (the parent merges them in T5).
  - Checks: `cd design && bun run check` (report errors in your folder; other
    folders change in parallel). A dev server already runs on
    http://localhost:5180: never start another. Screenshots with headless Edge,
    your own profile dir, e.g.:
    `"/c/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" --headless=new --disable-gpu --hide-scrollbars --user-data-dir="$(cygpath -w "$PWD/.lab-shots/edge-<dir>")" --window-size=1440,900 --virtual-time-budget=3000 --screenshot="$(cygpath -w "$PWD/.lab-shots/fs-<dir>-<mode>.png")" "http://localhost:5180/?stage=desktop&maximized=1&titlebar=custom&material=opaque&panel=0&fullscreen=<mode>&direction=<dir>&playing=1"`
    from `design/`. Shoot every mode at 1440x900 and one at 1024x700, look
    at each shot, and iterate until it looks finished. Do not commit.

  **D1 "Stage": the references, refined.** Closest to refs A-C.
  - Backdrop: two large blurred blobs in `deep` / `deep2` that drift slowly,
    a vignette, a faint grain (inline SVG noise). While playing it breathes a
    little with `frame.bass` (scale ~1 to 1.04; none with reduced motion).
  - Layout: left column (cover up to about min(44vh, 30vw), title + heart,
    artist, seek with times, transport, volume) vertically centred; the mode's
    content on the right. In visualizer mode the left column glides to the
    centre (animated) and the cover grows, as in ref C.
  - Visualizer "Halo": around the cover, ~96 radial bars mirrored left/right
    on a soft glow ring, coloured `vivid` to `vivid2` around the circle, a
    bloom pulse on `beat`; along the bottom edge a smooth filled "horizon"
    wave (ref C's glow) from the low bins.
  - Mode switch: a pill with icons, the active segment marked by a sliding
    indicator, labels in tooltips with the shortcut; bottom centre of the
    right pane (screen centre in visualizer). Exit bottom-right, as in refs.
  - Lyrics: active line large and bold (about 2.25-3rem by width), a subtle
    left-to-right brightening across the line from `lineProgress`; past lines
    dimmer than upcoming ones; blur grows with distance from the active line
    (0, 1, 2, 3px); smooth eased scroll; top and bottom fade masks; a hovered
    line shows its time and seeks on click; gaps drawn as three breathing dots
    that fill with the gap's progress.
  - Queue: header "Playing from {context}" and "{remaining} left"; a now-playing
    card with `PlayingBars`; "Up next" rows (cover, title, artist, duration);
    hover reveals a drag handle, "Play next" and "Remove"; drag reorder with a
    drop line; "Clear" with an undo toast; a collapsible "History" above.
  - Idle: in lyrics and visualizer, transport and mode switch fade out; the
    cover, title and lyrics stay.

  **D2 "Immersive": the content is the screen.**
  - No permanent left column: the mode's content fills the window. A floating
    glass dock at the bottom centre holds a 44px cover, title / artist, the
    transport, the seek as a line along the dock's top edge, volume, the mode
    switch and exit. It slides away when idle and returns on any movement. A
    small "Playing from ..." label top-left also hides.
  - Backdrop: the cover enlarged far past the window, heavily blurred, with a
    slow Ken Burns drift and a dark colour wash (static with reduced motion).
  - Lyrics: cinematic, centred. The active line in big display type (about
    40-72px by width), the previous line small and faded above, the next line
    at half strength below. A line change moves the old line up and out with
    a blur while the new one settles in (reduced motion: crossfade). Gaps: a
    slow sine line drawn from `frame.waveform`. Unsynced: a scrollable
    editorial column, large type, no following.
  - Queue: a horizontal shelf of large cover cards: the current card first and
    largest with a "Now" badge, then the next ones, each with "in 3:12" (time
    until it starts). Wheel and arrow keys scroll it; hover or focus a card
    for play now / play next / remove. Under it a compact "Later" list for the
    rest. Reorder by drag on the shelf or with buttons.
  - Visualizer: a full-window generative scene with a scene picker in the
    dock (three scenes): "Aurora" (layered flowing ribbons in the palette,
    amplitude from the bands, a lift on each beat), "Nebula" (several hundred
    particles in a slow vortex, speed and glow from `energy`, a burst on
    `beat`), "Pulse" (rings emitted on each kick, expanding from the centre,
    where the cover sits as a circle that bumps with the kick). The track
    title large in the bottom-left, fading when idle.

  **D3 "Studio": the instrument panel.** For people who like to see the
  details.
  - Layout: a vertical rail on the left with labelled mode tabs (shortcut
    numbers shown) and a small cover; a header with the title in large
    editorial type, "artist · album", and technical chips (format such as
    "FLAC 44.1 kHz / 16-bit", loudness "-8.3 LUFS", BPM from `frame.bpm`);
    a full-width transport at the bottom whose seek is a waveform
    (deterministic from the track, the played part coloured, hover shows the
    time under the pointer).
  - Lyrics: a "lyric sheet": a mono timestamp gutter (m:ss.xx) beside each
    line; the current line with a marker bar and a band; a Follow toggle; an
    offset control (-/+ 0.1 s steps, showing "+0.2 s"; the app really stores
    `offsetMs` per track); gaps as labelled breaks "Instrumental · 0:12".
  - Queue: a table: #, title, artist, duration, and the clock time each track
    starts (now + time until it starts); History (dimmed), Now, Up next;
    a total line "Ends at 1:15 AM · 23 songs · 1 hr 24 min"; row actions,
    drag reorder, keyboard reorder.
  - Visualizer "rack": a grid of panels with small mono caps titles: spectrum
    analyser (64 bars, peak-hold caps, dB grid, labels 60 / 250 / 1k / 4k /
    12k), oscilloscope (waveform with phosphor persistence), stereo meters
    (L / R with peak hold), tempo (BPM readout and four lights that step with
    the beat), spectrogram waterfall (scrolling, palette colour map). Click a
    panel to enlarge it; Esc or the same click returns (the shell's Esc also
    leaves fullscreen: stop propagation when a panel is enlarged).
