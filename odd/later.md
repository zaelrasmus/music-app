# Later

Open work that is known and agreed to wait. Nothing here blocks a release.
Each item names where it came from; the full context is in that document's
`## Log`. Move an item into a feature document when it is picked up.

## Fullscreen player (`odd/tasks/fullscreen-player.md`)

### Tuning and polish

- **Visualizer tuning by ear.** The automatic gain constants in
  `src-tauri/core/src/visualizer.rs` are starting points: `REFERENCE_UP`
  (attack, ~300 ms on a hit), `REFERENCE_DOWN` (release, ~3 s),
  `HEADROOM_DB`, `RANGE_DB`, `REFERENCE_MIN_DB`, `BAND_CURVE`. Adjust after
  more listening. (T13)
- **Bass-heavy tracks draw the highs low.** The gain follows the single
  loudest band. A separate reference for the low and high halves would fix
  it if it bothers. (T13)
- **A starved stream keeps `active` at 1.** The source pads with zeros, so
  the bars fall but the "audio is arriving" signal stays on. Not visible
  today. (T8 verify, D4)
- **No analyser test at a rate other than 48 kHz.** The code reads the
  device rate correctly; a test would pin it. (T8 verify)

### Missing data in the app

- **Likes (the heart).** Dropped (desktop-ui-port L27): in-library already
  means "I want it". The heart becomes the "In your library" toggle, built
  in desktop-ui-port T35. (T10)
- **Undo for removing one song from the queue.** The queue only changes
  when the backend confirms, so putting a row back at its old position is
  not reliable today. Clear already has Undo. (T10)
- **Queue history is library-wide.** History shows "recently played" across
  the app, not this queue's own past. A per-session history needs the core
  to keep one. (T11)
- **Queue "Reset".** The queue reference (ref E) had a Reset button; what it
  should do was never defined, so it was left out. Decide first. (L17)

### Playlist cover toggle (T14)

- After an app restart the restored session does not know which playlist
  it came from: the song cover shows until the playlist is played again.
- Renaming a playlist while it plays hides the toggle until it is replayed.
- The playlist cover may arrive a moment after the song cover when a
  playlist starts.

### Covers and colours

- **CORS lines in the console.** Reading colours from a remote thumbnail
  whose server sends no CORS header logs a browser error the code cannot
  silence. The fallback works; only the log line remains. (T11)

### Design lab

- **The lab's 04 Mix is behind the app.** The changes from the live checks
  (square cover with glow border, bottom bars and wave, blurred cover
  backdrop, no lyric glow or sweep, queue History, cover toggle) were made
  in the app only. Port them back if the lab stays the design source. (L17)

### gpui-ce migration (`odd/tasks/gpui-migration.md`)

- The fullscreen drawing (Svelte canvas) is rebuilt in gpui-ce; the audio
  feed and its analysis in `music-core` are reused as they are. (S6, L9)

## Sidebar (design lab, `design/src/screens/desktop/sidebar/`)

- **The rail keeps the expanded list's choices.** User (2026-11-02): "if a
  change the order or the sort in expanded mode, and then i go with icons
  mode, the configuration maintains." In the lab the Top rail still shows
  pinned playlists in pin order, whatever Show and Sort say. Agreed to wait.
  Done in the app (2026-11-17), still open in the design lab: the Top rail
  follows Show and Sort (Settings → Appearance), without the kind headings.
  A separate "Rail playlists" setting came first; user: "Ok, but that
  option is redundant with other settings dont you think?", so it went
  (`odd/tasks/sidebar-navigation.md`, L12).

## Desktop UI port (`odd/tasks/desktop-ui-port.md`)

The port is done and merged to `main` (2026-11-17). Everything below was
deferred on purpose; each item says where its context lives. Start with
the feature document's `## Resume here` and its `## Log` (L-numbers).

- **Android shows none of the port's new features.** The shared core and
  its migrations (0029-0032) run there, but the Android UI and its FFI
  records (`android/rust/src/*.rs`, which copy fields by name) have no
  pins, descriptions, play history, sleep end of queue / fade / +5 min,
  custom EQ presets or preview flag. Each needs FFI fields and Kotlin UI.
  (T32-T40)
- **Reviewers' non-blocking notes**, all in the T32-T40 entries of the
  feature document:
  - pins and deletes run in deferred transactions; `BEGIN IMMEDIATE`
    would avoid a spurious SQLITE_BUSY when two run at once (T32);
  - cheap tests missing: unpinning a missing playlist, deleting the first
    or last pin, the cascade of a pinned playlist; the exported manifest
    carrying no description; a rename racing a delete for EQ presets
    (T32, T33, T38);
  - a description edit is lost when its save fails; `maxlength` counts
    UTF-16 units where the core counts characters (T33, T38);
  - the play log has no retention limit (about one row per play) (T34);
  - a future migration that rebuilds `tracks` must run with
    `-- no-transaction` and `PRAGMA foreign_keys=OFF`, or the cascades
    wipe plays, playlist tracks and track tags (T34 review);
  - the Queue tab still heads a restored queue "Next from where you left
    off" (T34c).
- **The light theme with adaptive colour** was never tried: the lifted
  colour (OKLCH L >= 0.72) may read weakly on a light background. A
  coloured song followed by a grey one drops its colour at once, without
  the crossfade. (T27)

- **Song rows as the lab draws them.** User (2026-11-07): "the song list
  is for later for now". T14's comparison of the lab's `TrackRow` with
  `src/components/track-row.svelte`: the rhythm behind the playing row
  (refresh S25b), playing bars that follow the music instead of a CSS loop
  (S22), tags hiding by the row's width (560 px, capped at 16rem) instead
  of the window's, the "+N" at weight 500, the row's motion timing. About
  60-90 lines in `track-row.svelte` and `playing-bars.svelte`, plus 30-50
  for a shared rhythm canvas on `src/lib/visualizer-hub.svelte.ts`. No
  core work. (L14)
  The rhythm behind the playing row is done (2026-11-18). User: "Now its
  the moment to put the bar in the song row currently playing", "Always
  while it plays": the player bar's own columns
  (`design/song-row-rhythm/01-player-bar-columns.html`), one Rhythm
  setting and Fine-tune for both, the row's muted text lifted as the
  bar's. Still waiting: playing bars that follow the music, tags hiding by
  the row's width, the "+N" at weight 500, the row's motion timing.
- **The playlist page's look values.** User (2026-11-15): "i wanna that
  the pending looks keeps deffered for now". Built as provisional
  constants in `src/components/playlist/playlist-look.ts`, each with its
  lab alternatives: header backdrop Blurred (Off / Tint / Colour /
  Blurred), fade Reference 1 reach 320 px (Header / Partway / Whole list
  not built), docked toolbar Hint (Neutral / Backdrop, the latter not
  built), glow source Name (Cover), strength 24 % reach 260 px, second
  spot Off (Play / Tools) at 18 %, cover 176 px (232). The toolbar is
  clear over the cover at rest (L20). (T24, L21)

- **Sync for imported playlists.** User (2026-11-16): "#14 its
  deferred". Refreshing an imported playlist against its source rewrites
  its contents, so it needs a design first: what happens to songs the
  user reordered or removed, automatic or on a button. (`sync_id`,
  migration 0028, is unrelated: it identifies a playlist across devices in
  exports.) (desktop-ui-port wave 4, L31)
- **Real BPM and EQ Compare / headroom.** User (2026-11-16): "The BPM
  keeps deffered, and the EQ compare too". BPM needs a tempo analysis the
  core does not have (the Sound tab's Tempo stays hidden). Compare and the
  headroom note need a bypass and a pre-gain in the engine. (desktop-ui-port
  wave 3, L29)
- **Playlist descriptions in exports.** User (2026-11-16): "the
  descriptions in exports for now its deferred". Descriptions (migration
  0030) do not travel in `.musicapp` exports: `transfer.rs` exports and
  imports an explicit column list. Adding them changes a format Android
  also reads, and old exports must keep importing. Replacing a playlist
  already keeps its description. (desktop-ui-port T33, L28)

## Project-wide, found along the way

- **A flaky timing test.** `gapless_measurably_shortens_the_handover`
  (`src-tauri/core/tests/player_progress.rs`) failed once in a full
  `cargo test` run and passed three times alone (gapless on 73-76 ms, the
  limit 500 ms). It measures real playback, so it can lose under the
  suite's load. Worth a retry or a looser bound if it keeps failing.
  (desktop-ui-port T40)

- **Flaky integration tests.** `core/tests/player_progress.rs` fails 1-4
  network or timing tests per run, before and after the fullscreen player
  (baseline in fullscreen-player L12): `a_local_file_still_seeks_natively`,
  `a_saved_youtube_track_streams`,
  `a_stream_can_be_seeked_and_reports_the_real_position`,
  `a_streamed_track_is_cached_and_replays_without_the_network`,
  `gapless_measurably_shortens_the_handover`. Also seen once:
  `engine::reopen_audio_tests::the_decode_a_reopen_rebuilds_is_the_same_audio`
  under a full parallel run (passes alone).
- **Unused import warning** in `src-tauri/core/src/media_controls.rs:22`
  (`Receiver`), seen in the Android build.
- **Native review of the audio tap.** The native review binary is missing
  here; when it is installed, review `f868f04` (the real-time audio tap) on
  its own. An independent verify already found no blocking defects.
