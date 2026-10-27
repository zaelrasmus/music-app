# Feature: library-transfer

Export the library or one playlist to a `.musicapp` file on one device and
import it on the other (desktop <-> Android), so both land the same.
**Status: closed 2026-10-27 (L10), merged into `main` by fast-forward (not
pushed).** Open follow-ups are listed in L7 (none blocking).
Branch: `feature/library-transfer` from `main` (`e072e5e`). Delivery: work-unit
commits on the branch; merge/push are the user's decisions (project practice:
local fast-forward, see android-app.md). Runner: `cargo test -p music-core -j 2`
in `src-tauri`, `cargo build -j 2` in `src-tauri`; Android per android-app.md
"Resume here" build loop.

## Specs

- S1 Export and import. User: "For now i can say a way to export my music,
  like my entire library or a playlist and then, this app can import it and
  add all the songs, it should be possible with the data and ytdlp."
  Accepted design: export carries identity (`source`, `remote_id`,
  `remote_url`) plus metadata; import recreates rows without calling yt-dlp
  (playback resolves streams as today).
- S2 Scope of sources. User: "for now the youtube and souncloud, later we add
  local files." Local tracks are left out of an export and counted, never
  written.
- S3 Playlists keep order and cover. User: "exporting the playlist needs store
  the manual order and the cover art." Manual order = `playlist_tracks`
  positions (both `by_rule` 0 and 1 rows); cover = the user-picked playlist
  image, carried as bytes in the file. Track covers are not carried (they are
  re-fetchable from `remote_thumbnail_url`).
- S4 Fidelity. User: "And then with the same archive, importing that file in
  the android version should land everything how it is in the desktop".
  Carried: tracks with their edited title/artist/album and remote metadata,
  `in_library`, `date_added`; playlists with name, cover, order, source,
  artist rules, excluded tracks. Not carried (accepted): play counts and last
  played, which are per-device history. Assumption: tags and lyrics are out
  of v1 (not discussed).
- S5 Conflicts. User: "A smart way, the app should notice a playlist with the
  same ID or Name, and the user can choose if merge or make a second copy or
  replace. Or you think thats overeenginer? For now replace". Accepted design:
  playlists get a stable `sync_id`; a playlist with the same `sync_id` is
  replaced; no match creates one; a same-name playlist with another `sync_id`
  is never touched. The importer takes the decision as a parameter so the
  merge/copy choice can be added later without a format change.
- S6 File format (accepted proposal): a zip named `*.musicapp` holding
  `manifest.json` (versioned, `"version": 1`) and `covers/<key>.jpg`. Database
  ids never appear in the file; tracks are referenced by `source:remote_id`.
- S7 Both apps (L1: "My phone version and desktop version i wanna found a way
  for sync both"): desktop and Android can each export (library and one
  playlist) and import.
- S8 Import is a merge that never deletes: importing the same file twice
  creates no duplicates; tracks are upserted by `(source, remote_id)`; it
  only ever sets `in_library` to 1, never to 0. A rejected file (bad zip, wrong
  format or version) leaves the database unchanged.

## Tasks

- [x] T1 (S5) Migration 0028: `playlists.sync_id` (unique, backfilled,
      filled by trigger on insert). Route: inline. RED: db test failed
      (0028 file missing); GREEN: db:: 7 passed; full core suite 649 lib +
      all integration suites passed. Commit: see `git log` (feat(core): give
      playlists a sync_id)
- [x] T2 (S1-S4, S6) Core `transfer.rs`: manifest model and export of library
      or one playlist to a path. Route: parent draft + worker mvpn76qa-1-knkr.
      RED: unresolved import; GREEN: 3 export tests. Commit: with T3.
- [x] T3 (S1-S5, S8) Core import from a path, with outcome summary. Route:
      worker mvpn76qa-1-knkr + parent fix (L6). RED: stub, 6 failed; GREEN:
      `--test transfer` 9 passed, bindings ok, desktop build ok. Commit: see
      `git log` (feat(core): export and import the library as a file)
- [x] T4 (S1, S7) Desktop: Tauri commands, TS api, UI (export library,
      import file, export playlist). Route: worker mvpnxxnr-2-vklg (run before
      T5, not in parallel: one long build at a time). No frontend test runner,
      so no RED (adapters/UI only). Checks: `bun run check` 0 errors / 4
      warnings (same as baseline); `cargo build -j 2` ok;
      `--test frontend_boundary --test architecture` 4+5 passed. Not tried in
      the running app. Commit: see `git log` (feat(desktop): ...)
- [x] T5 (S1, S7) Android: FFI, repository, UI with SAF pickers. Route:
      worker mvpo61n7-3-le6u (after T4). No RED (pass-through + UI, no UI
      test setup). Checks: `build-rust.sh x86_64 debug` ok; `assembleDebug`
      BUILD SUCCESSFUL; `testDebugUnitTest` 10/10. Errors use the app's
      snackbar (`host.ask`), not a Toast; a failed export deletes the empty
      picked document. Not run: emulator (none attached) and the phone.
      Commit: see `git log` (feat(android): ...)
- [x] T6 (S1-S8) Close: full core suite, desktop build, Android build,
      independent verify (risk: migration item 1, new dependency item 5).
      Route: gentle-ai-verify mvpop27h-4-1c3l. S1-S6, S8 met; S7 met in
      code, apps not run. Full core suite: first run failed only
      `player_progress::gapless_measurably_shortens_the_handover` (audio
      device timing, no player code changed), unchanged rerun all green (649
      lib + every suite incl. transfer 9). Boundary tests 4+5 passed. Commit:
      this doc update.

- [x] T7 (L8) Startup accepts a migration whose recorded checksum differs
      only by line endings (`db::accept_line_ending_checksums`); a really
      changed migration is still refused. `.gitattributes` pins migrations to
      LF; `core/build.rs` reruns on migration changes; test pins LF. Route:
      inline. RED: LF test listed 27 CRLF files; init failed with "migration
      24 was previously applied but has been modified". GREEN: db:: 10
      passed; real-library copy opens at 28 (8 playlists, 8 sync_ids, 3741
      tracks, integrity ok). Full core suite 652 lib + all suites ok; desktop
      build ok. Commit: see `git log` (fix(core): ...)

## Log

- L1 (2026-10-26) User: "Hey, i have a problem. My phone version and desktop
  version i wanna found a way for sync both. For my use for now, and see how
  escalate to a app. For now i can say a way to export my music, like my
  entire library or a playlist and then, this app can import it and add all
  the songs, it should be possible with the data and ytdlp. What you think?"
- L2 (2026-10-26) User: "for now the youtube and souncloud, later we add local
  files. Since this archive its majorly metadata the size should be cheap
  right? Importing local files make it harder for the syncing in a shared
  folder like google drive. Its hard to make this feature? The feature im
  visualizing, exporting the library or a playlist, exporting the playlist
  needs store the manual order and the cover art. And then with the same
  archive, importing that file in the android version should land everything
  how it is in the desktop"
- L3 (2026-10-26) User: "A smart way, the app should notice a playlist with
  the same ID or Name, and the user can choose if merge or make a second copy
  or replace. Or you think thats overeenginer? For now replace"
- L4 (2026-10-26) User: "yes, start the implementing". Branch created.
  Findings: artist-rule membership needs `in_library = 1` on matched tracks,
  so import must keep that flag (S4/S8); `playlist_excluded_tracks` must
  travel too; existing upsert `youtube::SAVE_REMOTE_TRACK` is the model for
  track import; Android passes files to the core as absolute paths of copies
  (PlaylistViewModel cover picker), so import/export use paths on both sides.
  flate2/miniz_oxide are already in both lockfiles; `zip` is new.
- L5 (2026-10-26) T1 committed `db431cb`. RDD on; native assess for it was
  unavailable (`package-local-binary-missing`), not retried; the independent
  verify in T6 covers the migration. Parent context passed the 150k
  backstop: T2+T3 go to one gentle-ai-worker (same files, sequential),
  starting from the parent's export draft already in
  `src-tauri/core/src/transfer.rs` (not yet in lib.rs, no tests).
- L6 (2026-10-26) Worker done (T2+T3, 8 tests). Parent review: the worker's
  extra rule rejected a whole file for one non-https thumbnail/channel/avatar
  link; changed to drop such optional links (`drop_unsafe_links`) so they
  never reach ffmpeg but an old `http://` thumbnail cannot make a library
  unimportable. RED: new test failed with "damaged"; GREEN: 9 passed. Also
  noted: zip 9.1.2 (deflate-flate2 + flate2 rust_backend) adds nix and
  typed-path; resolving it moved quinn-udp/rustls-platform-verifier to
  windows-sys 0.61.2 (already in the lock). Regenerating bindings left LF-only
  churn in src/lib/bindings/*.ts (no content diff); not committed.
  Rollback on a mid-transaction DB error is not directly tested (all
  rejections fail in validation) -- for T6 verify.
- L7 (2026-10-26) T4 `cba0276`, T5 `507ef05`, T6 verify: no blocking
  defects. Open, non-blocking follow-ups: (1) covers stored before the
  transaction can be orphaned until the next library scan's sweep;
  (2) a hostile 64 MB manifest or huge cover can use a lot of memory (app
  may be killed, nothing saved); (3) remote_url is not checked to match
  remote_id (same provider host only); (4) `"version": 0` is accepted as 1;
  (5) Android deletes the picked document when an export fails, safe only
  if the picker created it; (6) rollback after a DB error mid-transaction is
  reasoned, not tested; (7) gapless timing test failed once, passed on
  rerun. Not run by anyone: desktop app, Android app on a device. Native
  RDD review unavailable for every commit (binary missing).
- L8 (2026-10-26) User: "ok so, i try opening the app after the build. But
  its not opening. I know this is happening for the database sqlite. You can
  check?" Diagnosis on copies of the real library (never the original):
  healthy (integrity ok, still at migration 27); sqlx refused it because
  the checkout of `main` at 14:28 (before this feature) rewrote every
  migration to CRLF (core.autocrlf) while the library recorded LF
  checksums -- except migration 24, recorded from a CRLF copy on Aug 27.
  The phone's recorded checksums are unknown. User: "yeah apply the fix",
  then chose option B: "b, its better". Added T7.
- L9 (2026-10-26) User asked to build and install on the phone. arm64
  release from `f390d35`: `build-rust.sh arm64 release` ok, `assembleRelease`
  BUILD SUCCESSFUL, `adb -s ALWSCP4119401870 install -r` Success
  (0.1.0 / versionCode 1, lastUpdateTime 2026-10-26 20:00:08). Install only,
  no live checks on the phone (android-app.md L13).
- L10 (2026-10-27) User: "everyhting its working, merge to main and close
  the feature". Desktop and phone confirmed working by the user. Closed;
  `feature/library-transfer` fast-forwarded into local `main`, not pushed.
  Non-blocking follow-ups stay as recorded in L7.
