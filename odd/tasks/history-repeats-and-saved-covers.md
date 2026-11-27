# History repeats and sharp covers for saved songs

Back-to-back repeats collapse in the history lists, and a saved song's cover
is upgraded and stored when a large view finds a sharper one. Follows
`odd/tasks/playback-load-and-covers.md` (branch fix/playback-load-and-covers).

## Specs

- **S1 History repeats.** User: "first the way history store the history. I
  see repeated songs and thats annoying to navigate." Chosen: "Collapse
  back-to-back repeats". Plays of the same song in a row show as one row with
  a count ("×3") at the latest play's time, in the History page and the Queue
  tab's History view. Every play stays stored (one row per play, as approved
  in `odd/tasks/desktop-ui-port.md:228`); day groups stay; the fullscreen
  recently-played list (already one row per song) is unchanged.
- **S2 Sharp covers for saved songs.** User: "I choose upgrade in large
  views. But the larger images when downloaded are stored to be used even in
  offline mode. You get me? I bring this, because when i play a song already
  in my library i still see the thumbnail in songs details a little blurry".
  When fullscreen or song details shows a saved song whose stored cover is
  smaller than the provider's larger copy, the larger copy is fetched, stored
  as that song's cover (so it is used offline too), and the view switches to
  it. The stored cover stays on screen until then; offline or any failure
  keeps it. A cover is replaced only by a strictly larger one, never one the
  user chose and never art embedded in a local file.
- **S3 YouTube Music at 1400px.** User selected "YouTube Music at 1400px":
  Google covers are asked for at 1400 px (measured maximum: 1400, `s0`), and
  stored covers may keep 1400 px.
- **S4 SoundCloud original first.** User selected "SoundCloud original
  first": the uploaded `-original` artwork is tried before `-t500x500`,
  falling back when missing.
- **S5 Measured facts (L2).** YouTube Music song covers come from
  `yt3.googleusercontent.com` (allowed by the CSP) and serve 544, 1200, 1400
  (max). YouTube `maxresdefault` is 1280x720 (720 px visible as a square).
  SoundCloud sample: t300 300, t500 500, `-original.png` 600.

## Tasks

- [x] T1 S1 — collapse back-to-back repeats (history-panel, queue-tab),
  worker; RED missing module, GREEN 5/5 bun, svelte-check 0 errors —
  commit: 8c5d1a6
- [ ] T2 S2-S4 — store the upgraded cover for saved songs; 1400 px Google;
  SoundCloud original first, worker — commit: pending

## Log

- **L1** User: "before go to the fixes, i have two questions first, first the
  way history store the history. I see repeated songs and thats annoying to
  navigate. And second, the larger thumbnails in fullscreen or song details
  while i see a upgrade, stills lacks of quality. You can stay sure its
  working?"
- **L2** Measured (parent): YouTube maxres 1280x720, sd 640x480, hq 480x360;
  SoundCloud t300x300 300, t500x500 500, original.png 600; YouTube Music yt3
  w544 544, w1200 1200, w2000 and s0 1400. CSP img-src allows i.ytimg.com,
  *.ytimg.com, *.sndcdn.com, yt3.googleusercontent.com, *.ggpht.com (not
  lh3). Code: a saved song's large view shows its stored asset URL, so no
  upgrade runs and covers saved before ae58dbf stay at <=600 px.
- **L3** User answers: history "Collapse back-to-back repeats"; covers "(custom)
  I choose upgrade in large views. But the larger images when downloaded are
  stored to be used even in offline mode. You get me? I bring this, because
  when i play a song already in my library i still see the thumbnail in songs
  details a little blurry"; extras "YouTube Music at 1400px, SoundCloud
  original first".
