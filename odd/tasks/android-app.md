# Feature: android-app

Phase 4 of `odd/tasks/hexagonal-core.md`: the real Android app on top of
music-core, built from what the Phase 0 spike (`spike/android/`) proved.
**Status: closed 2026-10-26 (L14), merged into `main` by fast-forward
(not pushed).** Open items are deferred, not done: see "Resume here".
Branch: `feature/android-app`, created from `spike/android-playback` (tip
`82f74d4`, the plan commit on top of `7a12b92`). Nothing pushed; push, PR and
merge are the user's decisions.

## Specs

- S1 The hexagonal goal this phase delivers on (hexagonal-core.md, header):
  "make the Rust core independent of Tauri so every UI (Svelte/Tauri desktop
  today, Kotlin on Android, a native desktop GUI later) is a replaceable
  adapter."
- S2 Recorded user decision (hexagonal-core.md, Decisions): "Android UI is
  Kotlin. A Tauri-mobile UI bake-off may happen in Phase 4."
- S3 Phase 4 as planned before the spike (hexagonal-core.md, Phase 4):
  "`ffi` crate with UniFFI", "SAF `LibrarySource`, youtubedl-android
  `StreamResolver`, MediaSession `NowPlaying`", "arm64 ABI split + in-app
  yt-dlp self-update".
- S4 User, after the real-phone check: "the another App playing should be
  fixed i think" (done in the spike, `7a12b92`; must carry over).
- S5 Recorded rule from Phase 1 (hexagonal-core.md, Decisions): "domain logic
  stays in the domain module as plain fns with explicit dependencies; only
  thin ... adapters ... move" -- the Kotlin bridge follows it too: no domain
  logic in `ffi` or Kotlin.

## Decisions (accepted 2026-10-24, L3: every recommendation below)

- D1 Scope of v1. The desktop app has 117 Tauri commands in 22 groups. A
  first Android release could be: library + search + YouTube/SoundCloud
  play + queue + playlists + downloads, with lyrics, equaliser, radio,
  tags, waveform and loudness later. Recommended: that split.
- D2 UI toolkit: Jetpack Compose (recommended: current Android default, works
  with AGP 9 built-in Kotlin) or classic Views.
- D3 Tauri-mobile bake-off (S2): drop it (recommended: the Kotlin path is
  proven end to end on a phone) or keep it as a time-boxed comparison.
- D4 Distribution. Google Play rejects apps that play YouTube outside YouTube
  (so do NewPipe, Seal). Options: GitHub releases with an in-app update
  check (recommended), F-Droid, or sideload only.
- D5 Licensing: youtubedl-android's ffmpeg and library are GPL-3.0
  (`--enable-gpl`, x264/x265/rubberband); desktop ffmpeg is LGPL-3.0; repo
  is MIT. Recommended: accept GPL components as separate programs, ship a
  credits screen with licence texts and source links; a decode-only LGPL
  ffmpeg build is a later option (smaller APK, matches desktop).
- D6 Local library access (shapes T7). SAF gives `content://` URIs, but the
  core's scanner, tag reader and ffmpeg all take file paths. Recommended:
  `READ_MEDIA_AUDIO` + MediaStore, which lets the app read audio files by
  path on Android 13+, so no core change; add a `LibrarySource` port only if
  folders outside media storage are needed.
- D7 Where the code lives: top-level `android/` (`android/rust` own Cargo
  workspace path-depending on `src-tauri/core`, `android/app` Gradle),
  mirroring the spike (recommended), or a member of the `src-tauri`
  workspace (one lock file, but every desktop build then resolves Android
  deps).

## Facts carried over from Phase 0 (verified; details in hexagonal-core.md 0.1-0.7)

- Native init is one JNI call before any UniFFI call; ndk-context is set
  there (`spike/android/rust/src/native_init.rs`).
- ffmpeg + yt-dlp come from youtubedl-android 0.18.1 (`ffmpeg` + `library`);
  LD_LIBRARY_PATH = python `usr/lib` + ffmpeg `usr/lib`; yt-dlp runs through
  `ytdlp-shim`; `updateYoutubeDL(STABLE)` at start (bundled yt-dlp is stale:
  HTTP 403 without it). Package dirs are upstream-private conventions.
- Media3 `MediaSessionService` + `SimpleBasePlayer` (`CorePlayer`) works:
  screen off, notification, Bluetooth buttons. `CoreAudioFocus` handles
  focus.
- Real phone (HONOR X6a, Android 14): first YouTube play 15-20 s (python is
  CPU-bound); ~10 min locked on battery without being killed.
- Build: `build-rust.sh arm64 release` (strip debuginfo; 10 MB .so), 64 MB
  APK. Machine limits: cargo `-j 2`, one long build at a time, Gradle with
  `TMP`/`TEMP` on D: and `-Pkotlin.compiler.execution.strategy=in-process`.

## Tasks

Route: inline unless marked; "worker" only for independent units of several
files (orchestrator Writer rule). Commit per task on the feature branch.
Every task that touches `src-tauri/core` re-runs `cargo test -p music-core
--lib -j 2` and `cargo build -j 2` in `src-tauri` (desktop must not change).

Foundation
- [x] T1 (S1, S5, D7) Create `android/` from the spike: bridge crate,
      shim, bindgen, Gradle app, build script. Keep the spike until T1
      builds and plays on the emulator, then delete `spike/android`.
      Done: package/applicationId `com.kiza2.musicapp`, log tag `MusicApp`,
      `-PappAbi`; `build-rust.sh` derives linker/CC/AR from `NDK_HOME` or
      `ANDROID_NDK_HOME` (no machine paths in the repo). Emulator
      2026-10-24: scanned=2, yt-dlp updated to 2026.10.21, YouTube resolved
      in 7.0 s and played to 53 s, warm replay without a second yt-dlp run,
      no errors. The local tones are queued but replaced by the YouTube
      play 2 ms later (startup demo, unchanged from the spike; goes with
      T6/T16). Commit: `feat(android): move the spike to android/`.
- [x] T2 (S3) One native init: ndk-context + rustls-platform-verifier
      (settle jni 0.21 vs 0.22; add its Kotlin/AAR part). Proof: a core
      HTTPS call (lrclib lyrics fetch) succeeds on the phone.
      Done: jni 0.22 in the bridge (the verifier's `Env`); ndk-context takes
      raw pointers, cpal keeps its own 0.21. Init failure throws a
      RuntimeException into Kotlin. Found: verifier 0.7.0 answered
      `InvalidCertificate(Revoked)` for lrclib's valid CRL-only cert
      (upstream rustls-platform-verifier #221); fixed by 0.7.1 +
      `org.rustls:rustls-platform-verifier` 0.2.0 from upstream's GitHub
      Maven repo (version read from Cargo.lock; its manifest allows the
      cleartext CRL fetch). Proof: `Core.searchLyrics` -> `{lrclib=20,
      netease=5}` on the emulator and on the phone (arm64 release, 17 s
      while yt-dlp resolved in parallel). Commit:
      `feat(android): wire rustls-platform-verifier into native init`.
- [x] T3 (S1) Event bridge: the core's `Events` port (`AppEvent`: covers,
      downloads, scan progress/finished, yt-dlp status, radio) and the full
      `PlayerEvents` (queue, caching) to one Kotlin event stream.
      Done (worker, no core change): `android/rust/src/events.rs`, one
      foreign `Listener` (onState/onProgress/onError/onQueue/onEnded/
      onAppEvent) with typed records/enums copied field by field; caching
      goes through `downloads::caching_*` -> `DownloadActivity`, as on
      desktop. `scan()` now calls `tracks::rescan_library` (the desktop
      rescan command's function; also extracts covers into
      `<filesDir>/covers`). Emulator: ScanProgress x4, ScanFinished, queue,
      LOADING/PLAYING states, 192 progress lines, playback and focus
      unchanged. Mapped but not yet observable: CoverReady, DownloadActivity/
      caching (no download worker, no audio cache until T10), RadioStatus
      (radio unwired, T9), YtDlpStatus (Android updates yt-dlp via
      youtubedl-android, not the core Updater: decide in T4/T19), ended
      (demo loops). Note: player records copy by field access, so a new
      core field does not break the build (AppEvent payloads do). Commit:
      `feat(android): bridge every core event to one Kotlin listener`.
- [x] T4 (S3) Runtime setup as one checked step: youtubedl-android init,
      background `updateYoutubeDL`, env, shim path; fail loudly at start if
      the package layout changed. Pin the version.
      Done (worker): `RuntimeSetup.kt` = init -> layout check -> env (set
      once, before core/update threads) -> background update; a missing
      path throws `RuntimeLayoutException` naming every missing path and
      the version. Version: `youtubedlAndroidVersion` in gradle.properties
      -> both dependencies + `BuildConfig.YOUTUBEDL_ANDROID_VERSION`.
      Emulator: play + resolve start before the update ends; renaming
      cert.pem via run-as gave the loud failure, restored, green again.
      Open: (a) a resolve overlapping a real yt-dlp swap can fail once
      (updater deletes and re-extracts the dir; Kotlin cannot hold the
      core's spawn) -- only after a yt-dlp release; a lock would need the
      shim/core. (b) Fresh install: the bundled yt-dlp is stale (403), and
      the update no longer blocks, so the first YouTube play may fail until
      it lands -- address with T15. (c) Core `YtDlpStatus` stays unwired:
      youtubedl-android's updater is the Android path (T19 shows it).
      Commit: `feat(android): one checked runtime setup step`.
- [x] T5 Core follow-up: an ffmpeg launch failure on a local file says
      "That stream is no longer available..." -- give local files their own
      message (core change, desktop tests).
      Done: the cause was not local-vs-stream but `explain_ffmpeg`'s 404
      branch matching "not found" in the Android linker's `CANNOT LINK
      EXECUTABLE ... library "..." not found`. A launch-failure check now
      runs first: "ffmpeg could not start, so nothing can play. Reinstalling
      the app should fix it." (not transient, not undecodable, so no yt-dlp
      nudge and no other-encoding retry). RED -> GREEN
      `ffmpeg_that_cannot_start_is_not_blamed_on_the_track`; music-core lib
      637 passed / 66 ignored; desktop `cargo build` ok. Follow-up (not
      changed, would alter retry routing): the same broad "not found" also
      shadows the undecodable branch's "decoder not found". Commit:
      `fix(core): name an ffmpeg that cannot start`.

Bridge by feature (thin adapters over the same domain fns the Tauri shell
calls; one Kotlin repository per group; scope per D1)
- [x] T6 player (34 commands): queue, seek, volume, repeat/shuffle, sleep
      timer, restore on start.
      Done (worker, no core change): `android/rust/src/player.rs`, 32 Core
      methods over the same `music_core::player` fns as the desktop
      commands (+ pause/resume for the media session); `output_status` /
      `set_output_device` do not apply (Android routes audio itself).
      Restore on start = `music_core::restore::player` in `Core::new`, as
      desktop: current track + position (core rule: tracks >= 7 min), not
      the whole queue (desktop does not either). Kotlin `PlayerRepository`
      (pure forwarding; CorePlayer calls it on one single-thread executor).
      `set_repeat_one` -> `set_repeat`. Equaliser's 3 commands bridged too
      (startup already restores the curve). Demo moved to `StartupDemo.kt`;
      fixture now Sintel eRsGyueVLvQ (888 s) because a remote track saved
      without a duration never gets one, so it can never resume (core gap,
      recorded). Emulator: every exercised command followed by its
      state/queue event; seek(200) -> force-stop -> relaunch restored
      trackId=4 at 256.1 s. Commit: `feat(android): bridge the player
      commands`.
- [x] T7 (D6) library + tracks + tags + search (24; the plan said 25, the
      four command files register 24): scan, list, edit.
      Done (worker, no core change): `android/rust/src/library.rs`, 24 Core
      methods over the same music_core fns; spike-era `add_folder`/`scan`/
      `tracks`/`TrackInfo` replaced by the desktop-shaped commands (this
      also dropped the spike's "already" error swallowing in the ffi).
      Kotlin `LibraryRepository` (forwarding) + `SharedMusic` (permission
      per API level, `DIRECTORY_MUSIC` path); MainActivity requests
      `READ_MEDIA_AUDIO` (`READ_EXTERNAL_STORAGE` maxSdk 32); a late grant
      reaches the service as an action that re-checks the grant (the service
      is exported). **D6 premise holds on API 37**: scanner, lofty tags and
      ffmpeg all read /storage/emulated/0/Music by path. Emulator: system
      dialog -> granted -> folder added -> ScanProgress -> list shows tags ->
      search finds by title -> tag edit visible in list, reverted -> user tag
      round trip -> shared track PLAYING. Not exercised (bridged only):
      remove_library_folder, set_in_library, set_many_in_library,
      set_many_artists. Not tested: API 26-32 and Android 10 paths.
      Commit: `feat(android): bridge the library, tags and search`.
- [x] T8a (S5) Core: tools resolved through `AppPaths` (`sidecar::resolve`:
      staged bin/, beside the exe, PATH) are never found on Android, so
      collections, search, downloads, covers, loudness and waveform all fail
      with "Could not find yt-dlp". `AppPaths::with_tool_paths` lets the
      host supply them; `resolve` checks a supplied path first and names it
      when it is gone. Desktop supplies none (unchanged). See L4.
      Done: RED (no `with_tool_paths`) -> GREEN 3 new sidecar tests
      (supplied wins over staged; supplied-but-gone names the path; nothing
      supplied keeps the staged copy); music-core lib 640 passed / 66
      ignored; desktop `cargo build` ok. Android `Core::new` passes its
      ffmpeg/yt-dlp to `AppPaths`. Commit: `feat(core): let the host
      supply tool paths`.
- [x] T8 playlists + collections (17).
      Done (worker + T8a): `android/rust/src/playlists.rs`, 17 Core methods
      (14 playlists + 3 collections; count right), forwarding
      `PlaylistRepository`. Emulator: create, add (idempotent), reorder,
      remove, search, rename, play as context (PLAYING, context named),
      mark played, artist rule add/remove, add to library, import, delete;
      rerun leaves no residue. Collections after T8a: search "Blender open
      movie" -> 12 playlists, expand -> 17 tracks, 0 errors.
      `build-rust.sh` now passes D:/ paths to Windows tools (it broke under
      `MSYS_NO_PATHCONV=1`). Commit: `feat(android): bridge playlists and
      collections`.
- [x] T9 youtube + providers + search + radio (9): search, save, play.
      Done (worker; first run errored mid-task, resumed on its tree; no core
      change): `android/rust/src/discover.rs`, 9 Core methods = 7 commands
      in youtube.rs (5) / providers.rs (1) / radio.rs (1) + the 2 radio
      commands the desktop registers from settings.rs (rest of settings is
      T11; search.rs was T7). Radio wired in `Core::new` as desktop:
      `Radio::new` -> `spawn_with_preferences(radio.wrap(..))` ->
      `radio.attach` -> restore. Demo-only `add_youtube_track` removed: the
      demo searches, saves, plays. Forwarding `DiscoverRepository`.
      Emulator (3 runs, 0 errors): YouTube + SoundCloud + YT Music search;
      save idempotent; track artists; play -> PLAYING; radio on -> busy ->
      seeded -> queue end -> station queued and PLAYING -> off; T6 restore
      still at 255.8 s. Notes: a film (Sintel) cannot seed a station
      (yt-dlp finds no mix), so the demo seeds with a music result. Possible
      core follow-up: after a station starts, one more queue event makes
      the radio fetch a second mix (~4 s, same code on desktop). Commit:
      `feat(android): bridge search, saving and radio`.
- [x] T10a (S5) Core: the built-in default download folder is inside app
      data, which no other Android app or file manager can see. The T10
      worker covered it with a Kotlin startup policy (re-point to the app's
      music folder whenever the core reported "default"), which put storage
      policy in the adapter and re-pointed a deliberate reset on the next
      launch. Same decision as L4: `AppPaths::with_default_download_dir`;
      `download_dir::default_dir` uses it, so resolve, "is default" and a
      reset agree. Desktop supplies none (unchanged). RED (no method) ->
      GREEN 3 new tests; download_dir 18 passed; music-core lib 643 passed /
      66 ignored; desktop `cargo build` ok. Commit: `feat(core): let the host
      supply its default download folder`.
- [x] T10 downloads + download_dir + audio_cache (15): Android storage
      locations.
      Done (worker + T10a; no other core change): `android/rust/src/
      downloads.rs`, 15 Core methods; `Core::new` wires the download worker
      with its doorbell, one shared `AudioCache` handed to the player, and
      the background `restore::storage` the folder commands wait on, as
      desktop. Storage: the shared Music folder is refused by the core (a
      library folder; downloads must not be rescanned as local files, and a
      finished download is already a library row), so downloads default to
      `getExternalFilesDir(DIRECTORY_MUSIC)` (no permission, visible to a
      file manager, removed with the app), passed to `Core()`; the audio
      cache stays app-private under `files/cache/audio`. Emulator (0 E / 0
      W): default and reset both = app Music, isDefault=true; download ->
      DONE (309 KB m4a by path); repeat download refused; move to a sibling
      folder and back (moved=1 each); played from file; delete; cache:
      first play 5.8 s, cached second play 0.25 s, abandoned-listen fill,
      limit floor, cache folder move, clear; T6 restore after force-stop:
      track 4 at 347.8 s "where you left off". Notes: the restore check
      must read the whole startup log (the restored state arrives ~40 lines
      in, after the settings restore); a `head -12` there caused one false
      alarm. `free_bytes` is null on Android (core measures Windows only).
      Loudness scan and cover sweep at startup belong to T11. Commit:
      `feat(android): bridge downloads, folders and the audio cache`.
- [x] T11 lyrics, covers, settings, updater, loudness, waveform, infer
      (remaining groups, per D1).
      Scope per D1 (parent): bridged covers (3), `settings`, `decoder_status`
      and the desktop's startup cover sweep; deferred by D1: lyrics (5;
      `search_lyrics` stays as the T2 check), loudness (2) + background
      `loudness::run`, waveform (1), infer (3); not on Android: updater (2),
      yt-dlp is updated by youtubedl-android (T4). Done (worker, no core
      change): `android/rust/src/app.rs` (records destructured, so a new
      core field breaks the build), forwarding `AppRepository`; sweep
      spawned in `Core::new` after the download worker, as desktop.
      Emulator (0 E / 0 W): settings() reads live values (repeat ONE -> ALL
      -> ONE, resume moving); decoderStatus present with the ffmpeg path;
      coverDir; playlist cover set -> coverKey -> clear -> null; a deleted
      playlist is refused; the cleared cover file is gone on relaunch before
      the scan (startup sweep); restore after force-stop: track 4 at 332.5 s
      "where you left off". Commit: `feat(android): bridge covers, settings
      and decoder status`.

Playback adapter (from the phone check)
- [x] T12 (S4) Port `CoreAudioFocus`; add "becoming noisy" (headphones
      unplugged -> pause); play/next after the queue ended -> replay.
      Partly done (worker; first run errored, resumed on its tree; Kotlin
      only): `CoreAudioFocus` already paused on transient/permanent loss,
      resumed only after its own pause, released on STOPPED; fixed: a
      "can duck" loss now pauses and resumes (Android never ducks AAudio
      streams; ducking through the core's volume would save it as the
      user's setting), focus released on player release. New
      `CoreBecomingNoisy` listens only while PLAYING and pauses through the
      session's pause path. Play while the core is STOPPED sends the core's
      `TogglePlayPause`, which replays `queue.current()` (player.rs:982-1000),
      as the desktop play button does. Emulator: call -> pause/resume;
      paused + call stays paused; notification sound -> brief pause;
      another app's GAIN -> pause, no auto-resume; play after the end ->
      PLAYING again. Not provable on the emulator: the noisy broadcast is
      protected (permission denial, no root) -> T14. **Open: Next after the
      queue ended stays stopped** -- core `Next` halts at the end with
      repeat off (player.rs:1002-1015, queue.rs `on_next`); the desktop does
      the same. Needs a decision (L5). Commit (partial):
      `feat(android): audio focus, unplug pause and replay on play`.
- [x] T12b (L5) Core: Next once the queue has run out replays the last
      track, as Play does (desktop and Android).
      Done: `PlayerCommand::Next` with nothing left and the player Stopped
      starts `queue.current()` (the TogglePlayPause path); Next on the last
      track while it plays still stops. RED `next_after_the_queue_ran_out_
      replays_the_last_track` (got `(Some(2), Stopped)`) -> GREEN;
      two_tier_queue 10/10 (incl. the deliberate-stop and ran-out tests);
      music-core lib 643 passed / 66 ignored; desktop `cargo build` ok.
      Commit: `feat(core): Next after the queue ran out replays the last
      track`. Emulator, end to end through the media session after the
      queue ended: play -> PLAYING track 6 again; next -> PLAYING track 6
      (was STOPPED before T12b); 0 errors.
- [x] T13 Full session metadata: title, artist, artwork from the cover
      store, duration, seek bar in the notification.
      Done (worker, Kotlin only): the session's playlist is now the core's
      queue (`QueueState`: current, manual, up next), each item with title,
      artist, duration, artwork URI `<coverDir>/<coverKey>`, seekable;
      `CoverReady` refreshes the queue; per-track position. `now_playing.rs`
      not reused: its lookup is private and Windows-specific (a placeholder
      art rule would be a core change). Emulator: cover fixture -> art
      320x320; uncovered track right after -> no art (nothing stale);
      YouTube -> thumbnail art once kept; Next -> item changes; restore ->
      metadata present; notification seek -> `handleSeek(command=5)` ->
      core position 177.6; screenshot D:/Android/scratch/t13/
      notification.png. Open: a restored, stopped track maps to IDLE, so no
      card until play (decide in T14/T16); the system seek bar sends each
      seek twice (core does both, ~1.4 s on a stream); no album in
      `QueueEntry`. Core follow-up: re-saving a remote track never updates
      its title/duration (old demo row shows "YouTube track"). Commit:
      `feat(android): show the core's queue and track metadata in the media
      session`.
- [ ] T14 Phone matrix: a call (transient focus), wired unplug, 15+ min
      power saving, process death + restore.
- [x] T15 First-play latency (15-20 s on the phone): check whether yt-dlp's
      cache dir persists (HOME points into the python package), prefetch the
      next queued track, measure before/after.
      Done (worker, Kotlin only; emulator numbers): cold first play
      5.3-6.3 s (resolve 4.1-5.1 s), unchanged by the cache dir, which only
      ever held SoundCloud's client id (no JS runtime, so nothing YouTube is
      cached); it now lives in `cache/yt-dlp` (`XDG_CACHE_HOME`), safe from
      youtubedl-android re-extracting python. Prefetch is the core's own
      (`prefetch_next` + `prepare_next`, player.rs ~1954/2295): Next to a
      queued YouTube track 251-254 ms, no resolve. Fresh install (T4 open
      b) was broken: the first update swapped yt-dlp mid-run
      (`zipimport.ZipImportError`), and the bundled 2025.11.12 gets 403
      anyway; fixed: `RuntimeSetup` waits (max 30 s) for the first update
      only while yt-dlp is still the bundled copy (`version()==null`):
      waited 2.8/3.6 s, then played in 6.3/6.5 s. Re-measure on the phone
      (T14/T22): cold first play vs 15-20 s, the first-launch wait on
      mobile data. Follow-ups (core): (1) the next track's prefetch starts
      at PlayQueue, in parallel with the first resolve (two python
      processes on a CPU-bound phone); (2) the core's yt-dlp calls pass no
      `--js-runtimes` (youtubedl-android's own `execute()` passes
      `quickjs:<libqjs.so>`); yt-dlp warns YouTube without a JS runtime is
      deprecated, so this will break when yt-dlp drops it. Commit:
      `fix(android): wait for yt-dlp's first update on a fresh install`.
- [x] T15a (L6, L8) Core: every yt-dlp extraction call passes a
      host-supplied JS runtime (`--js-runtimes`); Android supplies
      youtubedl-android's quickjs, the desktop none (unchanged).
      Done (worker): `sidecar::YtDlp { path, js_runtime }` + `JsRuntime`;
      `YtDlp::command()` is the only builder of a yt-dlp extraction
      (updater's -U/--version and the ignored ytmusic probe excepted); the
      player, stream_urls, playable, download and loudness carry `YtDlp`;
      `AppPaths::with_js_runtime`. RED (undeclared `YtDlp`/`JsRuntime`) ->
      GREEN 3 tests; music-core lib 646 passed / 66 ignored; two_tier_queue
      10/10; player_progress 43/1 failed/2 ignored, the failure
      `a_local_file_still_seeks_natively` (no yt-dlp, fixed sleeps) passed
      3/3 alone: timing flake under load; desktop `cargo build` ok.
      Emulator with quickjs: `JS runtimes: quickjs-2025-04-26`, no
      deprecation warning, but every full extraction ~18-22 s (cold first
      play 24.9/20.4 s). Per L8 Android passes no runtime for now
      (`libqjs.so` stays in the layout check): cold first play 6.3 s, no
      `--js-runtimes` in the shim lines, 0 errors. Commits: `refactor(core):
      carry yt-dlp with its JS runtime` and `feat(android): wire the yt-dlp
      JS runtime, off for now`.

UI (D2)
- [x] T16 App shell + now-playing bar + full player screen.
      Done (worker, Kotlin + resources only): one Core per process in
      `MusicApp` -> `CoreHost` (NativeInit, RuntimeSetup, Core(), restore,
      folders + rescan; idempotent `start()` from activity and service);
      `CoreEvents` (the single Listener) feeds CorePlayer and the UI's
      StateFlows/SharedFlows; UI commands go through the same repositories
      on one "core-calls" thread. Compose: Kotlin + Compose plugin 2.4.0
      (the in-process compiler is Gradle 9.7's 2.4.0, not AGP's 2.2.10),
      BOM 2026.09.00, Material3. Shell with bottom navigation (T17-T19 tabs
      are placeholders), now-playing bar, full player (seek on release,
      shuffle/repeat, volume, loading, error snackbar); Home is a stand-in
      list until T17. StartupDemo now only runs in debug with
      `am start ... --ez demo true`. Emulator (screenshots
      D:/Android/scratch/t16/): restored track in the bar; tap -> PLAYING;
      pause/next/seek/shuffle/repeat/volume reach the core; notification
      still works; playback continues after the activity is destroyed;
      normal launch 0 errors and no autoplay; demo 0 errors. Open for
      T17+: navigation-compose (full player loses Home's scroll), errors
      not kept for screens not collecting, progress recomposes the shell
      5x/s. Core notes: a failed load skips silently to the next track;
      yt-dlp's raw error reaches the snackbar. Commit: `feat(android):
      Compose app shell, now-playing bar and player screen`.
- [x] T17 Library and search screens.
      Done (worker; first run errored, resumed on its tree; Kotlin + res
      only): navigation-compose 2.10.2 + lifecycle-viewmodel-compose 2.11.0;
      each tab keeps its back stack, scroll and ViewModel, the full player
      is a destination. Library: `queryLibrary(sort, direction)` (every core
      Sort except CUSTOM), artists via `groupTracksByArtist`, play from row
      (context "Library"), Play next / Add to queue, tag edit via
      `updateTrackMetadata`, rescan with ScanProgress, music-access card.
      Search: library + YouTube/SoundCloud (`listProviders`) + YouTube Music;
      remote results saved (`saveRemoteTrack`) before play/queue; remote
      searches on their own 2-thread dispatcher so player commands are
      never stuck behind a ~5 s yt-dlp run. Home = recently played.
      Emulator (screenshots D:/Android/scratch/t17/): every brief item
      passed; normal launch 0 errors, no autoplay, restore in the bar. Not
      exercised: the empty-library message. Open: the chosen sort is not
      kept across restarts (the desktop saves it through generic settings
      commands the bridge does not expose); rows do not show a missing
      track's state; yt-dlp's raw error text reaches the UI (core). Test
      data on the emulator: 30 tones in Music/t17-scroll, remote tracks
      174-176. Commit: `feat(android): library and search screens`.
- [x] T18 Playlists, queue, downloads screens.
      Done (worker, Kotlin + res only): Playlists tab as a nested graph
      (list with the core's sorts, create/rename/delete with confirm, a
      playlist screen: play from row as its context + `markPlaylistPlayed`,
      Move up/down via `reorderPlaylistTrack`, remove, cover from the photo
      picker via `setPlaylistCover`/clear, download; Import: collections
      search/expand on `searchDispatcher`, `saveRemoteTracks` +
      `importPlaylist` as desktop). Shared row menu (`TrackMenu`): Play
      next, Add to queue, Add to playlist (added/skipped shown), Download /
      Delete the download, Edit; remote rows save first. Queue screen
      (full screen, from the bar and the player): live queue events,
      remove, Move up/down, play a row, clear. Downloads (from the
      Playlists header): folder, jobs grouped by playlist, cancel, clear
      finished, delete file. Emulator (screenshots D:/Android/scratch/t18/
      01-57): every brief item; normal launch 0 E / 0 W, no autoplay,
      restore in the bar. Open: jobs report state only, no percentage
      (core + bridge); `deleteDownload` sends no event, so an already
      loaded Library/Search row updates its label on the next read; not
      exercised: a FAILED job, a non-YouTube collection search. Test data
      left: remote tracks 177-193 (no delete-track command), a picker image
      in /sdcard/Pictures. Commit: `feat(android): playlists, queue and
      downloads screens`.
- [x] T19 Settings (incl. yt-dlp status) and credits/licences (D5).
      Done (worker; first run errored, resumed on its tree; Kotlin, res,
      assets only): Settings shows `settings()` re-read after each state
      report and changes only through bridged commands (gapless, trim
      silence, normalize + target, volume ceiling, keep abandoned, autoplay
      radio, download folder + move, cache limit/clear/folder, decoder
      status); folders offered are only the app's own per-volume dirs
      (`getExternalFilesDirs`), no SAF writer. yt-dlp: version, last update,
      Update now through one guarded `RuntimeSetup.updateYtDlp` (no two
      updates at once), "JS runtime: off" (L8). Credits: 14 entries, each
      traced to a POM, Cargo metadata, LICENSE or `ffmpeg -L`; 12 licence
      texts as assets with Source/Retrieved headers; rust-crates.txt (226
      crates) from `cargo tree`. Emulator (D:/Android/scratch/t19/): every
      item; normal launch 0 E / 0 W, restore in the bar. Left out: library
      sort persistence (no bridged settings command), equaliser (D1), output
      device. **Release blockers to decide (T21/T22):** the repo has no
      LICENSE file (MIT claim only from package.json); GPL source for the
      exact ffmpeg/python builds is linked to upstream, not the build's own
      source, and their bundled libs (OpenSSL, x264, ...) are not credited
      one by one; QuickJS identity inferred from its version string; the
      arm64 ffmpeg was not run (`-L` read on x86_64). Commit:
      `feat(android): settings and credits screens`.

Release (D4, D5)
- [x] T20 Release build type: signing key (user-owned), R8, versioning,
      arm64-v8a only.
      Done (keystore by the parent per L10; build by a worker): release
      signingConfig from `MUSIC_APP_RELEASE_*` in Gradle's user home; a
      `checkReleaseSigning` task fails release builds naming any missing
      property, debug unaffected. R8 + resource shrinking; keep rules, each
      added after a failure on the emulator: JNA (+ UniFFI bindings, which
      implement JNA types; `UnsatisfiedLinkError ... Pointer`), `-dontwarn
      java.awt.**`, commons-compress ZipExtraField ctors (youtubedl-android
      init), rustls-platform-verifier (README rule; `ClassNotFoundException
      CertificateVerifier` on a YouTube Music search), NativeInit natives
      (explicit). Version once in android/app/gradle.properties
      (`appVersionName=0.1.0`, `appVersionCode=1`; bump the code every
      release). Release ABI arm64-v8a (debug x86_64; `-PappAbi` overrides).
      arm64 release APK 62.8 MB (debug 77.9 MB), apksigner: v2, SHA-256
      d616...40a1 = the L10 key; badging 0.1.0 (1), not debuggable. x86_64
      release-like APK on the emulator: 0 E, library, YouTube + YT Music
      play, download, About, Credits; `--ez demo true` ignored (StartupDemo
      stripped). Note: the emulator now has the release-signed app (uninstall
      before a debug install there). Commit: `build(android): signed,
      shrunk arm64 release build`.
- [x] T21 Update channel per D4 (e.g. GitHub releases + in-app check).
      Done (worker, Kotlin + tests; nothing published): `AppUpdates.kt`
      reads `api.github.com/repos/zaelrasmus/music-app/releases`; an
      Android release is a published (not draft/pre-release) release with an
      asset `music-app-android-<versionName>-<versionCode>.apk`, compared
      by versionCode with `BuildConfig.VERSION_CODE`; desktop releases are
      skipped. Checked at start at most every 24 h (app-private
      SharedPreferences `app_updates/last_check_ms`, written only when
      GitHub answered) and on demand in Settings > About; banner + notes +
      Download opens the browser (no in-app install, no
      REQUEST_INSTALL_PACKAGES). Pure parts unit-tested: RED 10/10 failed ->
      GREEN 10/10 (`testDebugUnitTest`). Emulator (release x86_64): HTTP 200,
      0 releases -> "no Android release yet"; second start throttled;
      offline -> short error in Settings, no dialog; debug-only fixture
      (`--es update_feed`, stripped from release dex) -> banner, notes,
      Download opens Chrome at the asset URL. To publish the first Android
      release: bump appVersionCode (e.g. 0.2.0 / 2), build, attach
      `music-app-android-0.2.0-2.apk` to a normal GitHub release (user's
      decision; not done). Commit: `feat(android): check GitHub releases for
      app updates`.
- [ ] T22 Final phone pass of T14 on the release APK.
      Automated part done (worker, 2026-10-26, HONOR WDY-LX3, Android 14):
      debug build (CN=Android Debug) uninstalled per L11, signed arm64
      release 0.1.0 (1) installed (SHA-256 d616...40a1). PASS: first launch
      (prompt, first yt-dlp update wait 24.8 s, 0 E/W/FATAL, no R8 errors),
      cold first play 40.2 / 23.5 / 18.4 s (resolve 38.4 / 19.2 / 16.4 s),
      Next to a prefetched track 77 ms, HTTPS (YT Music 3.0 s, SoundCloud
      18.7 s, collections 14.2 s, update check HTTP 200), download 15.6 s
      and play from file 0.72 s, notification + lock-screen metadata, 10 min
      screen off on USB (same pid, position kept advancing), force-stop +
      restore (303 s of 307 s), media_session play/pause/next. Findings:
      (1) the phone's 4 Music files are MP4 named .mp3 and lofty picks the
      parser by extension, so the scan rejects all of them (`scanned=4
      errors=4`, Library looks empty; also desktop): scanner.rs:642 should
      guess the type from content, and unreadable paths are not reported
      (scanner.rs ~396); (2) phone YouTube waits are 2-3x the emulator's,
      first update wait close to its 30 s cap; (3) no app icon (launcher and
      artwork fall back to the robot); (4) YouTube-search tracks never got
      artwork (probably no thumbnail saved; unverified); (5) restore 4 s
      early. Left for the user: incoming call, wired + Bluetooth unplug,
      15+ min on battery with power saving, lock-screen controls.
- [x] T23 (L12) Core: the scanner reads a file whose content does not match
      its extension (MP4 named .mp3) by detecting the type from content.
      Desktop gets the same fix. Test-first. (Naming unreadable files in the
      summary is not part of it: the scanner deliberately names only
      abandoned reads, scanner.rs `enum Read`.)
      Done (worker): `scanner::read_metadata` uses `Probe::open ->
      guess_file_type -> read` instead of `read_from_path`; an unrecognised
      content keeps the extension's type, so correctly named files read as
      before. RED `an_mp4_named_mp3_is_read_by_its_content` (scanned=1
      added=0 errors=1, the phone's shape) -> GREEN; baseline test
      `correctly_named_files_read_the_same_tags` (.m4a, .flac); scanner 20
      passed; music-core lib 648 passed / 66 ignored; library_query 10/10;
      desktop `cargo build` ok. Emulator (x86_64 release-like): two MP4s
      named .mp3 added with their tags, one played to PLAYING. Open: (a)
      `lyrics.rs:691` (embedded lyrics) still reads by extension, same
      one-line fix, was outside the allowed files; (b) **decide**: the
      known 245 MB MP4 video named .mp3 used to be Abandoned by the time
      limit (named in `skippedFiles`); now lofty's MP4 parser rejects it
      fast, so it is Unreadable (counted in `errors`, not named). Faster,
      but the summary no longer names it (desktop too). Commit:
      `fix(core): read audio files by their content, not their extension`.
- [ ] T24 (L12) App icon (adaptive launcher icon + notification small
      icon), replacing the default robot.
- [ ] T25 (L12) Tracks saved from a YouTube search get artwork, as YouTube
      Music results already do. Then rebuild and reinstall the release on
      the phone (0.1.0, same key: `install -r`, data kept). Per L13 the
      phone step is install only: no live checks on the phone; verify on
      the emulator, then `install -r` and confirm the installed version.

## Resume here

Feature closed 2026-10-26 (L14): `feature/android-app` fast-forwarded into
local `main` (with Phases 0-3, which it is built on). Nothing pushed,
nothing published on GitHub.

Done and committed: T1-T13, T15, T15a, T16-T21, T22 automated part, T23.
The phone has release 0.1.0 (1) from before T23 (signed with the L10 key).

Deferred (open, not done), in the order to pick them up in a follow-up
feature:
1. T24 app icon (adaptive launcher + notification small icon). Android
   only; verify on the emulator.
2. T25 YouTube-search tracks get artwork (check what the YouTube search
   mapping saves as thumbnail vs YouTube Music; covers.rs
   `ensure_for_track` needs `remote_thumbnail_url`). Then build the arm64
   release and `install -r` on the phone. **L13: install only, no live
   checks on the phone.**
3. T23 follow-ups: same content-based read in `lyrics.rs:691`; and the
   user decides whether the 245 MB file moving from Abandoned (named) to
   Unreadable (only counted) is acceptable.
4. User decisions before any public release: add a repo LICENSE file (MIT
   per package.json; needs the copyright holder's name), and how to give
   the GPL source for the exact ffmpeg/python builds (T19 note).
5. T14/T22 manual checks, by the user on the phone when they want: an
   incoming call (pause, resume; paused stays paused), wired and Bluetooth
   unplug (pause), 15+ min on battery with power saving, lock-screen
   pause/play/next.
Known follow-ups (not scheduled): chosen library/playlist sort is not kept
(no bridged generic settings command); download jobs have no percentage;
phone YouTube waits are 2-3x the emulator's (L8: quickjs stays off);
restore comes back ~4 s early; re-saving a remote track never updates its
title/duration.

Pattern that worked: one worker per task with a self-contained brief
(spec by reference, allowed edit surfaces, verification list); the
parent spot-checks the diff, that src-tauri/android/rust are untouched
when they should be, and the evidence, then commits with the Done note.
Workers sometimes die with a provider error: `subagent_continue` the
same task on its tree instead of starting over. Never run a doc edit and
a `git add` in the same parallel batch (05ce41c recorded an empty doc).
Signing secrets live only in D:/Android/gradle/gradle.properties and
D:/Android/keys/music-app-release.jks; never print them.
Emulator and phone commands are in hexagonal-core.md "Resume here"
(emulator needs `ANDROID_AVD_HOME`; the phone is `adb -s ALWSCP4119401870`,
needs USB debugging allowed and the screen unlocked to launch the app).
Always pass `-s`: with the phone plugged in, a bare `adb` answers for the
wrong device. From Git Bash, set `MSYS_NO_PATHCONV=1` before `adb
push/pull/shell` with device paths (`/data/local/tmp` gets rewritten).

Build loop (from `android/`): `bash build-rust.sh [x86_64|arm64]
[debug|release]`, then in `android/app` with `TMP`/`TEMP` on D:
`./gradlew assembleDebug -Pkotlin.compiler.execution.strategy=in-process`
(`-PappAbi=arm64-v8a` for the phone). Kotlin and the Compose plugin are
pinned to 2.4.0 (android/app/build.gradle.kts): with the in-process
strategy Gradle 9.7's own Kotlin compiler runs, so recheck the pin on any
Gradle upgrade. x86_64 debug Rust ~20 s incremental,
arm64 release ~2.5 min, Gradle ~40 s. The app's startup demo (in
`PlaybackService`) scans `files/music` (two test tones copied from the
emulator's `/data/local/tmp`), runs the T2 lyrics check, then plays a
YouTube track on repeat. Since T16 the demo only runs in debug builds with
`am start -n com.kiza2.musicapp/.MainActivity --ez demo true`. The emulator
has the release-signed x86_64 app: build with `assembleRelease
-PappAbi=x86_64` + `install -r`, or uninstall before a debug install.

## Log

- L1 (2026-10-24) User: "yeah write the plan, to be ready for start it in
  another session"
- L2 Context of L1: the user asked "but we are done with the app in phone
  and its technically ready for ship it? ... Only is missing the UI
  presentation right?"; answer: no -- the spike proved the core runs on
  Android, but the bridge covers 15 functions of 117 commands, core HTTPS
  is unwired on Android, the playback adapter has known gaps, and release
  engineering is not started.
- L3 (2026-10-24) User, asked whether to accept D1-D7 as recommended:
  "Accept all recommendations". Session start: "Read the Resume here
  section of odd/tasks/android-app.md and start Phase 4."
- L4 (2026-10-24) Decision (orchestrator, technical): T8's worker found
  collections fail on Android ("Could not find yt-dlp": only the player
  receives the shim path). Options were B core change (host-supplied tool
  paths in AppPaths), A Kotlin symlinks into the core's private `bin/`
  convention, C defer. Chose B: S5 asks for explicit dependencies, A
  couples Kotlin to a private constant, C only moves the failure to
  T9-T11. Done as T8a, its own commit, test-first.
- L5 (2026-10-24) User, asked what Next should do once the queue has
  ended (stay stopped / replay the last track / restart the context):
  "Replay the last track (recommended)". A core change, so the desktop's
  Next after the end changes the same way. Done as T12b, test-first.
- L6 (2026-10-25) User chose the yt-dlp JS-runtime fix (T15a) before the
  UI: "JS-runtime fix first (recommended)". Decision (orchestrator,
  technical): the player and its helpers only receive a bare yt-dlp path,
  so options were A an explicit `YtDlp { path, js_runtime }` value built
  from AppPaths and carried instead of the path (wider signature change,
  incl. one line in the desktop shell), B a process-wide OnceLock, C A
  with duplicate &Path forms kept for three ignored tests. Chose A: S5
  explicit dependencies (as L4); B is a hidden global; C keeps two APIs
  for test-only callers.
- L7 (2026-10-25) User: "when you are done with t15, you can start with
  t16-t19". UI (D2: Jetpack Compose) follows T15a; T14 still waits for
  the phone.
- L8 (2026-10-25) T15a measured quickjs: every full YouTube extraction
  ~18-22 s instead of ~5-6 s on the emulator (cold first play 20-25 s vs
  ~6 s). User, asked whether to enable it: "Keep it off for now
  (recommended)". The core plumbing ships; Android passes no runtime until
  yt-dlp stops extracting YouTube without one (one-line switch in
  PlaybackService).
- L9 (2026-10-26) User: "when you are done, do t20-t22 for the release and
  try it in my phone". Authorizes T20-T22 after T19 and installing on the
  phone; publishing a GitHub release stays a separate confirmation.
- L10 (2026-10-26) User, on the T20 signing key: "Generate one for me
  (recommended)": a new keystore at D:/Android/keys/music-app-release.jks
  with a random password in D:/Android/gradle/gradle.properties (Gradle's
  user home), both outside the repo; the user backs them up.
- L11 (2026-10-26) User, asked whether to uninstall the debug build on the
  phone (different signature; wipes its app data, not the Music folder) to
  install the release: "Yes, uninstall and install the release".
- L12 (2026-10-26) User, asked whether to fix the T22 findings (scanner
  rejects MP4 files named .mp3; no app icon; no artwork for YouTube-search
  tracks) now and reinstall on the phone: "Fix all three (recommended)".
  Done as T23-T25; the version stays 0.1.0 (nothing published).
- L14 (2026-10-26) User: "ok, for now you can close the feature actually.
  Merge to main". Asked to confirm that the merge brings 82 commits
  (Phase 1 core split, Phases 2-3 desktop UI adapter, Phase 0 spike,
  Phase 4 Android), a fast-forward with no push: "Yes, merge everything
  (fast-forward)". T14, T22 manual part, T24, T25, the T23 follow-ups and
  the licence decisions are deferred.
- L13 (2026-10-26) User: "tell to the worker its not neccesary doing the
  test in live in my phone, when its done installing the app in my phone.
  Thats enough" and "the terminal was closed, the fixed and pending task
  write down so we can resume in another session". The phone step of T25
  is install only.
