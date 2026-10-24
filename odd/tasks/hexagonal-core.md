# Feature: hexagonal-core

Goal: make the Rust core independent of Tauri so every UI (Svelte/Tauri desktop
today, Kotlin on Android, a native desktop GUI later) is a replaceable adapter.

Branch: `refactor/hexagonal-core`

## Decisions

- ffmpeg stays the only decoder (spawned process). A `Decoder` port may wrap it;
  no second decoder.
- Android UI is Kotlin. A Tauri-mobile UI bake-off may happen in Phase 4.
- Strategy: decouple modules from Tauri **in place** (ratcheted by a guard
  test), then move the Tauri-free modules into a separate crate. Moving first
  would fight the module cycles (`engine -> stream_urls -> tracks -> covers`,
  `youtube -> tracks`) and the compiler at the same time.
- Platform ports (`Decoder`, `StreamResolver`, `AudioOutput`, `NowPlaying`,
  `LibrarySource`) are introduced when a second adapter exists to validate their
  shape (Phase 0 spike / Phase 4), not speculatively in Phase 1.
- SQLite/sqlx stays concrete inside the core; no repository traits.
- User decision: no RDD native review for Phase 1; stop after Phase 1.
- Commands: domain logic stays in the domain module as plain fns with explicit
  dependencies; only thin `#[tauri::command]` adapters (same idents, same JS
  arguments) move to `src/shell/commands/`. No SQL in the shell (guarded).

## Coupling inventory (baseline)

- `State<T>` extraction in command handlers (~100 commands).
- `tauri::async_runtime::{spawn, spawn_blocking}` in domain code (~45 sites).
- `AppHandle` + `Emitter` for events: covers, downloads, tracks, updater, player.
- `AppHandle` + `Manager` for paths/state: sidecar, download, download_dir,
  updater, collections, youtube, radio, library, loudness, waveform, playlists.

## Phase 0 — Android spike

Branch `spike/android-playback` (from `refactor/hexagonal-ui-adapter`).
Throwaway code under `spike/android/` (Rust FFI crate in its own Cargo
workspace + a Gradle app); `src-tauri/` changes only where a blocker is
real and the fix belongs in the core anyway, each committed and reported.
Target: emulator `Medium_Phone_API_37.0` (x86_64, Android 17, WHPX). One
real-phone check is still owed before Phase 4 (lock screen, Bluetooth,
battery-saving kills behave differently on hardware).

Versions (pinned 2026-10-23 from the registries): AGP 9.3.3, Gradle 9.7.0,
Kotlin 2.4.21, UniFFI 0.32.2, JNA 5.19.1, media3 1.11.1,
youtubedl-android 0.18.1, NDK 30.0.16248370, JDK 25 (Studio JBR).

Known risks before starting:
- `reqwest` uses `native-tls` -> OpenSSL on Android.
- cpal 0.17's Android backend needs `ndk-context` initialised; a library
  loaded through JNA does not get that for free.

Tasks (each answers one question, verified by an observable result):
- [x] 0.1 Does music-core cross-compile for x86_64-linux-android? Catalogue
      blockers; smallest fix for each. **Yes, with two core fixes.**
      - First build (`spike/android/rust`, `cargo build -j 2 --target
        x86_64-linux-android`, 1m26s): one error, `failed to run custom
        build command for openssl-sys v0.9.117` ("Could not find directory
        of OpenSSL installation"). Cause: `reqwest` in
        `src-tauri/core/Cargo.toml` uses `native-tls`. Everything compiled
        before cargo stopped built for Android (libsqlite3-sys included).
        More blockers may appear after this one.
      - Next: `rustls` on Android only, `native-tls` kept on desktop, by
        moving `reqwest` into target-specific dependency tables
        (`cfg(not(target_os = "android"))` / `cfg(target_os = "android")`).
        Adding rustls alongside is NOT enough: features unify and
        native-tls would still pull OpenSSL. Core dependency change
        (high-risk item 5): verify desktop unchanged, then rebuild.
      - Blocker 1 fixed as planned. reqwest 0.13's `rustls` feature means
        aws-lc-rs + rustls-platform-verifier; aws-lc-sys built for Android
        with neither cmake nor NASM installed. Desktop proof: `cargo tree -p
        music-core -e normal,build -f '{p} {f}' --target
        x86_64-pc-windows-msvc` identical before/after (616 lines);
        `Cargo.lock` only gains Android-only crates, no existing version
        changed; `cargo build` ok; `cargo test -p music-core --lib`: 636
        passed, 0 failed, 66 ignored.
      - Blocker 2: `sidecar.rs` `DEFAULT_TRIPLE` had no Android arm (E0425).
        Fixed with cfg-gated `x86_64-linux-android` /
        `aarch64-linux-android` constants; desktop `cargo check -p
        music-core` ok.
      - Then: build succeeds (28.5s incremental), `libmusic_ffi.so` 3.9 MB.
        One warning only: unused `Receiver` import in `media_controls.rs`
        on Android (left as is).
      - Caveat: the .so NEEDs only `libc.so` and `libdl.so`. The crate
        exports nothing yet, so the linker drops all core code; this proves
        compilation, not linking. Linking of reachable code (AAudio via
        cpal, liblog, sqlite) is proven in 0.2.
      - Runtime debt for 0.2/0.3: rustls-platform-verifier on Android needs
        `rustls_platform_verifier::android::init_hosted` (JNIEnv + Context)
        and its Kotlin component on the app classpath; until then every
        reqwest call (SoundCloud, lrclib, NetEase, ytmusic) fails. Sidecar
        resolution will also fail at runtime on Android (no staged
        binaries); addressed in 0.4/0.6.
- [x] 0.2 UniFFI FFI crate (init, add local track, play/pause, event
      callback) + generated Kotlin bindings.
      - `spike/android/rust/src/lib.rs`: `Core` object (constructor opens
        the db under a given data dir, loads preferences, starts the player
        with ffmpeg path optional, yt-dlp/audio cache off), `add_folder`,
        `scan`, `tracks`, `play`/`toggle`/`pause`/`resume`/`next`/
        `previous`/`stop`/`seek`; `Listener` foreign trait (state,
        progress, error, ended) adapts the core's `PlayerEvents` port
        unchanged; `core_version()` for the first round trip. Sync calls
        that `block_on` the core runtime (callers are JVM threads, never
        runtime threads). No core change was needed.
      - Linking now proven: `libmusic_ffi.so` NEEDs `libaaudio.so`,
        `liblog.so`, `libm.so`, `libdl.so`, `libc.so` only (all system
        libraries; no `libc++_shared.so`). Debug .so is 177 MB (debuginfo).
      - Bindings: `spike/android/uniffi-bindgen/` is a host-only package
        (own workspace, `uniffi = "=0.32.2"` with `cli`) so the Android
        build never compiles the CLI; library mode reads the Android .so
        from Windows. Output `uniffi/music_ffi/music_ffi.kt` (90 KB)
        imports only JNA and the JDK (no coroutines: nothing is async).
        ktlint absent: unformatted, harmless.
      - `spike/android/build-rust.sh`: build .so, generate bindings into
        the app's `src/main/kotlin`, copy .so to `jniLibs/x86_64`. First
        cold bindgen build 2m29s.
- [x] 0.3 Gradle app builds with JDK 25 and loads the .so on the emulator
      (a Rust call returns into Kotlin).
      - `spike/android/app/`: single module, AGP 9.3.3 built-in Kotlin (no
        Kotlin plugin applied), Gradle 9.7.0 wrapper, JDK 25.0.3 (Studio
        JBR) accepted, compile/target SDK 37, min 26, x86_64 only, JNA
        5.19.1 aar the only dependency. `assembleDebug` 41s cold; APK
        178 MB (Rust debuginfo not stripped).
      - Pitfall: `local.properties` must use `sdk.dir=D:/Android/Sdk`;
        single backslashes are property escapes (`D:AndroidSdk`, AGP
        "Invalid file path").
      - Emulator: `adb install` + `am start`; logcat `I MusicSpike:
        music-core 0.1.0`, JNA `libjnidispatch.so` loaded from the APK, no
        crash.
      - Found for 0.4: cpal 0.17.3's AAudio host calls
        `ndk_context::android_context()` from `devices()` and
        `AudioManager::get_frames_per_buffer()` (buffer-size range), which
        panics when uninitialised; JNA's dlopen initialises nothing. Plan:
        `System.loadLibrary("music_ffi")` + an `external fun` taking the
        app `Context`, whose Rust side calls
        `ndk_context::initialize_android_context` and
        rustls-platform-verifier's `init_with_env`.
- [x] 0.4 Rust core plays a local file on the emulator: cpal output +
      ffmpeg from youtubedl-android's `libffmpeg.so`. **Yes, no core
      change.**
      - ndk-context: `NativeInit.kt` (`System.loadLibrary("music_ffi")` +
        `external fun init(context)`) -> `spike/android/rust/src/
        native_init.rs` (`jni` 0.21, same version cpal resolves), which
        calls `ndk_context::initialize_android_context` once (`Once`; the
        crate asserts on double init) with a deliberately leaked global
        ref to the application Context.
      - ffmpeg: youtubedl-android `ffmpeg:0.18.1` alone cannot be exec'd:
        its `usr/lib` lacks `libexpat.so.1`, `libssl.so.3`,
        `libcrypto.so.3`, `libandroid-posix-semaphore.so`,
        `libc++_shared.so`. All five ship in the python package
        (`library:0.18.1`, inside `libpython.zip.so`). Working setup =
        upstream's own: both artifacts, `YoutubeDL.getInstance().init()`
        + `FFmpeg.getInstance().init()`, then
        `Os.setenv("LD_LIBRARY_PATH", "<packages>/python/usr/lib:
        <packages>/ffmpeg/usr/lib")` before any Core call; ffmpeg path =
        `nativeLibraryDir/libffmpeg.so`, which needs
        `packaging.jniLibs.useLegacyPackaging = true`. The core's
        `Command::new` inherits the env, so no core env API is needed.
        The package dirs are upstream-private conventions (fragile across
        youtubedl-android versions).
      - Evidence (logcat, clean reinstall): AAudio
        `openStream() returns 0 = AAUDIO_OK` (Legacy path, burst 2048,
        perf NO) and `requestStart returned 0`; `scanned=1 tracks=1`;
        `play()` -> `state=playing` in 218 ms (12 s AAC tone, cold);
        60 progress ticks 0.0 -> 11.935, `ended`, `state=stopped`; no
        FATAL / CANNOT LINK / panic.
      - Debug APK 142 MB x86_64 (`libffmpeg.zip.so` 38.6 MB,
        `libpython.zip.so` 14.3 MB, unstripped `libmusic_ffi.so`).
        Licensing: ffmpeg artifact POM says GPL-3.0; check `library` too
        before Phase 4.
      - Core follow-up (not fixed in the spike): when ffmpeg fails to
        start for a *local* file (`CANNOT LINK EXECUTABLE`), the player
        reports "That stream is no longer available. Try playing it again
        to fetch a fresh link." -- stream wording for a decoder-launch
        failure.
      - rustls-platform-verifier init still not wired: it uses `jni`
        0.22.4, cpal uses 0.21.1; due in 0.6 if HTTPS from the core is
        exercised.
- [x] 0.5 Media3 MediaSessionService + SimpleBasePlayer: playback continues
      with the screen off; notification controls drive the core. **Yes,
      no core change.**
      - `PlaybackService` (MediaSessionService, owns the Core; init on a
        background thread) + `CorePlayer` (SimpleBasePlayer on the main
        Looper; core Listener callbacks posted there, then
        `invalidateState()`); MainActivity only `startService`s it.
        media3-session/common 1.11.1 (guava comes with media3-common).
        Manifest: FOREGROUND_SERVICE, FOREGROUND_SERVICE_MEDIA_PLAYBACK,
        POST_NOTIFICATIONS, `foregroundServiceType="mediaPlayback"`.
      - Pitfall: inside a MediaSessionService subclass a bare `Listener`
        resolves to the inherited `MediaSessionService.Listener`; import
        the core's as `uniffi.music_ffi.Listener as CoreListener`.
      - Evidence (two 30 s tones): `dumpsys media_session` ->
        `state=PLAYING(3)`, media button session = this app; foreground
        media notification (`flags=...FOREGROUND_SERVICE category=transport`,
        title "Tone 440"). Screen asleep (`mWakefulness=Asleep`): progress
        6.175 -> 16.46 s over 10.26 s wall, 52 ticks, process alive.
        Asleep, via `cmd media_session dispatch`: pause ->
        `handleSetPlayWhenReady(false)` -> core `state=paused`; play ->
        `state=playing`; next -> `handleSeek(command=9)` -> trackId 2 -> 3.
        Screen on: `input keyevent KEYCODE_MEDIA_PAUSE/PLAY/NEXT` and taps
        on the notification's pause/play/next buttons give the same
        transitions. No crash-buffer entries.
      - Emulator quirk, not an app issue: `input keyevent` media keys
        while asleep never reached MediaSessionService (0 "Sending
        KeyEvent" lines); `cmd media_session dispatch` did. Recheck with a
        Bluetooth headset on the real phone.
      - Gap for Phase 4: once the queue has ended (core `stopped`),
        play/pause/next from the notification reach `handleSetPlayWhenReady`
        / `handleSeek` but the core stays `stopped` (Resume on a stopped
        player is a no-op, and next past the end has nowhere to go). The
        adapter must map play-after-end to a replay (`play(ids, 0)` or the
        current item), as ExoPlayer users expect.
      - Not tested: audio focus (another app playing, a call), becoming
        noisy (headphones unplugged), Doze over minutes, battery-saver
        kills -- real-phone check. No wake lock was needed on the emulator
        for 10 s asleep; AAudio's own stream kept the process running.
- [x] 0.6 yt-dlp through youtubedl-android: resolve one track, measure
      latency and peak RAM, play it. **Yes, no core change.**
      - Route: `spike/android/rust/ytdlp-shim` (own workspace member,
        staged as `jniLibs/x86_64/libytdlpshim.so` so it lands executable
        in nativeLibraryDir) stands in for the yt-dlp executable: it runs
        the sibling `libpython.so` on the zipapp at `$YTDLP_SCRIPT`, logs
        duration + resolved host only, and passes stdout through
        unchanged. So the core's real path runs (`play` -> stream_urls ->
        `youtube::resolve_stream_url` -> `Command::new(yt_dlp)`).
        PlaybackService sets PYTHONHOME, SSL_CERT_FILE, HOME, TMPDIR,
        YTDLP_SCRIPT the way `YoutubeDL.execute()` does; the core's
        children inherit them. FFI: `Core(..., yt_dlp, ...)`,
        `add_youtube_track(video_id)` via `youtube::save_remote_track`.
      - First blocker: youtubedl-android 0.18.1 bundles yt-dlp
        `2025.11.12`; it resolved, but the adaptive audio fetch got HTTP
        403 (core: "YouTube refused this stream..."). Desktop's sidecar
        `2026.08.18` fetched the same video on the same network. Fix:
        `YoutubeDL.getInstance().updateYoutubeDL(context,
        UpdateChannel.STABLE)` on the init thread before any resolve; it
        rewrites the same file `YTDLP_SCRIPT` names. First run `DONE` in
        5.5 s -> `2026.10.21` (`version()` reports null before any
        update); next launch `ALREADY_UP_TO_DATE` in 780 ms. A core
        format-fallback on 403 was proposed and rejected: it would change
        desktop behaviour to compensate for a stale library.
      - Evidence (video `aqz-KE-bpKQ`, Big Buck Bunny, CC BY, 635 s;
        yt-dlp's old fixture `BaW_jenozKc` is now unavailable): cold
        `play()` -> `state=playing` 6.41 s (resolve 5.24 s), warm 0.83 s
        with no second python run (StreamUrlCache hit); second launch
        5.87 s / 0.74 s, progress to 76.6 s; no FATAL/panic.
      - RAM: app ~197-216 MB resident; python child peaks ~65 MB for the
        ~5-8 s resolve, then exits; shim 3.7 MB. APK +4.6 MB for the shim.
      - Not exercised: music-core's reqwest HTTPS (this path never uses
        it), so rustls-platform-verifier Android init is still owed for
        SoundCloud/lrclib/NetEase/ytmusic.
- [x] 0.7 Findings and the decisions they imply for Phase 4.
      - Verdict: the Tauri-free core works as an Android engine, driven
        by a Kotlin UI through UniFFI. Local playback, a media session
        with the screen off, and YouTube resolve + play all ran on the
        emulator. Core changes needed: two, both in 0.1 (rustls for
        reqwest on Android; Android sidecar triple). The ports decision
        holds: the existing `PlayerEvents` port was enough for the
        Kotlin side, and no new port was needed to get this far.
      - Implied for Phase 4 (recommended; nothing here is decided by the
        user yet):
        1. Native init is one JNI call before any UniFFI call: set
           ndk-context (cpal needs it) and, in the same call,
           rustls-platform-verifier (still unwired; needed before any
           core HTTPS: SoundCloud, lrclib, NetEase, ytmusic). Its `jni`
           0.22 vs cpal's 0.21 must be settled first.
        2. Decoder and resolver come from youtubedl-android (`ffmpeg` +
           `library`, both needed): ffmpeg needs python's `usr/lib` on
           LD_LIBRARY_PATH; yt-dlp runs through a shim that the core
           treats as its yt-dlp path. The package dirs are
           upstream-private conventions, so pin the version and recheck
           them on every bump.
        3. The yt-dlp bundled in the artifact is stale on day one:
           call `updateYoutubeDL(STABLE)` at service start, before any
           resolve (5.5 s the first time, under 1 s when current). This
           is the Android counterpart of the core's own updater; the
           core's updater (`--update-to` on the sidecar) should not run
           against the shim.
        4. The Android player adapter must map play/next after the
           queue has ended to a replay; the core treats Resume on a
           stopped player as a no-op.
        5. Release build: strip the Rust .so (the debug one is 177 MB);
           budget about 55 MB for ffmpeg + python per ABI; ship
           arm64-v8a, plus x86_64 only for the emulator.
        6. Core follow-up: an ffmpeg launch failure on a local file
           reports stream wording ("That stream is no longer
           available...").
      - Real-phone check (2026-10-24, HONOR X6a WDY-LX3, arm64-v8a,
        Android 14 / API 34, MagicOS 8.0): `build-rust.sh arm64 release`
        (strip = "debuginfo": libmusic_ffi.so 177 MB -> 10 MB) + `gradlew
        assembleDebug -PspikeAbi=arm64-v8a` -> 64 MB APK, sideloaded over
        adb. Results:
        - Loads and plays: yt-dlp update `DONE` 2.6 s, AAudio
          `AAUDIO_OK`, scan ok. YouTube resolve **19.2-19.7 s** (5 s on the
          emulator; python spent 17 s of CPU): first play of a stream is
          CPU-bound on a budget phone -- a Phase 4 latency item
          (prefetch, keep a warm resolver, or a lighter resolver).
        - Screen off 60 s on USB: same pid, progress 50.4 -> 110.9 s;
          MagicOS killed other idle apps meanwhile, not this one.
        - Controls asleep: `cmd media_session dispatch` and `input
          keyevent` media keys both reach the session (the emulator's
          keyevent failure was an emulator quirk). Volume keys route to
          the session.
        - Bluetooth headset buttons (user): `com.android.bluetooth` sent
          MEDIA_PAUSE / MEDIA_PLAY -> `handleSetPlayWhenReady` -> core
          paused / playing. Pass.
        - Another app playing (user): both played at once -- the spike
          asked for no audio focus (Media3 manages focus only for
          ExoPlayer). Fixed in the spike: `CoreAudioFocus.kt`, driven by the
          core's state (request on entering `playing`, abandon on
          `stopped`; loss -> pause; transient loss -> pause and resume on
          gain; duck left to Android so the saved volume is untouched;
          a refused request -> pause). Phone: `audio focus request ->
          granted` at 10:00:49.47; opening a video in the YouTube app ->
          `audio focus change -> loss` at 10:00:54.81 -> core `paused`,
          no progress after 10:00:54.76. Transient loss (a call) not yet
          tested.
        - On battery, screen locked: run 1 played ~4 min until the
          one-track queue ended (resume saved 630.56 of 635 s; user saw
          it "paused"); process alive, not killed. Run 2 (repeat one):
          ~10 min wall time, cable out for part of it, same pid,
          continuous progress (619.5 s at 09:52:41), no exit record. Not
          proven: 15+ min, the loop itself, and whether MagicOS power
          saving was on (`settings global low_power` read 0).
        - Not done yet: unplugging wired headphones, an incoming call.
      - Open, needs the user: (a) licensing: youtubedl-android's ffmpeg
        artifact is GPL-3.0 (bundles x264/x265); the `library` licence
        and the desktop sidecar's licence are unchecked; a custom
        decode-only ffmpeg build is the alternative. (b) The rest of the
        real-phone check (wired unplug, a call, a 15+ min battery-saver
        run); the results so far are above. (c) Whether the Tauri-mobile UI bake-off still happens.

## Resume here (handoff written 2026-10-23, end of a long session)

Read this section first, then `## Phase 0`. Everything below is verified
unless marked otherwise.

### Where things are
- Branches (nothing pushed; push/PR/merge are the user's decisions):
  `refactor/hexagonal-core` (Phase 1) <- `refactor/hexagonal-ui-adapter`
  (Phases 2, 3, dev-data isolation, release build; tip `bab6fd4`) <-
  `spike/android-playback` (Phase 0, current).
- Workspace: `src-tauri/` = Cargo workspace, app crate `music-app`
  (`src/lib.rs` composition root, `src/shell/` Tauri adapters) + Tauri-free
  `music-core` (`src-tauri/core`). Frontend calls go only through
  `src/lib/api/` (guarded by `src-tauri/tests/frontend_boundary.rs`).
- Debug builds keep their data in `%APPDATA%\com.kiza2.music-app\dev\`
  (seeded once from the real library); release uses the real folder.
- Spike: `spike/android/rust/` = its own Cargo workspace (crate `music-ffi`,
  cdylib, path dep on `src-tauri/core`, lock seeded from
  `src-tauri/Cargo.lock`, `.cargo/config.toml` with absolute NDK
  linker/CC/AR paths, API 26). `spike/android/app/` (Gradle) does not exist
  yet.

### Machine facts (needed for every command)
- Build/test ONE target at a time with `-j 1`/`-j 2` (15 GB RAM; higher
  parallelism exhausts the paging file and corrupts `target/`). Full Rust
  suite ~9 min; `player_progress` alone ~5 min. Release build ~20 min with
  `CARGO_BUILD_JOBS=2 bun run tauri build`.
- Frontend checks: `bun run check` (svelte-check `--tsgo`, baseline 0 errors
  / 4 warnings), `bun run build`. Svelte files: `npx -y @sveltejs/mcp
  svelte-autofixer <file>`. No frontend test runner.
- Known flaky (ffmpeg timing under load, pass on rerun):
  `gapless_measurably_shortens_the_handover`, `engine::reopen_audio_tests::*`.
- C: has ~3.3 GB free. Keep anything large on D:.
- Android user env vars (set and verified): `ANDROID_HOME=D:\Android\Sdk`,
  `GRADLE_USER_HOME=D:\Android\gradle`, `ANDROID_USER_HOME=D:\Android\user`,
  `JAVA_HOME=D:\Android\Studio\jbr` (JDK 25.0.3; if Gradle rejects it, use
  `C:\Program Files\Eclipse Adoptium\jdk-21.0.4.7-hotspot`),
  `NDK_HOME=D:\Android\Sdk\ndk\30.0.16248370`. SDK: platform android-37,
  build-tools 36.0.0, platform-tools, cmdline-tools. Rust targets installed:
  `aarch64-linux-android`, `x86_64-linux-android`.
- Emulator: AVD `Medium_Phone_API_37.0` (x86_64, Android 17, WHPX works).
  Start with `D:\Android\Sdk\emulator\emulator.exe -avd
  Medium_Phone_API_37.0 -no-snapshot-save -no-boot-anim`. Emulator
  37.2.12 ignores `ANDROID_USER_HOME` for AVDs: set
  `ANDROID_AVD_HOME=D:\Android\user\avd` (verified 2026-10-23). From Git
  Bash, launch it detached through PowerShell `Start-Process` (`cmd /c
  start /min` gets its `/min` path-mangled and silently starts nothing),
  and always put a `timeout` on `adb wait-for-device`. Then `adb wait-for-device` and poll
  `adb shell getprop sys.boot_completed` until 1 (~2 min first boot).
  `adb` = `D:\Android\Sdk\platform-tools\adb.exe`.

### User decisions and preferences in force
- Android UI is Kotlin (a Tauri-mobile bake-off may come later). Emulator
  instead of a USB phone for the spike; one real-phone check is still owed.
- No RDD/native review for this work. Commit per task on the feature branch
  (Conventional Commits); never push.
- Reply in English, concise; verify claims before agreeing.
- Pending user action: install
  `src-tauri/target/release/bundle/nsis/music-app_0.1.0_x64-setup.exe`
  (replaces the Sept-10 build at `D:\Apps\music-apptest\music-app\`, which
  cannot open the migrated database).

### Next actions, in order
1. Phase 0 (0.1-0.7) is done and committed; 0.7 lists the findings, the
   implied Phase 4 decisions and the three open user decisions.
   Loop: `bash spike/android/build-rust.sh`, then in `spike/android/app`
   `JAVA_HOME='D:\Android\Studio\jbr' ./gradlew assembleDebug`, `adb
   install -r app/build/outputs/apk/debug/app-debug.apk`, `adb logcat -c`,
   `adb shell am start -n com.kiza2.musicspike/.MainActivity`, `adb logcat
   -d -s MusicSpike:*`. Two 30 s tones sit in the app's `files/music`
   (sources in `D:\Android\scratch\spike-audio\`); a reinstall keeps
   them. Since a reboot, `/tmp` does not exist in Git Bash: use
   `D:\Android\scratch\`, and run Gradle with `TMP`/`TEMP` pointed there
   (a stale Kotlin daemon temp dir otherwise fails `compileDebugKotlin`).
   adb paths starting with `/sdcard` need `MSYS_NO_PATHCONV=1`.
2. Real-phone check done (results under 0.7; audio focus added,
   `7a12b92`). Remaining phone items moved to android-app.md T14.
3. Next: Phase 4 -- start from `odd/tasks/android-app.md` "Resume here".

## Phase 1 — Tauri-free core (desktop, no behaviour change)

- [x] 1. Baseline checks + architecture ratchet test (allowlist of modules that may reference `tauri`)
- [x] 2. Replace `tauri::async_runtime` in domain code with tokio
- [x] 3. Event-sink port replacing `AppHandle` + `Emitter` outside adapters
- [x] 4. App-paths injection replacing `AppHandle` + `Manager` path/state lookups
- [x] 5. Move command handlers into `shell/commands/` adapters (by area, several commits)
- [x] 6. Cargo workspace: move Tauri-free modules into a `core` crate without a `tauri` dependency
  - Layout: `src-tauri/` stays the workspace root and the Tauri app package
    (Tauri CLI, `target/`, `Cargo.lock`, `binaries/` unchanged); new member
    `src-tauri/core/` = package `music-core`, lib `music_core`.
  - Moves: every `src/*.rs` except `lib.rs`/`main.rs`; `migrations/`;
    integration tests except `architecture.rs`.
  - Known adjustments: `sidecar` dev lookup of `binaries/` becomes
    `CARGO_MANIFEST_DIR/../binaries`; `collections::search` and
    `tracks::artist_link_for` become `pub`; core version must match the app
    (lrclib sends `CARGO_PKG_VERSION` as its User-Agent).
    `TAURI_ENV_TARGET_TRIPLE` is a CLI-set env var, so it still reaches core.
  - Guard: the compiler now enforces the boundary; `architecture.rs` checks
    the core manifest has no `tauri*` dependency and the shell holds no SQL.
- [x] 7. Typed command/event contract with generated TS types
  - ts-rs derives on core boundary types (contract lives in the Tauri-free
    core; tauri-specta rejected: it would anchor the contract in the shell).
  - Generated into `src/lib/bindings/`; a freshness test exports to a temp
    dir and compares (tests never write into the repo unless
    `UPDATE_BINDINGS=1`). Event names + payload map generated from the
    shell's wire constants. Typed `invoke` signatures are Phase 2.

## Phase 2 — Dumb Svelte adapter

Branch: `refactor/hexagonal-ui-adapter` (stacked on Phase 1, `4dea3c7`).

Decisions:
- Domain settings move to the core (SQLite): volume, muted, repeat, shuffle,
  volumeCeilingDb, normalizeLoudness, targetLufs, gapless, trimSilence,
  outputDevice, equalizerGains/Enabled, keepAbandoned, audioCacheLimitBytes,
  downloadFolder, cacheFolder, autoplayRadio, resume. Presentation settings
  stay in each UI (sorts, sidebar, extras toggles).
- Existing user values in plugin-store `settings.json` are imported once by
  the Tauri shell and handed to the core; the core never knows plugin-store.
  The legacy file is left in place.
- The core applies its settings at startup (before the webview asks), so the
  UI needs a way to read current player state instead of relying on the
  echo of its own pushes.
- Radio autoplay becomes a `PlayerEvents` decorator in the core (same pattern
  as `NowPlaying`); `decide` is ported to Rust with tests.
- Typed API module last, so it only types commands that survive.

- [x] 1. Restore the frontend typecheck (TS 6 + `@typescript/native` alias, `--tsgo`); record baseline
  - `typescript ~6` (6.0.3) + `@typescript/native` = TS 7.0.2 (provides `tsc`);
    `check` scripts use `--tsgo`, as svelte-check 4.7.4 requires.
  - First run: 2 errors (one TDZ complaint on `maxExpanded` in
    `provider-search.svelte`; harmless at runtime because `$derived` is lazy)
    and 4 warnings. Declaration moved above its first use.
  - Baseline now: `bun run check` 0 errors / 4 warnings (pre-existing
    `state_referenced_locally` etc.); `bun run build` succeeds.
- [x] 2. Core settings store (migration + typed `Settings`) and one-time legacy import in the shell
  - `core/migrations/0027_settings.sql` (key/JSON rows); `core/src/settings.rs`:
    one `settings!` table declares each field once -> `Settings` field,
    default, key, and a typed `Setting` variant, so `save` cannot write a
    wrong-typed value. `load` never fails; a corrupt row costs one field.
    `import_legacy` is once-ever (marker row, same transaction), never
    overwrites, ignores presentation/unknown keys.
  - Defaults verified against every frontend `readSetting` fallback: all 18
    match. `Settings`/`Resume` exported to bindings.
  - `shell/legacy_settings.rs` reads plugin-store `settings.json` via
    `resolve_store_path` (same AppData path as the JS `LazyStore`) and imports
    in setup right after DB init. Missing/empty file: skipped without the
    marker, so a later launch can still import. Never writes the file;
    failures are logged, never block startup.
  - Interrupted once (terminal closed mid-worker); partial core work was
    reviewed and kept, the rest finished by a second worker.
  - Checks: core settings 8 tests (10 matching filter), bindings 1,
    library_query 10 (migration applies), app lib 3, architecture 4;
    `bun run check` 0 errors / 4 warnings; build links; baseline warnings
    only. Not exercised end-to-end against a real `settings.json` yet.
  - Paused here at the user's request.
- [x] 3. Core applies and persists domain settings; remove JS restore/push code for them
  - 3a (Rust): `Preferences` handle (in-memory snapshot + one ordered writer
    task); startup applies saved settings through the same paths the JS
    pushes used; player-owned settings persisted by the coordinator from its
    own state (so clamping and the volume->unmute rule are what gets saved);
    folders/cache limit/autoplay persisted by their domain fns; new commands
    `settings`, `request_player_state`, `set_autoplay_radio`. JS unchanged
    (its pushes now resend identical values).
  - 3a was split after a worker ran out of budget twice on it as one unit:
    3a-1 `Preferences` handle; 3a-2 coordinator persistence +
    `request_player_state`; 3a-3 startup apply, non-player persistence,
    `settings`/`set_autoplay_radio`.
  - 3a-1 done: `core/src/preferences.rs` (shared `Arc<Mutex<Settings>>`, one
    writer task on the core runtime, unchanged values skipped, `flush` for
    deterministic tests); `Settings::apply` became `pub(crate)`. RED: 10
    compile errors (no `Preferences`); GREEN: 5 tests. Settings tests 8 still
    green; check shows baseline warnings only. Commit `04787c6`.
  - 3a-2: the coordinator saves each player setting from its own state right
    after applying the command (clamped volume/ceiling/LUFS, volume change
    unmutes, EQ gains read back from the filter, output device saved as
    chosen even if unplugged). `spawn` keeps its signature (no persistence);
    `spawn_with_preferences` is what the app uses. New
    `PlayerCommand::RequestPlayerState` + `request_player_state` command
    (handlers 113 -> 114, addition only). Setup builds `Preferences` after
    the legacy import and manages it.
    RED: `settings_persistence` failed to compile (no `spawn_with_preferences`,
    no `RequestPlayerState`); GREEN: 4 tests. Full per-target `-j 1`: core
    lib 615/66, settings_persistence 4, two_tier_queue 9, playlists 23,
    library_query 10, bindings 1, player_progress 44/2, app lib 3,
    architecture 4; check baseline warnings only; build links. Commit
    `8da6c9c`.
  - 3a-3: new `core/src/restore.rs`: `player()` sends the saved settings
    through the normal commands (volume before mute; output device even
    when `None`; EQ bands only for a curve of `BAND_COUNT` bands, since the
    engine starts flat); `storage()` restores the cache limit, the download
    folder and (only if one was chosen) the cache folder, never fails, and
    keeps a saved folder that cannot be used right now. Setup calls
    `player()` right after spawning the coordinator and spawns `storage()`.
    `set_download_folder`/`set_cache_folder` save the choice once accepted
    (as typed, not canonicalized); `set_audio_cache_limit` saves the limit
    the cache accepted (it has a floor). New commands `settings` and
    `set_autoplay_radio` (handlers 114 -> 116, additions only).
    RED: `restore_settings` failed to compile (no `restore`, old
    signatures); GREEN: 6 tests, including "restoring rewrote nothing".
    Suite `-j 1`: core lib 614/1/66 (known flaky
    `reopen_audio_tests::the_rebuild_starts_where_it_was_asked_to`; passed
    on rerun), restore_settings 6, settings_persistence 4, two_tier_queue 9,
    playlists 23, library_query 10, bindings 1, player_progress 44/2, app
    lib 3, architecture 4; clippy 0 errors; build links; `bun run check`
    0 errors / 4 warnings.
    Known gap for 3b: the startup toast for a folder that could not be
    restored now has to come from the UI comparing `settings()` with the
    folder in use.
  - 3b-1 (core prep): `Preferences` writer drains everything queued and
    keeps only the latest save per key, never across a flush (`816c5fc`;
    replaces the frontend's 400 ms EQ debounce). `restore::StorageRestored`
    is marked when `storage()` finishes (even on fallback); the five folder
    commands wait on it, so an early "which folder?" cannot answer with the
    default and a change cannot be undone by a late restore. RED: 2 missing
    items; GREEN: restore_settings 7, settings_persistence 4, preferences 6,
    app lib 3, architecture 4; build links.
  - 3b-2 (Svelte): `coreSettings()` in settings.svelte.ts reads the core's
    `settings` (typed by the generated `Settings`). Player: no more
    `restorePreferences`, setters no longer write settings, the store asks
    `request_player_state` once its listeners exist. Devices, equalizer
    (400 ms save debounce removed; core merges writes), cache, radio
    (`set_autoplay_radio`) and both folder stores read instead of push. The
    "saved folder unavailable" toast now compares the saved choice with
    `isDefault` of the folder in use (the core answers only after its
    restore). Only `resume` still uses plugin-store (task 4).
    No frontend test runner, so no RED: verified by `bun run check` 0 errors
    / 4 baseline warnings, `bun run build`, svelte-autofixer on
    `+page.svelte` (no issues), and a grep showing no domain
    `readSetting`/`writeSetting` left except `resume`.
    Manual launch by the user (first real run, legacy import included):
    "it works" -- settings came back and changes persisted across restart.
  - 3b (Svelte): stores read from the core; domain `readSetting`/
    `writeSetting` and restore pushes removed (`resume` stays until task 4).
- [x] 4. Resume position owned by the core
  - The coordinator saves `resume` from `emit_progress` (the one place every
    progress report passes): a current track, a position above zero, at
    most every 5 s (`resume_due`, unit-tested), same rule the frontend used.
  - `restore::player` sends `Restore` last, after device and volume.
  - Gap found while removing the frontend code: the restored track's
    position was emitted before the webview listened, and
    `request_player_state` only resent the state, so the bar would show 0:00.
    `RequestPlayerState` now also reports the position (state first; the
    restored `resume_at`, otherwise the last position). A first version of
    the test passed falsely by reading the restore's own earlier tick; fixed
    to require a new tick, observed RED, then GREEN.
  - Frontend: `rememberPosition`/`restorePlayback` removed. plugin-store now
    holds only presentation keys (sorts, sidebar, extras toggles).
  - Checks so far: resume unit 2, restore_settings 8, settings_persistence 5
    (playback test played real audio, no SKIP); `bun run check` 0 errors /
    4 warnings; build; autofixer clean. Full suite `-j 1`: core lib 617/66,
    restore_settings 8, settings_persistence 5, two_tier_queue 9, playlists
    23, library_query 10, bindings 1, player_progress 44/2, app lib 3,
    architecture 4; clippy 0 errors; build links. Manual resume check after
    a restart: pending with the user.
- [x] 5. Radio autoplay in the core
  - 5a (core): `core/src/autoplay.rs`. `decide` ported from
    `radio-decision.ts` (same guard order, `FRUITLESS_LIMIT` 3). `Radio`
    holds the session (offered/exclusions, held station, fruitless count,
    own context) and `Autoplay<E>` wraps the player's event sink like
    `NowPlaying`, so the coordinator is untouched. `StationSource` port
    (`Providers` -> `radio::station_for`). `RadioStatus {busy, seededBy,
    notice}` goes out as `radio-status` (notice only on the first failure,
    replacing the toast); `radio_status` command; `set_autoplay_radio` now
    goes through `Radio::set_enabled` (turning on asks for the queue).
    `PlayerHandle` is `Clone`. Handlers 116 -> 117; event contract 11.
  - Behaviour fix vs the JS: a queue ending while a fetch is in flight now
    plays that fetch instead of starting a second one.
  - Tests: 14 unit (decide guards; prefetch-then-play as its own context;
    off; repeat; exclusions accumulate across the radio's own stations; a
    user context change resets; mid-fetch end; fallback seed; one notice and
    the limit; disable drops the held station; enable asks for the queue).
    Mid-fetch test initially passed for the wrong reason (instant fake);
    fake now holds its answer behind a semaphore, and reverting the fix
    makes it fail ("one fetch, not two"). E2E `core/tests/autoplay.rs`
    through the real coordinator with real audio; its first assertion
    (exactly one fetch) was wrong -- a one-track station is itself a last
    track -- and was corrected; removing the wrapper makes it fail
    ("asked 0 times").
    Full suite `-j 1`: core lib 631/66, autoplay 1, restore_settings 8,
    settings_persistence 5, two_tier_queue 9, playlists 23, library_query
    10, bindings 1, player_progress 44/2, app lib 3, architecture 4; clippy
    0 errors (known warnings only); build links.
  - 5b (Svelte): `radio.svelte.ts` is a thin view (enabled from
    `coreSettings`, busy/seededBy from `radio_status` + `radio-status`,
    notice shown as a toast, toggle via `set_autoplay_radio`);
    `radio-decision.ts` deleted. `bun run check` 0 errors / 4 warnings,
    build, autofixer clean on `+page.svelte` and `radio-settings.svelte`.
    Manual check by the user (resume after restart, radio station after a
    playlist ends): "all good".
- [x] 6. Typed API module + typed `listen`; replace scattered `invoke` and duplicated types
  - 6a: `src/lib/api/ipc.ts` (`call`, and `on` typed by the generated
    `EventPayloads`) is the only file allowed to import `invoke`/`listen`;
    `src/lib/api/player.ts` names every player, settings and autoplay
    command once with generated types. `player.svelte.ts` and
    `queue.svelte.ts` migrated; their hand-written types are now re-exports
    of the generated ones (same names, so importers are unchanged).
    Guard `src-tauri/tests/frontend_boundary.rs`: ratchet allowlist of files
    still importing `invoke`/`listen` (26 left, shrinks only) and every
    `call("...")` name in `src/lib/api/` must be in `generate_handler!`.
    RED: 28 direct files + "found no calls"; GREEN after the first
    migration. Typo mutation (`set_volumee`) fails the name check.
    `bun run check` 0 errors / 4 warnings; build ok.
  - 6b: three parallel workers all died on usage limits; partial work was
    reviewed and finished inline. Audio/settings (`9585009`, api/audio.ts,
    11 stores), library/storage (`155c08e`, api/library.ts + storage.ts,
    11 files), playlists/providers/lyrics (`5e59788`, api/playlists.ts,
    providers.ts, lyrics.ts, 4 files; allowlist now empty).
    Calls were rewritten by a script that asserts each call's argument keys
    equal the API function's. Duplicate types swapped for generated ones;
    drift found and removed: Playlist (`coverPath` never sent; missing
    `source`/`sourceUrl`), SearchResult (missing `uploadedAt`), ArtistLink
    (`provider` is a plain string). Track's `source`/`state` widen to
    string (nothing relied on the unions). One documented narrowing:
    `link.provider as Provider` in provider-search.svelte.ts.
    A type-swap script of mine passed vacuously (svelte-check did not run
    under cmd) and over-matched three declarations; the real typecheck
    caught it and the result was fixed and re-verified.
  - 6c (`7ddd681`): `every_call_sends_exactly_the_arguments_its_command_takes`
    reads Rust command parameters and checks every `call()` in src/lib/api.
    Mutation (`track_id` instead of `trackId`) is caught.
    Final: `bun run check` 0 errors / 4 warnings; build ok; autofixer clean
    (player-bar has pre-existing `$effect` suggestions); app lib 3,
    architecture 4, frontend_boundary 5. Core untouched in 6, so its last
    full run (631/66, all green, P2.5) stands. Manual smoke test by the
    user (playlists, provider search, lyrics, downloads): "all good".

## Phase 2 closed

The Svelte UI owns presentation only. Domain settings, resume and autoplay
live in the core; every command and event goes through `src/lib/api/`,
typed by generated bindings and guarded by `tests/frontend_boundary.rs`.

## Phase 3 — yt-dlp latency

Audit before building (the original four items were written before the code
was read):
- [x] Prefetch next-track resolution -- already exists: `prefetch_next`
  (player.rs), one prefetch slot, also warms the decode and loudness.
- [x] Cache resolved URLs until expiry -- already exists: `StreamUrlCache`,
  lifetime read from the URL's own `expire`/`expires`, 5 min margin, failed
  cached links invalidated and re-resolved.
- [x] Explicit "resolving" UI state -- already exists: `loading`/`stalled`
  in player-bar.svelte ("Loading…", "Loading track details…").
- [x] Single-flight: was MISSING. A play arriving while the prefetch of the same
  track runs (pressing next near a song's end) missed the cache and started
  a second yt-dlp, waiting a full ~6 s instead of the remainder.
  "One yt-dlp at a time globally" dropped: a search must not queue behind a
  play's resolve; the rule that matters is never the same track twice at once.
  - Design: per-(page, encoding) `tokio::sync::Mutex` gate in
    `StreamUrlCache::resolve_with`; re-check the cache after acquiring it;
    failures are not cached; gate removed by the last holder. `resolve` keeps
    its signature, so no caller changes.
  - RED: 3 tests failed to compile (no `resolve_with`); GREEN: 18 cache
    tests. Mutation (gate removed) -> "one yt-dlp for one track" fails with
    2 runs.
  - Independent review (gentle-ai-verify, read-only): PASS WITH NOTES. No std
    guard across `.await`, no deadlock, leader cancellation correct, cleanup
    cannot strand a waiter, Ok/Err + `invalidate()` + once-per-extraction
    side effects unchanged. Hardening applied after it: cleanup also checks
    `Arc::ptr_eq` with our own gate.
  - Full suite `-j 1`: core lib 634/66, autoplay 1, restore_settings 8,
    settings_persistence 5, two_tier_queue 9, playlists 23, library_query
    10, bindings 1, player_progress 44/2, app lib 3, architecture 4,
    frontend_boundary 5; clippy 0 errors; build links. Cache tests re-run
    after the hardening: 18/18.

## Phase 3 closed

## Dev/production data isolation (before the release build)

User report: after dev runs, the installed app would not open.
- Diagnosis (evidence): one identifier (`com.kiza2.music-app`) -> one
  `library.db` for dev and the installed app. Dev applied migration 27
  (`settings`, 2026-10-12); the installed
  `D:\Apps\music-apptest\music-app\music-app.exe` (built 2026-09-10) knows
  1-26, and sqlx refuses with
  `VersionMissing(27)` (sqlx-core migrator.rs:375) -> `db::init` fails in
  setup -> exit before any window. Data intact. Installing the new build
  unblocks it; deleting migration rows would not (the table remains).
- User decision: dev gets its own folder seeded from a copy of the real
  library.
- Fix: debug builds use `<app data>\dev\`, seeded once by
  `shell::dev_data::seed` (never replaces an existing dev library) with
  `db::snapshot_into` (`VACUUM INTO` over a read-only connection; immutable
  when no `-wal` exists so nothing is written beside the real database) and
  a one-way copy of covers; asset scope widened to dev covers at runtime.
  Module gated to debug builds; release behaviour unchanged.
- Tests: core snapshot of a library in use (row only in WAL is copied;
  mutation to a plain file copy fails), never overwrites; app: seeds library
  + covers, nothing dev does reaches the real folder (caught the -wal/-shm
  side files first; fixed with immutable), existing dev library kept, empty
  when there is no real library.
- Also fixed: an unused `mut` warning from `7ddd681`.
- Full suite `-j 1`: core lib 636/66, all integration targets, player_progress
  44/2, app lib 7, architecture 4, frontend_boundary 5; clippy 0 errors;
  debug and release `cargo check` clean; build links.
- Real dev launch: `FromProduction { covers: 520 }`; dev copy 3316 tracks,
  7 playlists, 18 settings, migration 27 = real library. Real folder:
  `library.db` and `-wal` unchanged; only `library.db-shm`'s timestamp moved
  (a `-wal` existed from the last shared dev session, so the read-only
  "in use" path ran -- SQLite's own index, same size).

## Release build

- `CARGO_BUILD_JOBS=2 bun run tauri build`: exit 0, 0 warnings, ~20 min.
  `bundle/nsis/music-app_0.1.0_x64-setup.exe` (58 MB) and
  `bundle/msi/music-app_0.1.0_x64_en-US.msi` (71 MB).
- The dev-folder code is compiled out of release: its log strings occur 0
  times in `release/music-app.exe` and once each in the debug binary.
- Installing it is the user's step; it also unblocks the installed app
  (new build knows migration 27).
- Not separated (documented): music folders and downloaded files are the
  same files in both; the webview's presentation `settings.json` is shared.

## Phase 4 — Android adapter

Planned in its own feature document: `odd/tasks/android-app.md` (open
decisions D1-D7, tasks T1-T22). The items below are covered there:

- `ffi` crate with UniFFI -> T1, T6-T11
- One JNI init: ndk-context + rustls-platform-verifier -> T2
- SAF `LibrarySource` -> D6/T7; youtubedl-android `StreamResolver` -> T4;
  MediaSession `NowPlaying` -> T12-T13
- arm64 ABI split + in-app yt-dlp self-update -> T4, T20
- Licensing decision for the bundled ffmpeg -> D5

## Evidence

(commit ids and check results recorded per task)

### Environment notes

- Build with `-j 2` on this machine: 15 GB RAM / ~19.5 GB commit limit; `-j 12`
  and `-j 4` exhaust the paging file (os error 1455) and leave corrupted
  artifacts in `target/`. A full `cargo clean` was needed once.
- Full `cargo test` can still exhaust memory at `-j 2` (the lib rlib is
  ~631 MB and test crates load it concurrently). Reliable: one target at a
  time with `-j 1` (`--lib`, then each `--test <name>`), ~6 minutes total.
- `bun run check` is broken before this feature: svelte-check needs
  TypeScript 6 + 7 with `--tsgo` while only `typescript ~7.0.2` is installed.
  Out of scope for Phase 1 (no frontend changes); fix separately.

### Task 1 — baseline + ratchet

- Baseline (`cargo test -j 2 --no-fail-fast`): lib 598 passed / 66 ignored;
  library_query 10; player_progress 44 passed / 2 ignored (network);
  playlists 23; two_tier_queue 9. 0 failures. `cargo check` and clippy: 0
  errors (2 and 17 warnings, pre-existing).
- `tests/architecture.rs`: RED with an empty allowlist (26 coupled modules
  listed), GREEN with the allowlist, stale-entry direction proven by a
  temporary `engine` entry (rejected), then reverted.
- Commit `d29ac52`. Native review consent: declined for this candidate.

### Task 2 — core-owned runtime

- New `src/runtime.rs` owns the tokio runtime (`Runtime::new`, same as Tauri's
  default); `lib.rs` hands it to Tauri via `tauri::async_runtime::set` before
  the builder. All domain `spawn`/`spawn_blocking` go through it.
- RED: runtime tests failed to compile (E0425) before the module existed;
  GREEN: 2 passed.
- Ratchet: `scanner`, `soundcloud`, `stream_urls` left `ALLOWED` (26 -> 23).
- Per-target `-j 1`: lib 600/66 ignored, architecture 2, library_query 10,
  playlists 23, two_tier_queue 9, player_progress 44/2 ignored. 0 failures.
  Clippy 17 warnings (unchanged), `cargo build` links.
- Commit `bcd0602`. Native review consent: declined for this candidate.

### Task 3 — event port

- `src/events.rs` (core): typed `AppEvent` (CoverReady, DownloadActivity,
  ScanProgress, ScanFinished, YtDlpStatus), `EventSink`, `Events` handle.
- `src/shell/` is the Tauri adapter layer (outside the ratchet scan by
  design): wire names + `wire()` mapping, `TauriEvents`, and the moved
  `impl PlayerEvents for AppHandle`. `NowPlaying` is generic over an inner
  `PlayerEvents`.
- RED: wire-contract test failed to compile (E0433/E0425); GREEN: passes and
  pins all event names against the frontend `listen(` calls.
- Ratchet: `now_playing` left `ALLOWED` (23 -> 22); new guard that
  `events.rs` stays Tauri-free.
- Known behaviour delta: `rescan_library` no longer returns Err when emitting
  `scan-finished` fails (emission is fire-and-forget through the port).
- Per-target `-j 1`: lib 602/66, architecture 3, library_query 10,
  playlists 23, two_tier_queue 9, player_progress 43/1 failed/2 ignored.
  The failure, `gapless_measurably_shortens_the_handover`, is a flaky timing
  test: 3/4 isolated reruns passed (off ~150 ms; on ~65-75 ms, one outlier
  248 ms = one progress tick); the test never touches the changed code.
  Baseline comparison not run (worktree build needs the yt-dlp sidecar too).
  Clippy 18 matching lines (was 20), build links.

- Commit `1796c46`. Native review consent: declined for this candidate.

### Task 4 — app paths + explicit handles

- New `src/paths.rs` (core): `AppPaths { data_dir }`, built once in setup
  (startup already aborts if the data dir is unavailable).
- `sidecar`, `download_dir`, `updater`, `covers`, `youtube`, `radio`,
  `collections` take `&AppPaths`; `Downloads`, `Updater`, `DownloadDir` are
  `Arc`-backed clonable handles (shared state verified); new
  `download::Downloader` bundle for the worker, which now owns `DownloadLock`.
- RED: new `domain_modules_touch_tauri_only_through_commands` listed 16
  offenders (AppHandle/Manager imports and params); GREEN: 5 architecture
  tests pass. Domain modules now touch Tauri only via `#[tauri::command]`
  and `State<..>`. No `ALLOWED` removals possible yet (all have commands).
- Behaviour deltas: `decoder_status`/`yt_dlp_status` return `Result` (always
  Ok; same webview value); unreachable "app data directory" errors removed.
- Per-target `-j 1`: architecture 5, library_query 10, playlists 23,
  two_tier_queue 9 green. lib 601/1 failed and player_progress 43/1 failed
  in the full run; both failures classified flaky: gapless passed on rerun;
  `engine::...the_decode_a_reopen_rebuilds_is_the_same_audio` passed 5/5
  isolated and in a full `--lib` rerun (602/0) -- it drains ffmpeg faster
  than it decodes under load and counts silence as a slower tone. Clippy 16
  matching lines (was 18), build links.

- Commit `4430a75`. Native review consent: declined for this candidate.

### Task 5 — commands to shell adapters

- 5a (tags, search, infer, library, providers): 17 commands moved. RED:
  ratchet reported the 5 modules as no longer coupled; GREEN after removing
  them (22 -> 17). New guard `the_shell_holds_no_sql`. `generate_handler!`
  idents identical (113). check: 2 baseline warnings; architecture 6, lib
  602/66, library_query 10. Commit `c2eed1e`.
- 5b (tracks, playlists, collections): 28 commands moved; domain fns keep the
  command names (doc links stay valid; 5a used shorter names -- cosmetic
  inconsistency, acceptable). RED/GREEN via ratchet (17 -> 14). Handler idents
  identical (113). check: baseline warnings only; architecture 6, lib 602/66,
  playlists 23, library_query 10. Commit `59e988d`.
- 5c (lyrics, radio, youtube, sidecar, updater): 14 commands moved; one-line
  lyrics wrappers dropped (adapters call `resolve`/`fetch`/`search`/`pick`).
  Ratchet 14 -> 9. Handler idents identical (113). check: baseline warnings
  only; architecture 6, lib 602/66, two_tier_queue 9. Commit `4c93dc2`.
- 5d (covers, audio_cache, loudness, waveform, downloads, download,
  download_dir): worker hit a limit before reporting; parent verified its
  partial tree instead. All commands moved to adapters (no branching in
  them). RED: ratchet listed the 7 modules; GREEN after removing them
  (9 -> 2: `lib`, `player`). Handler idents identical (113). check: baseline
  warnings only; architecture 6, lib 602/66, two_tier_queue 9, playlists 23.
  Commit `1e0f48f`.
- 5e (player): 33 commands moved; domain keeps plain async fns with the
  handle first. RED: ratchet listed `player`; GREEN with `ALLOWED = [lib]`.
  Handler idents identical (113). Full per-target `-j 1`: lib 601/1/66 (the
  known flaky reopen-audio test; passed on rerun), architecture 6,
  library_query 10, playlists 23, two_tier_queue 9, player_progress 44/2.
  Clippy warnings unchanged in kind; build links.

### Task 6 — core crate

- `src-tauri/core` = `music-core` (44 modules, migrations, 4 integration
  tests; all moved with `git mv`). App crate keeps `lib.rs`, `main.rs`,
  `shell/`, and deps tauri + plugins, serde, serde_json, tokio (`time`).
- Orphan rule: `impl PlayerEvents for AppHandle` became the newtype
  `shell::events::TauriPlayerEvents<R>`.
- Made `pub`: `collections::search`, `tracks::artist_link_for`,
  `scanner::sweep_covers`. Sidecar dev lookup uses `../binaries`.
- RED: new `architecture.rs` failed before `core/` existed (manifest missing;
  46 files in the app crate); GREEN: 4 pass.
- `cargo tree -p music-core -i tauri`: no match. Per-target `-j 1`: core lib
  601/66 (+1 app shell test = 602; one known flaky reopen-audio failure,
  passed on rerun), library_query 10, playlists 23, two_tier_queue 9,
  player_progress 44/2, architecture 4. Clippy 0 errors; build links;
  handler idents identical (113).

- Commit `410506d`.

### Task 7 — TypeScript contract

- ts-rs 12.0.1 (core only, default `serde-compat`). 56 boundary types
  derived; provider-JSON parsing types excluded (never reach the UI).
  `core/src/contract.rs::export_bindings` exports 45 roots with deps; 64-bit
  ints map to `number` (serde_json sends plain numbers).
- 57 files in `src/lib/bindings/` (56 types + `events.ts` with all 10 event
  names and their payload types, rendered from the shell wire constants).
- RED: missing `contract` module (E0433), then missing bindings dir, then
  missing `events.ts`; GREEN after `UPDATE_BINDINGS=1`, fresh without it.
- Checks: baseline warnings only; core lib 601/66; app lib 3; architecture
  4; bindings 1. `tsc --ignoreConfig --noEmit --strict ... src/lib/bindings/*.ts`
  -> 0 errors (TS 7 needs `--ignoreConfig` with explicit files).
- Drift check vs hand-written frontend types (PlayerStatus, PlayerProgress,
  Activity/Job/Group/Caching/JobState, QueueState/QueueEntry): none.
- Not rerun after this task: player_progress (change is derive-only).

## Phase 1 closed

Domain is a Tauri-free crate (`music-core`); Tauri is one adapter
(`music-app`: composition root + `shell/`). Next: Phase 2 (dumb Svelte
adapter: settings/radio/resume into core, typed API module over the
generated bindings).

### Follow-ups (outside this feature)

- Single-flight: a waiter behind a *failed* resolve now starts its own
  extraction only afterwards (worst case ~2x7 s instead of parallel). Rare;
  revisit if transient yt-dlp failures show up in practice.
- yt-dlp children are not `kill_on_drop`: a cancelled extraction can leave
  the process running (pre-existing).

- Type `ArtistLink.provider` as `Option<Provider>` in Rust (removes the
  narrowing in provider-search.svelte.ts).
- Make `Track.source`/`Track.state` (and `QueueEntry`) enums in Rust so the
  generated TS types narrow again.
- Pre-existing autofixer suggestions about `$effect` in player-bar.svelte.

- Clippy `new_without_default` on `ScanLock` and `DownloadLock` (files not
  touched by Phase 2).

- Two Rust doc comments read oddly in generated TS: `lyrics::Candidate`
  (opens with a paragraph about a function), `PlayerStatus.track_gain_db`
  (leftover sentence).

- Pre-existing broken rustdoc links: `download.rs` -> `download_track`
  (lives in `downloads`), `download_dir.rs` -> `check_choice` (no such fn);
  4 public docs link private items.

- Flaky: `player_progress::gapless_measurably_shortens_the_handover`.
- Flaky: `engine::reopen_audio_tests::the_decode_a_reopen_rebuilds_is_the_same_audio`
  (should wait for real audio or fail on `starved`, not measure silence).
- Broken: `bun run check` (TypeScript 7 vs svelte-check).
