# Playback load failures and blurry covers

Two bugs: an uncached song that fails its first load silently skips ahead,
and covers look blurred at fullscreen and in song details.

## Specs

- **S1 Skip bug.** User: "when i click in a song not cached, the app keeps
  loading the song but then, continues to the next song as if the song its
  not accesible. Then i click again in the song and load normally."
- **S2 Retry before giving up.** A track that fails to load is tried once
  more, after a short pause, before it counts as failed (the second click
  works, so most failures are transient).
- **S3 Error, then skip.** User: "when its confirmed with the error, skip to
  the song afterwards. This is for UX." A track that fails its retry shows an
  error naming the song, then the next song plays. Exceptions kept: no
  decoder (ffmpeg missing) stops on the song and says why; a run of failing
  tracks still stops after `MAX_LOAD_ATTEMPTS`.
- **S4 Stream-link timeout.** Resolving a stream link with yt-dlp has a
  timeout and kills the process, so a hung resolve fails (and is retried by
  S2) instead of loading forever.
- **S5 Blur bug.** User: "the thumbnail in some songs are very blurred when
  using fulsscreen or visualizing in song details. Even in sources like yt
  music"
- **S6 Ask for the larger image.** Where a cover is drawn big (fullscreen
  hero, song details panel) and when a saved track's cover is fetched, the
  provider's larger copy is used: YouTube Music / Google (googleusercontent,
  ggpht) at 1200 px (`w`/`h`/`s` size fields, flags kept); SoundCloud
  (`sndcdn.com`) `-large`/`-tNNNxNNN` to `-t500x500`; YouTube
  (`i.ytimg.com/vi/<id>/`) `maxresdefault`, then `sddefault`, then
  `hqdefault`, then the original URL. Any other URL is used unchanged. Lists
  keep the small thumbnail. YouTube's 120x90 "missing" placeholder counts as
  missing.
- **S7 Keep the larger image.** The stored cover cap (`covers.rs`
  `MAX_EDGE`) is raised so a large source is not shrunk back to 600 px.
- **S9 Small first, large in the background.** User: "Show the small
  thumbnail first since its already there, and in background download for
  more larger images, if not internet in that moment or for any error, the
  placeholder should be the small thumbnail". A large view shows the given
  image at once and swaps to a larger copy only once it has fully loaded;
  any failure keeps the small one.
- **S8 Not in scope.** Covers of songs already saved are not re-downloaded
  (offered, not chosen).

## Tasks

- [x] T1 S1-S3 — retry once, then error naming the song, then skip
  (`player.rs`), inline; RED 2 failed on old code, GREEN 12/12
  `two_tier_queue` — commit: a791b84
- [x] T2 S4 — yt-dlp timeout (`youtube.rs` `run_within`, resolve only, 30s),
  inline; 2/2 `timeout_tests` — commit: 9d476e8
- [x] T3a S5-S6 — frontend: `src/lib/large-art.ts` + test, `CoverArt
  large` in hero and details, inline; 6/6 bun test, svelte-check 0 errors — commit:
  746965b
- [x] T3b S6-S7 — core: `covers.rs` fetches the larger variants with
  fallback, `MAX_EDGE` raised to 1200, worker (context backstop); RED 6x
  E0425, GREEN 21 covers tests; full core suite green (768 unit + all
  integration) — commit: ae58dbf
- [x] T3c S9 — `cover-art.svelte` progressive swap, inline; svelte-check 0
  errors — commit: f8e6c0f

## Log

- **L1** User: "The current app have two bugs i found, the first a bug its
  when i click in a song not cached, the app keeps loading the song but then,
  continues to the next song as if the song its not accesible. Then i click
  again in the song and load normally. Investigate this, the other thing i
  dont know if have a solution, but the thumbnail in some songs are very
  blurred when using fulsscreen or visualizing in song details. Even in
  sources like yt music"
- **L2** Investigation: `handle_load` (`player.rs:1873`) skips silently on any
  failure, no error until three tracks failed; yt-dlp resolve has no timeout
  and no retry. Covers: thumbnail chosen small at search time
  (`youtube.rs` `pick_thumbnail` cap 480, SoundCloud `-large`, YT Music 544),
  stored cap 600 px.
- **L3** User: "i aprove the two fixes, but in the bug 1, when its confirmed
  with the error, skip to the song afterwards. This is for UX. What you
  think?" Agreed; decoder-missing still stops.
- **L4** Design: the larger cover is asked for only where it is drawn big
  and for the stored copy, so lists do not download 1200 px images. The Rust
  variant list mirrors `src/lib/large-art.ts`.
- **L5** User asked whether larger images load slower. Answer: slightly
  (about 150-250 KB instead of 25-60 KB), and the first build showed the
  gradient while waiting. User: "yeah, thats a better aproach. Show the small
  thumbnail first since its already there, and in background download for
  more larger images, if not internet in that moment or for any error, the
  placeholder should be the small thumbnail" -> S9, T3c.
- **L6** Incident: full `cargo test` runs failed to compile (missing rlib for
  `pxfm`, then `sqlx_sqlite`; rustc internal errors). Cause: a running `tauri
  dev` (`music-app.exe`) rebuilding into the same `src-tauri/target` while
  tests compiled. `cargo clean -p music-core` removed 21.9 GiB of build cache
  (rebuildable). Verification moved to `CARGO_TARGET_DIR=src-tauri/target/verify`.
