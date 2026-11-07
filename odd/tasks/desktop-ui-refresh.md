# Feature: desktop-ui-refresh

Improve the desktop UI and UX step by step, keeping the black and white identity.
**Status (2026-11-07): the lab design is complete and committed on
`feature/desktop-ui-refresh` through d8593a7 (T45-T49b: title bar group,
toolbar glow, adaptive colour). The next work is the production port:
`odd/tasks/desktop-ui-port.md` (start there) and its switch inventory
`odd/tasks/desktop-ui-port-switches.md`.** App changes T1-T2 are still
uncommitted (port D2).
App work is in `src/components/`; design work is in the lab (`design/`) and the canvas (`design/<slug>/`).

## Resume here (handoff, 2026-11-05; superseded for new work by desktop-ui-port.md)

Read this, then `## Specs` (S29-S40 are this round) and the newest `## Log`
entries (L32-L80). Everything below the title bar work (T1-T2) is in the
design lab only; the app (`src/`, `src-tauri/`) is untouched except T1-T2.
**Nothing is committed** (T7 is the user's call).

- **State:** every page of the refresh now exists in the lab, the user
  approved each round: Library (T31-T37), Playlist page (T38-T40),
  Playlists index (T41), sidebar Settings / history (T43), Search (T44).
  `cd design && bun run check` is 0 errors, 0 warnings.
- **Where to look:** the lab runs on the user's own dev server at
  http://localhost:5180 (`?stage=desktop&panel=0`; never start or stop it,
  L4). Desktop screen: `design/src/screens/desktop/`:
  - `library/` shared page parts: `PageFrame`, `PageHeader` (title block,
    docking band, toolbar), `DockedName`, `ChoiceMenu`, `TagsPopover`,
    `TagChip`, `ActiveFilters`, `LetterRail`, `library.svelte.ts`
    (`libraryState`, `pageLook` switches), `tag-filter.svelte.ts`;
    `LibraryView` / `LibraryHeader` / `TrackRow` beside it.
  - `playlist/` playlist page (header, backdrop, Add songs, row menu,
    `playlist-page.svelte.ts` per-visit store, `covers.svelte.ts`).
  - `playlists/` Playlists index (grid / list, cards, New playlist).
  - `search/` Search page (`search.svelte.ts`, header, rows, opened
    result page).
  - `sidebar/`, `panel/` (right panel; `QueueTab` holds the full
    history), `player-bar/`, `DesktopApp.svelte`.
  - Fake data: `design/src/data/` (tracks, tags, playlists with
    descriptions, artwork covers, history, catalogue for search).
  - Every look choice is a lab switch with a `?param=` (listed in each
    store's header comment). Native rebuild notes: `design/REPLICATION.md`
    (has the Library page section; playlist, playlists, search and sidebar
    foot sections are NOT written yet).
- **Open tasks:**
  1. **T42** Give `PageHeader` an actions slot (default Play + Shuffle) and
     remove the scoped-CSS hides in `playlists/PlaylistsHeader.svelte` and
     `search/SearchHeader.svelte`; measure library and playlist pages
     identical before and after.
  2. **T39 leftovers (T39b)** verify on the playlist page: Cover 176 / 232,
     description (2 lines, more / less, inline edit), Covers Artwork /
     Gradient in the sidebar rows, rail and flyout, library pixel-identical.
  3. **Small cleanups:** `onSeeAllHistory` still passed by `RightPanel` /
     `DesktopApp` but unused; Recent searches records half-typed queries
     that pause past 450 ms; REPLICATION.md sections for the new pages.
  4. **Decisions for the user:** which lab switches win and become app
     settings (there are many: see S29-S40); bringing the work to the app
     (each page needs core changes, listed below); commits (T7); T6
     sidebar to the app.
- **Needs the real core before shipping (from the specs):** grouped library
  query taking filters; tag exclude / Untagged / Exact; per-playlist
  descriptions and covers; every play recorded in history, streamed songs
  included; search caching / one request per source + kind; EQ bypass,
  headroom, custom presets, sleep fade and end of queue; real BPM; likes.
- **User preferences learned (keep them):**
  - Add every alternative as a lab option; never replace or remove a
    version the user may compare (L65).
  - No layout shift: nothing in a toolbar changes size or position on
    scroll, filter or panel open/close; spacing follows settings, not
    transient state.
  - Black and white identity; colour only where it means something (a
    playlist's cover is its identity, so its backdrop may carry colour).
  - Search: one source and one kind per request; no merged "all".
  - Reply in English; artifacts in English.
- **Working lessons:**
  - The user's terminal often closes or crashes and kills background
    workers: keep worker jobs short, with checkpoints that each leave
    `bun run check` at 0/0; on resume, read file timestamps to see what
    a dead worker left, then relaunch a continuation that verifies first.
  - Parallel workers need disjoint shot folders
    (`design/.lab-shots/<task>/**`); the runtime rejects overlaps.
  - Take headless Edge shots under `design/.lab-shots/`, view them, delete
    the exact files afterwards (never by glob, L7).
  - The running Vite server may serve stale CSS for Tailwind classes new to
    the project: prefer scoped CSS; lucide icon classes need `:global`.
  - `design/src/screens/desktop/playlist/` and other new folders are
    untracked: replaced code there cannot be recovered from git.
  - `src/lib/provider-search.svelte.ts` has a stale comment about SoundCloud
    kinds; the core's `providers.rs` `searchable_kinds` is the truth.

## Specs

- S1 Goal. User: "I want a new visual identity and i think im not satisfied with
  the current one. I want to improve it. Also for UX i mean the experiencie for
  the user. Perfect balance between beatiful UI pleaseant to eyes and reliable UX
  so the app feels smooth and enyojable. Thats my objetive"
- S2 Keep the identity. User: "I actually think that the current one design dont
  look bad, just need a improve, for example. The Black/White design i want to
  maintain. But in a future configure that color."
- S3 Window control glyphs. User chose the soft set (C): "I like this more
  actually. Its good."
- S4 Title bar sizes. User: "I want to try B for now. Imagine all designs are
  valid for UX. But the thin line in the bottom, that not count. Ive not decided
  yet if use it"; then wider window buttons ("Between min, max and close", 44px);
  then "sry i mean look like more like b"; then "the pill hover in the windows
  control feels weird". The Sonora icon groups (back/forward/refresh,
  filter/sort/search, right panel) are NOT decided: "dont decide yet".
- S5 Sidebar. User: "In my mind i have three modes, collapse, hidden, and icons
  mode." Then: "add both as option in the settings appareance so the user can
  choose"; "in the centered icons i think its better hide the icon playlist";
  "We have two buttons for see playlist, the especific button playlist and the
  top one. Feels off and repetetive, we cant recyclace that?"; "limiting the
  pinned playlist dont work, we can just to make it scrollable"; pinned shown
  once in the flyout ("only once"); "a option to activate all playlist or just
  pinned. Or a sort wheter tybe, alphabetical, etc. But that just should make
  possible in expanded sidebar, not icon"; type = Made by you / Imported /
  Automatic ("yeah i mean by type exactly like you said").
- S6 Rail keeps the expanded choices. User: "if a change the order or the sort
  in expanded mode, and then i go with icons mode, the configuration maintains.
  But its not neccesary build that right now". Deferred, see `odd/later.md`.
- S7 Right panel. User: "the management of the right panel. That panel that
  spotify have, to view lyrics, the queue and more options. Considering if that
  panel should make it floating or moving the content"; after the proposal
  (docked by default, floating when there is no room, one panel with tabs,
  resizable): "yeah, build it".
- S8 Panel lyrics replace the lyrics screen. User: "My question it is if the
  lyrics in the right panel shoould replace this view of the lyrics. Since to
  see lyrics in fullscreen for that exist the fullscreen mode, but we need to
  translate the current lyrics screen in that right panel capabilites." Agreed
  answer: yes; the panel keeps every tool of `src/components/lyrics-view.svelte`:
  Synced/Not synced badge, romanised toggle, offset stepper (- / + and `[` `]`),
  "back to the current line" after a manual scroll, and the "Which one is
  this?" picker (search + candidates) as a sub-view with a back arrow.
  Then: "ok, build them in the lab so i can test it".
- S9 History in the panel. User: "i have planning also putting the history or
  recently player there in the right panel, makes sense?" Agreed answer: inside
  the Queue tab, not a fourth tab: an "Up next / Recently played" switch; the
  last ~20 with "See all" to the sidebar's Recently played page, which stays.
- S10 Tab visuals. User: "This implies putting some tabs in that right panel,
  but can make it more pleaseant visual, like icons or somethings, seems off."
  Agreed answer: icon tabs reusing the player bar icons (`list-music` Queue,
  `mic-vocal` Lyrics, `disc-3` Details); the selected tab shows icon + label in
  a pill, the others icon only with a tooltip.
- S12 Panel separation. User (L9) on the thin line: "the UI in the right panel
  something looks off, the thin line"; after the card proposal: "i want to try
  it. Build it".
- S13 Panel frame. User on the card: "The fact its looking like a card its
  awkward for me. And i dont know why. There's something off. You have some
  ideas?"; after the region proposal: "I want to try it".
- S14 Panel polish. User: "now feels a little weird and rigid with the fact
  that the top its rectangle"; "the color in the lyrics its looking very good.
  But i feel when changing the queue panel and changing the color not match.
  Or maybe are the tabs the problem"; after the three proposals: "build them
  together so i can try it".
- S15 Panel tuning. User: "the top-left its too smooth"; "I like much better the
  quieter queue switch"; "i like the queue and the details panel matching with
  the rest of the app. Not a color changing every time, for lyrics makes sense
  [...] or maybe make it more darker the colours in tthe other tabs".
- S16 Panel reaches the title bar. User: "im considering making the right
  panel and the windows bar combining so feels more compacted"; after the
  proposal: "Yeah, build it".
- S17 Lyrics background choices. User: "i want to maintain both for the
  moment. I like both, For the end, i want to config the lyrics dont use the
  color of the cover, in fact, design another thing that fit to the lyrics in
  the right panel. in terms UX, i want to try it, and maybe we can decide to
  make another settings in appareance for the user". Both title bar modes stay
  (T16 switch). A Settings → Appearance entry is not decided yet.
- S18 Player bar layouts and sizes. User: "i have plan to make something
  similar to the player in the studio visualizer. The classical version, and
  the other version of the button controls are in the left and the slider just
  line like a flex. Also im thinking of resizing or make bigger the items, like
  a classical version in size, or compact or more bigger."; after the analysis
  (layout and size are two separate choices; Inline needs a home for the track
  info): "For now id like to try this options so i can say how feels, i need
  you building". Lab switches only; not in Settings yet.
  - Layout `classic` (today's bar, default), `inline` (one row: transport,
    track info, a seek bar that flexes over the free width with times, volume
    and panel buttons), `edge` (the seek is a thin full-width line on the bar's
    top edge, replacing the hairline; one row below: transport left, track
    info centre, volume and panel buttons right).
  - Size `compact` / `default` / `large`: one scale for bar height, cover,
    buttons, icons and text together (about 64 / 78 / 96px).
- S19 Player bar refinement. User shared two reference bars (not to copy):
  "the things its more off its not just the positioning of the cover, are the
  distribuition of the space and the icons. Feels something off". Agreed
  diagnosis: mixed icon styles, no spacing rhythm, weak on/off state, seek not
  visibly grabbable, the n/m counter is noise. Then: "Yeah build both
  together. But the spacing and icons problems its not for the classic design
  right?" (they are; built as a switch so today's look stays reachable).
  - Switch "Controls: Refined / Current" (default Refined) for every layout.
    Refined: outline icons only, one size (18px) and stroke; groups by purpose
    (transport, time, now playing, output/panels) with a small equal gap inside
    a group and a clearly bigger gap between groups; a small dot under shuffle
    and repeat when on; the seek handle visible at rest; no n/m counter. Play
    stays the one solid control.
  - Fourth layout `split`: track info in a fixed-width column on the left;
    transport followed by the seek (times on both sides) as one centred
    cluster that flexes; output/panels on the right.
- S20 Control order. User: "the ordering in the controls in inline version or
  others dont should be the pause button and then the next/previous button like
  the second reference [...] Also the positioning of the lyrics, queue buttons
  and the volume slider"; after the answer: "yeah build it so i can try it".
  Refined only: play first where the transport is anchored left (Inline, Edge:
  play, previous, next, shuffle, repeat); centred groups (Classic, Split) keep
  previous, play, next. Right group in every layout: lyrics, queue · volume ·
  fullscreen.
- S21 Waveform seek option. User: "We can add another option to add, the
  slider transform it in the waveform with the minutes like in the studio".
  Lab switch "Seek: Line / Waveform" (default Line). Waveform: Studio's
  waveform (`fullscreen/studio/WaveformSeek.svelte`, peaks from
  `studio.svelte.ts`) redrawn bar-sized and monochrome (played = foreground,
  rest = muted; S2), hover preview with time and lyric line kept; times as in
  Studio (elapsed left; total right with "−remaining" under it). Classic,
  Inline and Split; Edge keeps its line.
- S22 Ambient rhythm outside fullscreen. User: "another visualizer but not in
  fullscreen [...] a visualizer more cleaner but the user can feel the ryhtm
  of the music without the need to go fullscreen" (reference: spectrum bars
  behind a player bar). Agreed rules: monochrome, low contrast, behind and
  never beside, never behind text you read, settles on pause, opt-in,
  reduced motion respected. Then: "Yeah" to building (1) and (2):
  - (1) Player bar backdrop: soft spectrum bars rising from the bar's bottom,
    behind everything, foreground at low strength; lab switch Off / Subtle /
    Strong (default Subtle), faded under text.
  - (2) Real "playing" marks: the playing row's three bars driven by the audio
    feed (track list, queue tab), still when paused.
  Later, not built yet: a Studio-like "Sound" tab in the right panel (tempo
  with BPM and beat lights, spectrum, levels; user: "i was looking something
  similar like we have in the studio direction visualizer [...] the bpm and
  beats and all that"); live bars on the sidebar row of the playing playlist;
  a faint spectrum on the header of the page that is playing.
- S23 The rest of S22. User: "The right panel sound tab should be adapted to a
  right panel, the direction studio its beatiful i recommend check out. And
  implement all that ideas so i can try it, and if a reproducing a song in the
  all songs the live bars should be there right?" (yes: T22's TrackRow).
  - (a) Right panel "Sound" tab (`audio-lines`): Studio's Tempo (BPM, four beat
    lights, bar.beat, 16-cell phrase), Spectrum and Meters adapted to a
    280-480px column, cleaned of grids and labels; lab "Sound colour: Mono /
    Cover" (default Mono, S2; Cover = Studio's palette).
  - (b) Sidebar: the row of the playing source (Library item when the queue
    came from the library, a pinned playlist when it came from that playlist)
    shows live bars instead of its count, in expanded and icons modes.
  - (c) The header of the page that is playing (Library; a playlist page) gets
    a faint monochrome spectrum along its bottom edge; nothing on other pages.
- S24 Sound tab and header bars, round two. User: "in the sound tab implement
  more things of the studio, like the meters, the scope, and i kinda realized
  that the sound tab can be collapsed in the details tab maybe? What you
  think? Now the little visualizer in the playlist, i kinda expected bars like
  in the player bar".
  - (a) Sound: Studio's Meters (LED ladder L/R, hot segments, peak hold,
    figures) replace the thin levels; Studio's Scope (phosphor trace) added;
    both cleaned for a 280-480px column, Mono/Cover as the rest of the tab.
  - (b) The page header spectrum is redrawn like the player bar's backdrop
    (wider rounded bars with gaps), not thin ticks.
  - (c) Sound in Details: user "yeah, i want both": lab switch "Sound: Own tab
    / In Details"; In Details = a collapsible Sound section under the track
    info, closed by default, its open state remembered, nothing drawn while
    closed; the Sound tab disappears in that mode.
  - (d) User: "dont delete the left/right meters, unless it dont make sense in
    your opinion keeping both". Showing both at once repeats the same data;
    kept as a lab switch "Meters: Segments / Lines" (default Segments).
- S25 Ambient rhythm, round two. User: "The visualizer in the header, quit
  it. Its inconsistent, but can we put it the current selected song in the
  content. And in the sidebar, quit too the little visualizer, but put another
  visualizer like in the player but for the sidebar".
  - (a) Remove the page header spectrum (Library and playlist headers).
  - (b) The playing row in the track list gets a faint backdrop of bars like
    the player bar's, behind the row, cleared behind its title/artist/time;
    its cover keeps the live PlayingBars (T22).
  - (c) Remove the sidebar's playing marks (row bars, rail badge, flyout).
    The sidebar gets a backdrop like the player bar's: soft bars rising from
    its bottom edge behind the footer (cache meter), cleared behind text;
    narrower in icons mode; nothing when hidden.
  - (d) One existing switch drives all three backdrops: the player bar's
    "Rhythm: Off / Subtle / Strong".
- S26 Sidebar spectrum on the playing source's row. User: "in the sidebar i
  actually mean on the hover of the current, whether the playlist or the
  library, a spectrum behind in hover, like in the list". Replaces S25c's
  sidebar-foot backdrop (removed). The row of the playing source (Library nav
  item, or the playing playlist's row; expanded list and icons rail) gets the
  list row's backdrop inside its rounded highlight, cleared behind its label
  and count. Lab switch "Sidebar spectrum: On hover / Always" (default On
  hover, the user's words); still under the player bar's Rhythm strength.
- S27 Equalizer and listening controls in the right panel. User: "The
  equalizer its a thing that the user might want to change constantly [...] So
  i think it makes sense in the right panel [...] should we creae a icon in the
  player or just to make there like the details tab?"; after the answer:
  "yeah, except for the output popover, the buttons in the player bar its for
  things frequents, the output popover its likely not very used overall. So
  having in another position or directly live in settings".
  - (a) Equalizer inside Sound (tab and Details section): presets as chips
    (the app's PRESETS), a compact 10-band curve (±12 dB, the app's bands), an
    On/Off switch, and a loudness normalisation switch. The fake feed's
    spectrum follows the EQ, so moving a band shows in the spectrum above.
  - (b) A sliders button in the player bar's panels group (beside lyrics and
    queue) opens the panel on the equalizer; pressed while it shows.
  - (c) Sleep timer at the end of the Queue tab: Off, the app's minutes, End
    of this track; a quiet countdown while set; pauses at expiry.
  - Output device stays in Settings (no popover). Gapless and silence
    trimming stay in Settings.
  - (d) Not a copy (L28): keep the app's data (presets, bands, ±12 dB,
    timer minutes) but redesign the interaction: EQ curve drawn over a faint
    live spectrum; preset preview as a ghost line on hover/focus; "Compare"
    held to bypass; headroom note above +6 dB; "Save as preset…" custom
    chips. Sleep timer: 30 s fade-out, "+5 min" while running, "End of the
    queue" choice, a moon status with the remaining time in the player bar.
    Need the real core before shipping: EQ bypass, headroom pre-gain, saved
    custom presets, fade-out, End of the queue.
- S28 Sound and sleep timer, round two. User: "the sleep timer its in the
  bottom. Can be very hard reach it if the queue its large. Also, just to
  confirm. The equalizer in UX its better than the slider right? I mean, for a
  user non-musician can be confusing, theres way to combine slider and the
  equalizer. Also the sound tab needs reordering, the equalizer it is in the
  bottom and im wondering myself if the spectrum and equalizer its repetitive
  or make it better"; after the answers: "yeah build all three".
  - (a) Sleep timer as a fixed footer of the Queue tab (the list scrolls
    under it): "Sleep timer · Off" at rest; "Stops in 14:56 · +5 min ·
    Cancel" while set; choices open upward. The player bar moon stays.
  - (b) Equalizer in two layers: Simple (default) = preset chips + three
    sliders Bass / Voice / Treble that move groups of bands; Detailed (a
    toggle, remembered) = the 10-band curve whose points sit on faint
    vertical fader tracks. Both edit the same gains; a simple slider reshapes
    the curve.
  - (c) One graph: the separate Spectrum section is removed; the spectrum
    behind the EQ curve becomes the full one (peak caps). Order: Equalizer,
    Tempo, Scope, Meters.
- S29 Library page, round one (pages start here). User: "Its the turn of the
  pages, first, the library page. Give me your insight if theres room for
  improvements, specially in terms UX and UI, for example, the tag manager i
  have in mind, the search bar positioning, etc."; then, with a reference
  image (a popover: Any / All / Exact segmented, "Search tags...", an
  "Untagged" row, checkbox + colour dot + name + count rows, footer "Left-click
  include · right-click exclude"): "even this design i have in mind you should
  be improve and matching the design of the overall app [...] But yeah, id
  like you build this fixes now". Lab only.
  - (a) One toolbar row under the title: Play, Shuffle, then on the right a
    filter field ("Filter library", `Ctrl+F` or `/` focuses, `Esc` clears),
    Tags, Sort, View. The title block collapses as the list scrolls and a
    small "Library" label takes its place in the toolbar (lab switch).
  - (b) Sort is one menu: Sort by (the app's options the fake data can
    answer) and Order (the field's own words, "Newest first", "A – Z").
  - (c) View menu: Flat list / By artist / By album. Grouping applies to the
    filtered, sorted list; no control is disabled and the "Grouped by artist
    —" apology line is gone.
  - (d) Tags popover after the reference: Any / All / Exact with a one-line
    meaning under it, tag search, Untagged, rows with a tri-state box (include
    / exclude), dot, name, count. Improvements: exclude is visible (a minus
    button in the count's slot on hover, besides right-click and the `-`
    key); Enter on a search with no match creates the tag; "Manage" turns the
    same popover into the tag manager (rename inline, colour swatches,
    delete with undo, new tag), so tags no longer live only in Settings.
  - (e) Active filters strip under the toolbar, only while tags filter:
    chips (excluded ones marked), the match word, Clear.
  - (f) Tags in rows: neutral chips with a colour dot (lab switch Dot /
    Tinted, the app's tinted chip), two then +N.
  - (g) Rows show the sorted value when it is not already visible (date
    added, last played, play count). Totals read in days past 48 hours.
  - (h) A letter rail (A–Z jump) on the list's right edge when sorted or
    grouped by title, artist or album (lab switch).
- S30 Library page, round two. User: "Its looking good, Theres two details,
  maybe a option, like a visual thing, because showing the last yesterday song
  or the tags for visuals, you know? Also the header top, that animation, i
  dont what it is, if its the spacing, maybe its the button and the shuffle
  fixed, or maybe its the space its left when the header top its fixed in
  comparison with the right panel. There's a term UX for explain to me? Or
  maybe im overthinking?"; after the answer (layout shift; misaligned axis;
  information density): "yeah build both so i can try it".
  - (a) No layout shift: the title block scrolls away with the list and the
    toolbar pins at the top (opaque, above the rows); the list never moves
    because the head changed size. A compact "Library" label fades into the
    pinned toolbar once the title has scrolled out. Group headings stick
    under the pinned toolbar; the letter rail's jumps land under it.
    Lab switch "Title": Scrolls away (default) / Folds (T31's) / Fixed.
    Round two (L38): no compact label in the pinned toolbar, and nothing in
    it changes size or position on scroll or while filtering (the T32 field
    squeeze was a sideways layout shift).
  - (b) The library's top lines up with the open right panel: measured, and
    the head's spacing set so they share a horizontal line where both start
    under the title bar. The panel itself is not changed. Round two (L38):
    with a custom title bar and the panel reaching the top (its tabs in the
    title bar), the library title lines up with the panel's first row under
    the title bar (Queue's Up next / Recently played). The head's spacing
    follows that setting, not whether the panel is open, so opening or
    closing the panel never moves the library.
  - (c) View menu "Show in rows": Tags, Sort detail (checkboxes, both on by
    default, remembered); the menu stays open while toggling them.
- S31 Unified title bar for the library. User: "i feel like when the right
  panel it in the title bar, the title library and the fixed should be in the
  header too. Even if the custom title bar lines up with "Up next" , there's
  still extra space which are not used. Unless that extra space its
  overthinking of me or you think could be filled with another thing in a way
  more creative"; after the answer (unified title bar): "Yeah, build it with a
  lab switch so i can try it. The other alternative its to make the tittle bar
  more bigger so the pills can stay 36px right?". Lab only.
  - (a) Library lab switch "Toolbar: In content / In title bar". In title
    bar, with the stage's custom title bar only: the title bar row holds
    sidebar button, a small fixed "Library" label (never animated), then the
    filter field, Tags, Sort, View, then (when raised) the panel tabs and the
    window buttons. The content keeps the big title, meta and Play/Shuffle,
    which scroll away; there is no pinned toolbar in the content (the bar is
    it). The active filters strip stays in the content, pinned at the top
    while tags filter. Gaps between groups stay draggable for the window.
    Native title bars: the toolbar stays in the content whatever the switch.
    By setting, never by whether the panel is open.
  - (b) Stage switch "Title bar: Standard (36px) / Tall (48px)", custom style
    only, WinUI's tall title bar: window buttons, sidebar button, raised
    panel tabs and the library toolbar follow the height. Pills: 36px in
    Tall, as tall as fits in Standard (about 30px).
- S32 Docking header (replaces S31a's "In title bar"). User: "Well, being
  honest its looking bad. I dont like it. When i say the title in the in the
  title bar, have to feel its being part of the content too. I feel its
  breaking the layout this aproach. Then, before of the scrolling maintain
  the original design, thats when we scrolling and the title stay fixed and
  then there stay in the title bar. You understand me?"; then "Build it, also
  the tall mode its looking very good, keep it."; on the docked title: "go
  for A". S31b (Tall title bar) stays.
  - (a) At rest: exactly T33's layout (big title, meta, toolbar with Play,
    Shuffle, filter, Tags, Sort, View in the content); the title bar above
    the library is empty and draggable.
  - (b) One toolbar, never a copy: the library column reaches up under the
    title bar (as the raised right panel does), and the same toolbar
    element (with the active filters strip) is sticky, so scrolling carries
    it up until it docks in the title bar row and stays; scrolling back
    returns it. Typing in the filter or an open menu never loses focus at
    the handoff. No layout shift: nothing in the toolbar changes size or x
    between rest and docked.
  - (c) No small title when docked (A): the sidebar's highlighted Library
    already says where you are. Docked controls sit in the library's
    column, at the content's left edge, not over the sidebar.
  - (d) Designed for the Tall bar (48px, 36px pills: the docked band is the
    bar row); in Standard the docked band is 48px and overhangs the 36px bar.
  - (e) Without the custom title bar, or with "In content": T33 behaviour.
  - Decision (L45): pages whose name only lives in the header (playlist,
    album, artist) should dock their title and Play (option C) when they are
    designed; the Library does not need it.
- S33 Library toolbar size and corners. User: "The spacing in the docker
  title bar simply not match. Looks off, maybe its the size of the icons and
  font. [...] with the spacing i mean that the button and text its too close
  to the edge, dont feel clean and feels claustrophobic, you have some
  ideas?"; after the answer (32px controls, WinUI's height, in the 48px bar):
  "Yeah build it, also a suggestion, changing the rounded buttons around
  about the play buttons and shuffle and maybe the other buttons too, not too
  circle and less rounded. I feel would look better in that way". Lab only.
  - (a) Library lab switch "Toolbar size: 36 / 32" (default 32): the same
    size at rest and docked (no layout shift); text 13px and icons 16px
    stay; horizontal padding scaled to match; the docked band stays 48px,
    so 32px controls get 8px above and below.
  - (b) Library lab switch "Corners: Pill / Soft (10px) / Rounded (6px)"
    (default Soft) on Play, Shuffle, the filter field, Tags, Sort, View and
    the "Clear filters" button. Tag chips stay round (labels, not buttons).
- S34 Library toolbar, round three. User: "About the corners i mean by this
  reference: [clipboard image: rounded rectangles ~8px, Play a light grey
  fill with an outlined play icon, Shuffle a dark grey fill, no borders,
  "56 songs" after them], also i admit its looking better. But i dont know
  why i feel the need change the size of the text and icons too to match of
  the size of the right panel. But the problem its the spacing between the
  axis y, are you sure its matching right? Also i have some ideas too,
  there's some icons to make space and room, and its smart, like the tag icon
  just only, the text its unnecesary since the icon, also the filter bar,
  change it for a obvious more icon and make just a button, when click then a
  transition in the bar to make a search, that works in terms UX? Also
  considering to add the library name too, without layout shifting
  obviously, but if we can make it a design this way, we can recycle when we
  go to the playlist."; after the answer: "yeah, do that?". Lab only; each a
  switch next to the current ones.
  - (a) Toolbar size adds 28 (the panel tabs' h-7): 36 / 32 / 28, default
    28; same at rest and docked; docked air (48 - 28) / 2 = 10px; text 13px
    and icons 16px unchanged; control top and bottom edges match the raised
    panel tabs' (measured).
  - (b) "Style: Outline / Filled" (default Filled), after the reference:
    rounded rectangles (Corners default Rounded 8px; Rounded becomes 8px),
    no borders; Play a light grey fill (not white) with dark text and the
    play icon, the others a dark grey fill (foreground ~8%), hover a step
    lighter; works in light theme by the same tokens. Correction (L53):
    Play stays the app's white primary with its solid icon in both styles;
    the reference was for the corners only.
  - (c) "Labels: Full / Compact" (default Compact): Tags and View icon only
    (View's icon shows the current view; Tags keeps its count badge;
    tooltips and aria-labels name them); Sort keeps its word.
  - (d) "Filter: Field / Button" (default Button): a search icon button at
    the right group's left end; click, Ctrl+F or `/` expand it leftwards
    into the free space between Shuffle and the right group (nothing else
    moves), focused; it stays open while it holds text or focus; Esc
    clears and collapses; reduced motion: no width animation.
  - (e) "Docked name: Off / On" (default On): once the big title has
    scrolled out, "Library · 10000 songs" (the meta line's words; filtered:
    the result count) fades in (opacity only) in the free space after
    Shuffle, truncating before the right group; hidden while the expanded
    filter covers that space. Built as a reusable component taking a name
    and meta, for playlist pages later (S32 decision, L45).
- S35 Playlist page (lab). User, after the proposal: "yeah, build it so we
  can try it and how's feels". The page reuses the library's design (Filled
  toolbar, 28px controls, Rounded 8px, docking header, DockedName).
  - (a) Header at rest: cover (~176px) left; a small kind label ("Playlist"
    / "Imported from YouTube" / "Automatic", from the sidebar's
    `playlistFacts`); the big name, renamed in place by clicking it (Enter
    saves, Escape cancels, empty refused); meta "42 songs · 2 hr 31 min";
    the library's toolbar under it.
  - (b) Toolbar: Play, Shuffle, Search button, Tags, Sort; a ⋯ menu instead
    of View (Rename, Change cover, Pin to sidebar / Unpin, Export, Delete
    playlist). Docks in the title bar like the library; DockedName shows a
    20px cover thumbnail + "Late night drive · 42 songs".
  - (c) Sort default "Custom order" (the app's PLAYLIST_SORT_OPTIONS);
    in custom order rows show a track number and a drag handle on hover and
    rows can be dragged to reorder (lab state, for the visit); under other
    sorts numbers and handles hide, and a drag attempt shows a quiet hint
    with "Switch to Custom order".
  - (d) Per kind, under the meta line: made by you: "Add songs" opening a
    picker that searches the library (add, see "Added", close);
    automatic: "Filling from:" artist chips with × and "+ Add artist";
    imported: "From YouTube · synced 2 days ago" and a Sync button (fake).
  - (e) Remove from playlist from the row's ⋯ menu, with an Undo strip
    (no confirmation dialog).
  - (f) Lab switch "Header tint: Off / Cover" (default Off): a faint wash
    from the cover's colours behind the header only.
  - (g) Empty playlist: "This playlist is empty" + "Add songs".
  - The Playlists index page (grid) is out of scope (next page).
- S36 Playlist header backdrop, cover size, description. User: "just the
  details of how its the tint doing it. I think its a good details more
  expanded in colors but maintain the contrast obviously. Similar a how
  spotify do his colors in playlist. [...] also playlist will have
  descriptions so would be nice added in the lab too. And im considering a
  different desing, like the size of the cover in the large, or instead of
  tint, the same thumbail cover but with a filter" with two references
  (1: the cover blurred and darkened behind the header and continuing
  faintly behind the rows, a darker translucent band at the toolbar;
  2: the cover blurred behind the header only, fading to black before the
  rows); then: "yeah build it, but you stick to the reference 2 its a
  mistake, and personally i like more reference 1, i think you missed a
  setting in the lab so how much the color of the playlist fade into the
  list. Like reference 2 and reference, this covers spotify aproach and my
  reference so we can compare". Lab only; replaces S35(f)'s Header tint.
  - (a) Lab switch "Backdrop: Off / Colour / Blurred cover" (default
    Blurred cover). Colour (Spotify): the cover's dominant colour, its
    OKLCH lightness capped (e.g. <= 0.42) and chroma kept, as a gradient
    from the top. Blurred cover (references): the cover scaled up, heavily
    blurred (~60-80px), darkened, saturation kept.
  - (b) Lab control "Fade into list" (the user's missing setting), three
    named stops plus a free slider is fine: Header (reference 2: gone by
    the toolbar's bottom), Partway (Spotify: fades out ~240px into the
    rows), Behind list (reference 1: stays faintly behind every row, a
    translucent scrim over it). Default Behind list. Correction (L60,
    L61): Behind list follows reference 1's opacity profile: the bright
    blurred cover behind the header, a dip to a darker translucent band at
    the toolbar row, then the picture recovering behind the rows (dimmer
    than the header but clearly visible, not a uniform faint wash), scrims
    keeping row text AA.
  - (c) Contrast kept in every setting: a scrim behind the title block and
    under rows so the name, meta, description and row text meet WCAG AA
    (4.5:1 for 13px text) on the brightest generated cover; verified.
  - (d) The backdrop lives in the playlist's column only (never over the
    sidebar), reaches up under the title bar when docking is on, and the
    docked band takes the backdrop's colour at its height instead of black.
  - (e) Lab switch "Cover: 176 / 232" (default 176).
  - (f) Description under the name: muted 13px, up to 2 lines then "more"
    / "less"; click to edit in place (Enter or blur saves, Escape cancels,
    empty clears it; "Add a description" when none). Seeded: some short,
    one long (wraps past 2 lines), some none.
  - (g) Generated artwork covers for the lab (drawn by code: shapes,
    strong contrast, several hues), used by the playlist page and the
    sidebar's playlist covers so the blur can be judged; gradients stay
    as a lab switch "Covers: Artwork / Gradient" (default Artwork).
- S37 Playlist backdrop, round two (corrects S36). User: "thats not the
  result i want, you misunderstood me, two things, here are your covering
  all the list, i never say that, just the way reference 1, with behind
  list and then the list its going normal. Also the title bar windows, i
  mean not using the filter when fixed, i mean by that, not work, also you
  just delete all other versions, i never say that i just wanted a
  comparison". Lab only.
  - (a) Keep every version as an option (comparison, never replacement):
    Backdrop gains back T38's "Tint" (its cover wash, as it was) beside
    Off / Colour / Blurred cover; Fade keeps Header, Partway, and the
    T39a whole-list version renamed "Whole list"; nothing removed.
  - (b) New fade "Reference 1" (default): the blurred picture behind the
    header, a darker translucent band at the toolbar with the picture
    still showing through, the picture recovering behind the first rows,
    then fading out so the rest of the list sits on the normal background.
    It scrolls with the page (not fixed to the column), so once scrolled
    past, the list is plain. A lab slider "Reach into list" sets how far
    below the toolbar it fades out (default ~320px, fade over its last
    ~160px).
  - (c) Docked: the title bar band over the playlist's column shows the
    backdrop through a translucent dark layer (the blurred cover in
    Blurred, the colour in Colour, the wash in Tint), as reference 1's
    band, never a flat colour; rows scrolling under it stay unreadable;
    never over the sidebar; text on it AA.
  - (d) Contrast AA for every text in every backdrop x fade (rerun the
    t39 contrast script with the new options).
- S38 Playlists index page (lab). User: "Ok, not bad. For now its fine.
  Now the playlist page displaying all the playlist. How's your idea in
  terms UX and acoplying for the design we are following?"; after the
  proposal: "start building now". Reuses PageFrame / PageHeader (docking,
  28px Filled toolbar, DockedName), no backdrop.
  - (a) Header: "Playlists", meta "9 playlists · 512 songs"; toolbar: the
    primary is "New playlist" (with a ▾: Import from YouTube / SoundCloud,
    fake), Search (by name), Kind filter All / Made by you / Imported /
    Automatic (the sidebar's kinds), Sort Recently played / Most played /
    Name / Date created (the sidebar's orders and playlistFacts), View
    Grid / List (default Grid). Docks like the library; docked name
    "Playlists · 9".
  - (b) Grid: cards ~176px auto-filling the width (more columns, not bigger
    cards); artwork cover (the shared covers store, Artwork / Gradient),
    name, "42 songs · Automatic"; hover: a round Play button on the cover's
    corner (plays without opening, the playlist as player.source) and a ⋯
    menu (Rename inline, Pin / Unpin via sidebar.togglePin, Delete with
    Undo); click opens the playlist page; the playing playlist shows live
    playing bars; pinned ones a small pin mark.
  - (c) List: rows like the library's (cover, name, kind, songs, duration,
    last played), same hover Play and ⋯ menu.
  - (d) New playlist: a card first in the grid (row first in the list) with
    its name field focused, no dialog; Enter creates (opens it? no: stays,
    shows it), Escape cancels; empty refused.
  - (e) Keyboard: arrows move through the grid, Enter opens, Space plays.
  - (f) Empty / no-match states; edits shared with the playlist page's
    store for the visit (renames and deletes show on both).
  - No "Jump back in" row (the sidebar and the Recently played sort cover
    it).
- S39 Sidebar Settings and history in the right panel (lab). User:
  "now i wanna ask you something, its about two things, the settings and
  history, especially in the sidebar [...]"; then "id say in the foot just
  holds settings, cache its even rarely used and repetitive when we already
  have the settings, so its just replacing cache with a settings. And about
  the right panel, yeah, just when we click "se all", and then there in the
  right panel show the full history, "the recently played" should cover
  youtube/souncloud too, im thinking its better this way and more intuitive
  with "recently played" but i feel see all become repetive, whats your
  call?"; then "yeah build it, but i want a toggle to put the settings in
  the footer sidebar or in the sidebar list for a comparison." Lab only;
  every earlier version stays an option.
  - (a) Lab switch "Settings: Foot / List" (default Foot). Foot: the
    sidebar's foot holds Settings (gear + label expanded; gear in the icons
    rail's bottom) in place of the cache meter. List: today's nav item.
  - (b) Lab switch "Cache: Near full / Always" (default Near full). Near
    full: the cache meter shows above Settings only when storage is close to
    full ("Cache almost full · 9.6 of 10 GB", click opens Settings);
    a lab slider or URL sets the fake usage to show it. Always: today's
    meter.
  - (c) Lab switch "History in sidebar: Off / On" (default Off): the
    "Recently played" nav item is kept as an option, default hidden.
  - (d) The Queue tab's "Recently played" view becomes the full history:
    no cap and no "See all", grouped by day (Today, Yesterday, This week,
    Earlier), a small search field at its top, library songs and
    YouTube / SoundCloud songs never saved (a small source mark), their ⋯
    with "Save to library", the view's ⋯ with "Clear history" (Undo). Keep
    the Up next / Recently played switch. Fake history data across several
    days (library-wide, not this queue only), streamed items included.
  - Needs the real core before the app: every play recorded, streamed
    songs included (odd/later.md "Queue history is library-wide").
- S40 Search page for online songs (lab). User: "i want to move to the next
  page, and its the final one, the search page, when searching for online
  songs, need a improvement in terms UX and matching with the new look of the
  app. You can see the actual page today in production so we can see the flaw
  and the improvements"; on "all sources": "no, the all sources dont work.
  [...] the user change the source when wanna search for a song specifally in
  the source, if not found the song in a source, simply change the source.
  Thats why the top results or mergin artists, songs, playlist merge also
  dont work. Its noise [...] the network request would be worse"; then "yea,
  so i can try it and how's feels". Lab only, after the app's
  src/components/provider-search.svelte and src/lib/provider-search.svelte.ts
  (read only).
  - (a) One source and one kind at a time; one request per search; no
    "All" sources, no merged kinds, no top result.
  - (b) Header on the shared PageFrame / PageHeader (docking, 28px Filled):
    a large search field as the hero, focused on open, docking with the
    toolbar; the source as one segmented control YT Music · YouTube ·
    SoundCloud (remembered); switching keeps the query and reruns it there.
  - (c) Kind chips Songs · Playlists · Artists under it; a kind the source
    cannot answer (YT Music: songs only; SoundCloud: no playlists or
    artists, per the app) stays visible, disabled, with a tooltip; nothing
    appears, disappears or moves when switching. Correction (L79): the core
    (`src-tauri/core/src/providers.rs` `searchable_kinds`) gives SoundCloud
    all three kinds; the "no playlists or artists" came from a stale comment
    in provider-search.svelte.ts. Only YT Music has disabled chips.
  - (d) No results: "Nothing for “x” on YT Music" with one-click "Try
    YouTube" / "Try SoundCloud" (one request, on click).
  - (e) Results cached per source + kind + query for the visit: switching
    back is instant (no fake delay).
  - (f) Song rows like the library's: cover, title, artist, a small source
    mark, plays/views, duration, a quiet "30s preview" mark where it applies;
    hover Play, "+" add to library (turns ✓), ⋯ (Add to playlist, Go to
    artist, Open on <source>). Playlist and artist results as rows (cover,
    name, count / kind).
  - (g) Opening a playlist or artist result: its own page in the playlist
    page design (cover, kind label, name, meta, Play / Shuffle / Save to
    library); Back returns to the search with results and scroll kept.
  - (h) Before typing: Recent searches (removable, per visit) and "Played
    from search" (streamed entries from data/history.svelte.ts, never
    saved).
  - (i) While typing: debounced search (the app's), previous results stay
    dimmed with a spinner in the field; no empty flash. Errors: one line
    under the field with Retry (a fake error reachable by URL).
  - (j) Copy fixed: no claim that playing saves to the library.
  - Fake online catalogue per source (deterministic, with overlaps across
    sources like real catalogues, some previews on SoundCloud, a live one on
    YouTube); fake latency ~400 ms; URL params for screenshots.
- S11 Lyrics backdrop. User: "The background in the lyrics should use the
  cover but that filter similar to the original screen lyric."
- S41 Title bar settings (lab), one group that replaces the stage's title
  bar style switch. User (L81, L82, L83), verbatim per item:
  - (a) Height slider. "the title bar have two version, Standard or Size,
    but i suspect maybe i wanna more bigger even, so maybe a slider with the
    minimum trheeshold and then maximize the title bar." and "my idea it is
    the title bar height its adjust so when the toolbar becomes sticky and
    stay in the bar, its adjust." Slider from today's Standard (36px) up to
    72px; with the toolbar In the bar, the bar grows to fit the docked
    toolbar when it does not fit; Under the bar keeps the slider height.
  - (b) Always / Dynamic. "with always i mean the title bar always showing,
    even if the toolbar stay sticky under the bar or place it in the bar.
    With dynamic means the title bar become part of the content. So when i
    enter to all songs in rest, the bar its part of the content of the page,
    and when scrolling the toolbar stay sticky like today in the bar, or
    under the bar like i said."
  - (c) Toolbar on scroll: In the bar / Under the bar. "a configuration the
    toolbar when scrolling keep below of the title bar." In the bar is
    today's docking (T35). (b) and (c) combine freely: four states.
  - (d) Right panel: In the bar / Card below. "I wanna rework it to decide
    if the right panel icons its acopled in the title bar or it just card
    and below of the title bar." and "I was imagining the current settings
    overlap like region or card." Replaces the panel's Frame (region / card)
    and Reaches title bar switches.
  - (e) Replaces the style switch. "This settings should be replace the
    title bar custom, or window, or macos or nothing. You can see the
    majority of the settings just work when custom window its activated,
    but this setting overlap". The custom bar is the only bar; the Size
    switch (Standard / Tall) and the Library Toolbar switch (In content / In
    title bar) go too. Explicit user exception to L65.
  - (f) Every page. "if we enter to playlists or in all songs the title bar
    its showing": Library, Playlist, Playlists index and Search behave the
    same.
  - (g) "build all the steps in once so i can feel it".
- S42 Title bar refinements after the user's tryout (L87), verbatim per
  item:
  - (a) Dynamic. "the bar in dynamic mode should be appear the bar only
    when the toolbar reach the top. There's no bar until the toolbar reach
    to be docked. For example, in a playlist, appear the bar before the
    toolbar can acoply in the bar. That should dont happen." The backdrop
    shows only once the toolbar is stuck (docked In the bar, or pinned
    Under the bar), not as soon as the page scrolls.
  - (b) Under the bar. "when the toolbar it is under the bar, the spacing
    looks off, and the color should be slightly different", clarified
    (L88): "i mean when the toolbar its under the bar but the right panel
    tabs are still in the title bar." With Under + panel In the bar, the
    pinned toolbar gets real air from the bar's line and lines up with the
    panel's first row under its raised tabs where they are close; the bar takes a tone
    slightly different from the content: lab slider "Bar tone" (0-8%
    foreground mixed into the surface, default 3%), also used by the
    toolbar while docked In the bar so the bar never changes colour when
    it docks.
  - (c) Always. "in always mode the spacin for the content looks off too.
    When i enter a playlist in always mode, the title of the content its
    very close to the bar." With Always, the title starts 24px below the
    bar on every page; Dynamic at rest keeps today's spacing.
  - (d) "when under the bar, and the right panel its under too, the toolbar
    and the tabs should be aligned too, looks off." Under the bar with
    Right panel Card below: the toolbar's centre line equals the card's
    tab row centre line. It follows the setting, never whether the panel
    is open (no layout shift).
- S43 Toolbar tone and backdrop (L89-L91), verbatim per item:
  - (a) "the tone bar you misunderstood me, i mean the toolbar when it is
    under the bar only." The tone slider (renamed "Toolbar tone") tints
    only the toolbar's band while it is pinned Under the bar. The title
    bar backdrop and the band docked In the bar keep the plain window
    surface (plus the bar's hairline).
  - (b) "When the toolbar its docked in the bar, the blurred cover dont
    work in the docked toolbar, colour either, and the tint, as you can
    say this filter it is for the playlist itself, but i feel something
    off with the toolbar, maybe dont add colour, and if added color should
    be subtle, like a detail". Lab switch "Toolbar backdrop": Neutral
    (default; the pinned or docked band shows no playlist colour) / Hint /
    Backdrop (T39-T40's look, kept to compare), on playlist pages, Under
    and In the bar alike.
  - (c) Hint. "i want the hint as the faint wash, but i was thinking not
    in the entire toolbar, more like in certain areas like ilumination,
    like in a drawing and you paint the colour in a way that feels like a
    light" and "you idea is right, you can build the refinements": light
    coming from the docked cover, a soft oval glow of the playlist's
    dominant colour centred behind the cover, strongest there, fading to
    nothing; the rest of the band stays neutral. It fades in (150 ms) with
    the docked cover, never before it. Lab sliders Glow strength (6-60%,
    default 24; was 6-16, default 10, widened per L94) and Glow reach
    (150-400px, default 260).
- S44 Glow source and a second spot (L95). User: "feels so right, i was
  thinking expands a little to the right the glow, i mean, not only the
  cover, expands too the title of the playlist and the count songs. And
  maybe add another spot of glow so i can test it".
  - (a) Lab switch Glow source: Cover (S43c) / Name (default): one oval
    centred on the docked name block (cover, title, song count), spanning
    it and fading out Glow reach px past its ends; same strength.
  - (b) Lab switch Second spot: Off (default) / Play / Tools: a second,
    smaller glow behind the Play button or the right-hand group, in the
    cover's second colour when the palette has one, else the same
    colour; its own strength slider. Same fade-in gate as the main glow.
    No layout change.
- S45 Adaptive colour from the playing song's cover (lab), L97-L98.
  User: "I want to do another thing, this is a idea i have to a config in
  the app to adaptative theme or colours, which means the colors change
  depending of the cover of the current song playing. But we need to think
  what area or places the color should change, i need your UX experiencie
  to guide me here. I was thinking places like the player bar slider,
  volume, the spotlight in the lyrics, the eq equalizer and sounds, we
  should change the text or the background subtle of the app? Maybe that
  is some layers, maybe a config to adjust each layer, what your think?"
  then "yeah, build this, all the needs, but you can skip layer 3".
  - (a) Colour means "what is playing now": taken from the playing
    track's cover (dominant colour, lifted to read as light like S43c's
    `light`; a near-grey cover stays white).
  - (b) Layer 1, Playback accents: the seek bar's played part, the volume
    fill, the playing bars on the current row (lists and sidebar), the
    lyrics spotlight on the current line, the EQ curve / sound meters /
    tempo lights. Unifies the existing per-feature Cover options where
    they exist.
  - (c) Layer 2, Ambient, very subtle (about 3-6 %): a soft wash behind
    the player bar coming from its cover, and the right panel tint.
  - (d) Layer 3 skipped (L98): no colour on body text, selection / focus
    / toggles, the Play button or the whole window background, and no
    settings for them.
  - (e) Rules: crossfade on song change (about 600-800 ms, tunable);
    on a playlist page the backdrop keeps the playlist's colour and the
    song's colour stays on the playback controls.
  - (f) Configuration: app-level Adaptive colour Off / Accents / Accents
    + Ambient with an Intensity slider; in the lab, one toggle per
    element and the transition time.

## Tasks

- [x] T1 (S3) Soft window glyphs in the app: `src/components/window-controls.svelte`.
      Route: inline. Check: `bun run check` 0 errors. Commit: none yet.
- [x] T2 (S4) Title bar in the app: 40px bar, 40px app buttons with inset hover
      pill, 16px icons, window controls 44x40 with full-rectangle hover, close
      hover = red glyph only, 1px divider before the window controls, no bottom
      line, fullscreen strip 2.5rem. Files: `titlebar.svelte`,
      `activity-button.svelte`, `theme-toggle.svelte`, `window-controls.svelte`,
      `fullscreen/fullscreen-player.svelte`. Route: inline. Check: `bun run check`
      0 errors. NOT seen rendered by the agent (app only renders in Tauri); the
      user approved B by eye but has not confirmed the divider and the red-X
      close. Commit: none yet.
- [x] T3 (S5) Lab sidebar: `design/src/screens/desktop/sidebar/*`,
      `design/src/screens/desktop/settings/SettingsView.svelte`,
      `DesktopApp.svelte`, `design/REPLICATION.md`; `IconRail.svelte` deleted
      (staged). Route: gentle-ai-worker (4 rounds). Check: lab `bun run check`
      0/0, screenshots viewed. Commit: none yet.
- [x] T4 (S7) Lab right panel: `design/src/screens/desktop/panel/*` (state,
      shell, Queue/Lyrics/Details tabs, lab section), wired in `DesktopApp.svelte`
      and `PlayerBar.svelte`; REPLICATION rows "Right panel". Route: inline
      (one unit; the first worker mvzo325q-5-3exu failed before writing), then a
      screenshot worker (mvzvy9b1-1-dvcz). Check: lab `bun run check` 0/0;
      9 headless shots pass (docked queue/lyrics/details, floating, hybrid at
      1440 and 1000 wide, closed docked/floating, title bar and player bar
      pressed states). Not seen: open/close animation, drag resize, 480px max,
      unsynced/instrumental lyrics. Decisions in L7. Commit: none yet.
- [x] T8 (S8) Panel lyrics tools: tools row (Synced badge, romanised toggle,
      offset stepper +/- and `[` `]`, search icon), follow stops on manual
      scroll with "Back to the current line", "Which one is this?" picker as a
      sub-view, romanised subset (`track.id % 7 === 3`, original Japanese song
      + romaji, panel only). Route: gentle-ai-worker mvzwpjrm-2-oacf (context
      backstop). Files: `panel/LyricsTab.svelte`, `panel/lyrics/*`,
      `design/src/data/lyrics.ts`. Check: lab check 0/0 (parent re-ran), shots
      of every state, CDP: scroll/resume/offset/Escape pass. Lab URL params
      `lyricsTrack`, `lyricsPicker=1`, `lyricsRomanised=1`. Not tested: 280px
      width, drag/keyboard scroll paths. Offset sign follows the fullscreen
      `offset-control.svelte` ("+" = earlier), not `lyrics-view.svelte`.
      Commit: none yet.
- [x] T9 (S9) Recently played in the Queue tab: Up next / Recently played
      switch (`rightPanel.queueView`, `?rightPanelQueue=history`), last 20,
      "See all" opens the Recently played page. Route: inline. Files:
      `panel/QueueTab.svelte`, `panel/right-panel.svelte.ts`,
      `panel/RightPanel.svelte`, `DesktopApp.svelte`. Check: lab check 0/0,
      history shot viewed. Commit: none yet.
- [x] T10 (S10) Icon tabs: `list-music` / `mic-vocal` / `disc-3`, selected tab
      opens its label in a pill (motion-safe slide), others icon + tooltip.
      Route: inline. File: `panel/RightPanel.svelte`. Check: lab check 0/0,
      shot viewed. Commit: none yet.
- [x] T11 (S11) Lyrics backdrop: the cover behind the whole panel while the
      Lyrics tab is open, as `lyrics-view.svelte` draws it (blur 90px,
      saturate 150%, 40%, -inset-24), fading with the tab. Route: inline.
      File: `panel/RightPanel.svelte`. Check: lab check 0/0, shot viewed (the
      lab's flat gradient covers read as a strong solid tint; real artwork
      varies more). Commit: none yet.
- [x] T12 (S12) Panel as a card: docked and floating share one frame, inset
      `CARD_GAP` 8px, 12px radius, 4% foreground lift, no hairline; floating
      adds the shadow and a faint ring (it lies over content). Hybrid's rule
      counts both gaps. Route: inline. Files: `panel/RightPanel.svelte`,
      `panel/right-panel.svelte.ts`, `design/REPLICATION.md`. Check: lab check
      0/0, docked queue/lyrics and floating shots viewed. Commit: none yet.
- [x] T13 (S13) Panel frame switch: lab "Panel frame: Region / Card"
      (`rightPanel.frame`, saved, `?rightPanelFrame=`), default Region: docked
      panel full height, flush right, 3% tone, no gap/radius/line, top padded
      so the tabs stay level with the sidebar's first row; Card kept as T12.
      Floating is always the card. Route: inline. Files:
      `panel/right-panel.svelte.ts`, `panel/RightPanel.svelte`,
      `panel/RightPanelLabSection.svelte`, `design/REPLICATION.md`. Check: lab
      check 0/0, region queue/lyrics shots viewed. Commit: none yet.
- [x] T14 (S14) Panel polish: region gets a 12px rounded top-left corner only;
      the cover tint is on every tab (10% Queue/Details, 40% Lyrics); the
      Queue tab's Up next / Recently played switch is two words (active bright)
      instead of a pill track. Route: inline. Files: `panel/RightPanel.svelte`,
      `panel/QueueTab.svelte`, `design/REPLICATION.md`. Check: lab check 0/0,
      region queue and details shots viewed. Commit: none yet.
- [x] T15 (S15) Region corner 12px -> 8px; Queue/Details tint back to 0 by
      default, lab slider "Queue/Details tint" 0-10% (`rightPanel.quietTint`,
      saved, `?rightPanelTint=`); Lyrics keeps 40%. Route: inline. Files:
      `panel/right-panel.svelte.ts`, `panel/RightPanel.svelte`,
      `panel/RightPanelLabSection.svelte`, `design/REPLICATION.md`. Check: lab
      check 0/0, region queue shot viewed. Commit: none yet.
- [x] T16 (S16) Lab switch "Reaches the title bar" (`rightPanel.reachTop`,
      default on, saved, `?rightPanelTop=1|0`), docked region only: panel top
      at the window edge, header = title bar strip height, 176px reserved for
      the title bar's panel button + window buttons, header X dropped (the
      title bar button closes), labels only from 340px. The strip goes on top
      with pointer-events only on its buttons; the row and content box clip
      sideways only (`overflow-x-clip`) while raised. Fix found on the way: the
      app root now has `isolate`, otherwise the panel's z-index painted over
      the stage's minimise/maximise buttons. Route: inline. Files:
      `panel/right-panel.svelte.ts`, `panel/RightPanel.svelte`,
      `panel/RightPanelLabSection.svelte`, `DesktopApp.svelte`,
      `design/REPLICATION.md`. Check: lab check 0/0; shots raised queue/lyrics,
      switch off, fullscreen over a raised panel. Not checked: window drag from
      the header, 280px width. Commit: none yet.
- [x] T17 (S17) Lab "Lyrics background": Spotlight (default; a soft
      foreground band centred on the sung line, moving with it, off while the
      follow is paused), Mono (greyscale blurred cover, 25%), Cover (40%, as
      before), Plain; top/bottom fade masks on the lyric column for all.
      `rightPanel.lyricsBackdrop`, saved, `?rightPanelLyricsBg=`. Route:
      inline. Files: `panel/right-panel.svelte.ts`, `panel/RightPanel.svelte`,
      `panel/LyricsTab.svelte`, `panel/RightPanelLabSection.svelte`,
      `design/REPLICATION.md`. Check: lab check 0/0; Spotlight, Mono, Plain
      shots viewed; first Spotlight placed a fixed band at 40% that missed the
      line early in a song, fixed to track the line. Not seen: the band moving
      during a scroll. Commit: none yet.
- [x] T18 (S18) Player bar layouts (Classic / Inline / Edge) and sizes
      (Compact / Default / Large) as lab switches (`?playerLayout=`,
      `?playerSize=`, saved under `design-lab:player-bar`). One scale table
      as `--pb-*` variables; layouts share four snippets; Edge uses its own
      `player-bar/EdgeSeek.svelte` (2px, 4px + handle on hover) and drops the
      hairline; Edge times sit by the transport ("0:51 / 3:12"). Route:
      gentle-ai-worker mw186am7-1-voc1 (context backstop). Files:
      `PlayerBar.svelte`, `player-bar/*`, `DesktopApp.svelte`,
      `design/REPLICATION.md`. Check: lab check 0/0 (parent re-ran); 9 combos
      at 1440 + classic/edge/inline at 1000 viewed; parent viewed edge and
      inline. Weak spot: Inline + Large at 1000px truncates the title. Not
      seen: Edge hover/drag, reduced motion. Commit: none yet.
- [x] T19 (S19) Player bar: "Controls: Refined / Current" switch (default
      Refined, `?playerControls=`) for every layout, and a Split layout
      (`?playerLayout=split`). Refined: outline icons at one size per scale
      step, gaps by purpose (`--pb-gap-*`), dot under shuffle/repeat when on,
      seek handle at rest (`player-bar/PlayerSeek.svelte`, a local copy of
      ScrubBar; EdgeSeek `handleAtRest`), no n/m counter. Lab-only screenshot
      aid `?playerShuffle=1`, `?playerRepeat=all|one`. Route: gentle-ai-worker
      mw190clt-1-jy87. Check: lab check 0/0 (parent re-ran); 9 shots viewed by
      the worker, classic and split crops by the parent. Weak spot: Split +
      Large at 1000px keeps the seek at 160px and the title drops to one
      letter (as is Inline + Large). Not seen: hover/drag/focus, reduced
      motion, light theme. Commit: none yet.
- [x] T20 (S20) Control order in Refined: `playFirst` (Inline/Edge) via
      `playButton`/`skipButtons` snippets; `controls` regrouped as panels ·
      volume · fullscreen (Current unchanged). Route: inline. File:
      `PlayerBar.svelte`. Check: lab check 0/0; Inline and Classic Refined
      shots viewed. Commit: none yet.
- [x] T21 (S21) "Seek: Line / Waveform" (default Line, `?playerSeek=`):
      `player-bar/PlayerWaveform.svelte`, monochrome canvas from Studio's
      `waveformPeaks`, heights 20/26/34 (Classic) and 36/44/56 (Inline,
      Split), hover tooltip with time + lyric line, slider keys; Studio-style
      times with "−remaining". Edge keeps its line. Route: gentle-ai-worker
      mw1awdty-2-8ci6. Check: lab check 0/0 (parent re-ran); 8 shots incl.
      light theme and Line unchanged; parent viewed classic and inline. Not
      seen: hover, drag, focus, reduced motion, Current + Waveform. The hover
      lyric uses Studio's lyrics source, not the panel's (romanised subset and
      panel offset can differ). Commit: none yet.
- [x] T22 (S22) "Rhythm: Off / Subtle / Strong" (default Subtle,
      `?playerRhythm=`): `player-bar/RhythmBackdrop.svelte`, 48 monochrome
      bars from the feed behind the bar (9% / 16%, max 55% height, cut to 20%
      behind `data-rhythm-quiet` text, none with reduced motion or hidden
      window, flat on pause). `PlayingBars` gains `live` (default false),
      passed from `TrackRow.svelte` and `panel/QueueTab.svelte` only. Note:
      the backdrop is `-z-10` and relies on the footer having no background.
      Route: gentle-ai-worker mw1bynm0-3-xvxq. Check: lab check 0/0 (parent
      re-ran); 8 shots incl. light, paused, reduced motion; live marks checked
      by DOM dumps; parent viewed classic Strong and edge Subtle. Not seen:
      motion live, Inline, Compact/Large, Current controls. Commit: none yet.
- [x] T23 (S23a) Right panel Sound tab (`audio-lines`, `?rightPanel=sound`):
      `panel/SoundTab.svelte`, `panel/sound/*` (tempo: BPM, four beat lights,
      bar.beat, 16-cell phrase; 32-bar spectrum with caps; L/R meters), lab
      "Sound colour: Mono / Cover" (`?rightPanelSoundColour=`). Raised header
      tab padding shrinks to fit four tabs at 280px; labels from 380px (was
      340). Reduced motion: no spectrum, levels kept. Route: gentle-ai-worker
      mw1cp731-4-6fcu. Check: lab check 0/0 (parent re-ran); 8 shots incl.
      Cover, light, 280/320/380 widths, reduced motion; parent viewed Mono.
      Note: the running dev server served stale CSS for Tailwind classes new
      to the project; the worker used existing classes. Leftover outside the
      repo: Git Bash `/tmp/t23css.txt`. Commit: none yet.
- [x] T24 (S23b, S23c) Player `source` (`isPlayingFrom`, `playQueue(...,
      source)`, lab `?playingFrom=library|playlist:<id>`); `?openPlaylist=<id>`
      in sidebar state; Play button on the playlist placeholder page. Sidebar:
      the playing source's row shows live bars instead of its count (expanded,
      rail badge on cover corner or beside the nav glyph, flyout row). New
      `HeaderSpectrum.svelte` (56 thin bars, 24px max, 7%) on the Library
      header and the playing playlist's header only. REPLICATION "## Ambient
      rhythm". Route: gentle-ai-worker mw1jz05c-1-421z (first run
      mw1ddhch-5-yuv5 failed with no edits, L22). Check: lab check 0/0
      (parent re-ran); 6 shots incl. icons rail, flyout, light; parent viewed
      the playlist shot. Not seen: motion, paused, reduced motion, B rail,
      Mica/Acrylic, Play button clicked. Header bars read sparse at 1200px.
      Commit: none yet.
- [x] T25 (S24a, S24b) Sound tab: `sound/SoundMeters.svelte` (LED ladders,
      hot end above -12 dB, peak hold, dB figures) and `sound/SoundScope.svelte`
      (phosphor trace, 72px); order Tempo, Spectrum, Scope, Meters;
      `SoundLevels.svelte` kept (L24); `soundOnScreen()` / `soundCover()` in
      `sound/sound.svelte.ts`. `HeaderSpectrum.svelte` redrawn as 36-48
      rounded bars, 28px max, 8%. Route: gentle-ai-worker mw1kk71u-2-rlpl
      (steered mid-task to keep the lines). Check: lab check 0/0 (parent
      re-ran); 5 shots; parent viewed meters/scope and playlist header. Not
      seen: motion, pause, reduced motion, 280/480px, header in light theme.
      Commit: none yet.
- [x] T26 (S24c, S24d) Lab switches "Sound: Own tab / In Details"
      (`?rightPanelSound=`, open state `?rightPanelSoundOpen=1`, saved) and
      "Meters: Segments / Lines" (`?rightPanelMeters=`). Shared
      `sound/SoundSections.svelte` used by the Sound tab and a collapsible
      Sound section in Details (closed by default, mounted only while open,
      200 ms height+opacity reveal); visible tab list drives the strip, keys
      and the raised header (labels from 348px with three tabs, 380px with
      four); a "sound" request in Details mode opens Details with the section
      open; `soundOnScreen()` widened. Route: gentle-ai-worker
      mw1kvn5s-3-81az. Check: lab check 0/0 (parent re-ran); 4 shots + 3
      diagnostic; parent viewed Details closed. Not seen: clicking the
      section, its animation, keyboard over three tabs, player bar buttons in
      Details mode, 280/480px, light, Cover in Details. A selected tab label
      looked half-collapsed in animated shots only (final DOM state correct).
      Commit: none yet.
- [x] T27 (S25) Header spectrum removed (`HeaderSpectrum.svelte` deleted by
      the parent) and the sidebar's playing marks removed (counts back). New
      shared `rhythm/RhythmBars.svelte` (clears bars behind measured text):
      behind the playing `TrackRow` (now `isolate`; 6% / 11%, 60% of the row)
      and at the sidebar's foot (56px, 9% / 16%, 7 bars on the rail, none when
      hidden). The player bar's "Rhythm" switch drives all three; the player
      bar keeps its own `RhythmBackdrop`. Route: gentle-ai-worker
      mw1lb73g-4-6kya. Check: lab check 0/0 (parent re-ran after deleting
      the file); 6 shots + crops; parent viewed Strong. Not seen: motion,
      pause, reduced motion, B rail, Mica/Acrylic, hide transition, scrolling
      the row away. Commit: none yet.
- [x] T28 (S26) Sidebar foot backdrop removed; `SidebarRow.svelte` gets a
      `spectrum` prop (row `isolate`, RhythmBars behind content, fade on
      hover / `:focus-visible`), set on the Library item or the playing
      playlist's row; labels and counts `data-rhythm-quiet`. Lab "Spectrum: On
      hover / Always" (`?sidebarSpectrum=`, default hover). Route:
      gentle-ai-worker mw1lp8tw-5-0f63. Check: lab check 0/0 (parent
      re-ran); 4 shots + 8 CDP crops incl. hover and B rail; parent viewed
      hover Library and the rail. Open: in the rail the playing playlist's
      cover hides almost all its bars (design decision for the user). Not
      seen: fade animation, reduced motion, keyboard focus, Subtle, light,
      pause. Commit: none yet.
- [x] T29 (S27 a-d) Data: `design/src/data/equalizer.svelte.ts` (app presets
      and bands, normalize, custom presets, bypass, headroom, `?eq=`),
      `design/src/data/sleep.svelte.ts` (minutes / end of track / end of
      queue, 30 s fade, +5 min, `?sleep=15|end|queue`), EQ in the fake feed.
      UI: `sound/SoundEqualizer.svelte` after Spectrum (curve over a faint
      live spectrum, ten slider points, preset chips with ghost preview,
      Compare held, Reset, Save as preset…, headroom note, loudness row); EQ
      button and moon sleep status in `PlayerBar.svelte`; sleep timer row in
      `QueueTab.svelte`; `focusEqualizer()` / `focusSleepTimer()` /
      `scrollWithinPanel()` in right-panel state. Route: gentle-ai-worker
      mw1mbbn1-6-cnos (data layer, then failed, L29) + mw238y8g-1-i1ma (UI).
      Check: lab check 0/0 (parent re-ran); 23 shots incl. CDP hover, hold,
      drag+save, moon and EQ button clicks; parent viewed drag+save and the
      timer row. Not seen: live motion, light theme, Cover curve, 280/480px,
      reduced motion, Space/Enter hold. Needs the real core: EQ bypass,
      headroom pre-gain, custom presets, fade-out, End of the queue. Commit:
      none yet.
- [x] T30 (S28) Sleep timer as a fixed Queue footer (choices open upward,
      list fades out above it, "Stops after this track / the queue"); EQ
      Simple (Bass / Voice / Treble over `SIMPLE_GROUPS` weights, read back
      by least squares) / Detailed (curve on fader tracks), `detailed` saved,
      `?eqDetailed=1`; `SoundSpectrum.svelte` rewritten as the EQ graph's
      spectrum; separate Spectrum section removed; order Equalizer, Tempo,
      Scope, Meters. Route: gentle-ai-worker mw24z8j9-2-ysu2 (fixed a proxied
      `$state` bug that blocked Simple drags). Check: lab check 0/0 (parent
      re-ran); 9 shots incl. CDP drag and upward choices; parent viewed Simple
      bass and the open choices. Not seen: light, reduced motion, 280/480px,
      Cover, Simple keys driven, moon/EQ button clicked. Commit: none yet.
- [x] T31 (S29 a-h) Library page: one-row toolbar (Play, Shuffle, Filter
      library with Ctrl+F and `/`, Tags, Sort, View), title folding on scroll
      with a compact label, icon-only pills under 720px; Sort menu (Sort by +
      Order words) and View menu (Flat / By artist / By album, grouping the
      filtered list, apology line gone); tags popover after the user's
      reference (Any/All/Exact + meaning, search, Untagged, include, leave
      out by right-click / minus button / `-`, create on Enter) whose Manage
      mode is the tag manager (inline rename with errors, swatches + Auto,
      delete with Undo); active filters strip; row tags (Dot/Tinted switch,
      two then +N); sorted value on rows; totals in days past 48 h; A-Z
      letter rail; lab section "Library" (`?lib*=` params in
      `library/library.svelte.ts`). Data: `design/src/data/tags.svelte.ts`.
      Route: parent inline (data, state, ChoiceMenu, TagsPopover, TagChip,
      REPLICATION "Library page"), then gentle-ai-worker mw2dwr5k-1-34mp
      (header, view, strip, rows, rail, lab section; fixed the URL sort
      direction) after mw26w5tx-1-7p60 failed before any edit. Parent fix:
      rows painted over the head's popovers (the head's container query is a
      stacking context), head lifted with z-index 2. Check: lab check 0/0
      (parent re-ran); 8 worker shots + 1 parent re-shot, parent viewed
      default, tags open, manage (before/after fix), album + rail; all
      deleted by name (incl. two strays `design/.lab-shots$1.png`,
      `$name.png`). Not seen: hover, rail drag, keyboard paths, collapse in
      motion, light theme, Tinted, empty state, 560-720px. Needs the core
      before the app: grouped query with filters, exclude / Untagged / Exact
      in search. Commit: none yet.
- [x] T32 (S30 a-c) `titleMode` scroll (default: title inside the scroller,
      toolbar + filters strip sticky, opaque, z 3; compact label by
      IntersectionObserver, opacity/translate only; group headings and rail
      jumps under the pinned height) / fold (T31's, its 16px folded offset
      fixed) / fixed; `?libTitle=`. Alignment: head top padding 24 -> 12px,
      title cap centre 87.6 and pinned toolbar centre 88.0 vs the panel tab
      row 88 (rightPanelTop=0); a raised panel (custom title bar) shares no
      line. View menu "Show in rows" (Tags, Sort detail; checkbox items keep
      the menu open; `?libRowTags=`, `?libRowDetail=`). Lab "Title" segmented.
      Route: gentle-ai-worker mw2ezwey-2-9o7g; parent made group headings
      opaque (row ghosts under the pinned bar). Check: lab check 0/0 (parent
      re-ran); 9 shots + CDP measures, parent viewed artist settled, panel
      top0, view menu; all deleted by name with the worker's helper files and
      `edge-t32/`. Worker left `/tmp/lv_head`, `/tmp/lv_tail` (outside the
      project, not deleted). Not seen: scrolling in motion, Mica/Acrylic
      (opaque pinned bar may read as a slab), hover, light, reduced motion,
      560-720px, rail drag, popovers in scroll mode. Open: in scroll mode the
      rail starts where the head ends at rest. Commit: none yet.
- [x] T33 (S30 a, b round two, L38) Scroll mode: compact label, its
      observers, the field squeeze and the Play/Shuffle slide removed (fold
      keeps its label); also `scrollbar-gutter: stable` (a short filtered
      list dropped the scrollbar and slid the right group 10px) and a fixed
      width Sort word (Artist / Best match). CDP: toolbar children's x, w, h
      identical at scrollTop 0, 900 and filtered. Raised panel (custom title
      bar + reach top + region frame, by setting only): title cap centre
      76.6 vs Up next 76.8, pinned toolbar 80 (+3.2, a 36px pill cannot sit
      higher); under the title bar unchanged at 88; open and closed panel
      give the same numbers. Route: gentle-ai-worker mw2ftp00-3-obml. Check:
      lab check 0/0 (parent re-ran); parent viewed custom open, custom
      scrolled, filtered; all 10 files and `t33-edge-profile/` deleted by
      name. Not seen: motion, light, Mica/Acrylic, fold/fixed raised,
      560-720px, card, floating. Note: 14.8px / 3px are tied to the Queue
      tab's first row. Commit: none yet.
- [x] T34 (S31 a, b) Stage "Title bar size" Standard 36 / Tall 48 (custom
      style; `?titlebarSize=`; drag strip, caption buttons and
      `--lab-titlebar-height` follow it). Library "Toolbar" In content / In
      title bar (`?libToolbar=`): `library/titlebar-slot.svelte.ts` holds the
      strip LibraryHeader registers and DesktopApp draws after the sidebar
      button (fixed 14px "Library" label, field 240px, Tags, Sort, View; pills
      30px Standard / 36px Tall); content keeps title, meta, Play/Shuffle
      scrolling away, ActiveFilters pinned under the bar; back to the content
      under 500px of room or without the custom style. CDP: strip x/width
      identical with the panel open and closed (both sizes); drag from gaps
      and the label moves the window, field and pills do not. Route:
      gentle-ai-worker mw2gkr6u-4-8kdv (partial, L42) + mw2oqfip-1-dm6m
      (field width fix, "none" style drag height). Check: lab check 0/0
      (parent re-ran); parent viewed raised Standard, raised Tall, scrolled;
      all files and `t34-edge-profile/` deleted by name. Not seen: Ctrl+F /
      `/` from the strip, double-click maximize, light, Mica/Acrylic, Card,
      icon-only strip 500-620px. Open: "Library" shows twice at rest (bar
      label and big title). Commit: none yet.
- [x] T35 (S32 a-e) "Docks in title bar": the library view reaches up by
      the bar (title block padded by bar + head top, so rest = In content
      pixel for pixel); the T33 pinned head becomes an opaque 48px sticky
      band (`.pinned.docked`, 6px around 36px pills, filters strip inside)
      that docks into the bar row; T34 strip copy and label removed
      (`titlebar-slot.svelte.ts` kept, unused, marked retired); right end
      `toolbarEnd` by settings. CDP: toolbar x/width identical at rest,
      mid-scroll and docked (Tall and Standard; docked centre y 24), and
      with the panel open/closed; filter focus and an open Tags popover
      survive the handoff; drag from a docked gap moves the window, a pill
      does not. Route: gentle-ai-worker mw2piltt-2-5yfu (it created and
      removed an empty stray `titlebar-slot.svelte.ts.new`). Check: lab
      check 0/0 (parent re-ran); parent viewed mid-scroll, docked, panel
      closed docked; all files and `t35-edge-profile/` deleted by name.
      Open: a raised-by-settings closed panel leaves ~350px of empty bar
      right of the docked toolbar; Mica/Acrylic may show rows through the
      band; a short filtered list cannot dock fully. Not seen: motion,
      light, Card/floating, 560-720px, Ctrl+F docked, rail drag. Commit:
      none yet.
- [x] T36 (S33 a, b) `toolbarSize` 36 / 32 (default 32, `?libSize=`) and
      `corners` Pill 999 / Soft 10 / Rounded 6px (default Soft,
      `?libCorners=`) as CSS variables on the library root (`--lib-control`,
      `--lib-radius`, `--lib-pad*`), read by Play, Shuffle, the field, Tags,
      Sort, View, Clear filters (ChoiceMenu / TagsPopover fall back to 36px
      pills elsewhere); tag chips unchanged. At rest the row keeps 36px
      (32px controls centred, so title and first row do not move); docked
      band padding (48 - size) / 2 = 8px at 32. CDP: x/width/height
      identical at rest, docked and while typing; docked centre y 24.
      Route: gentle-ai-worker mw2qcm2v-3-ykh4. Check: lab check 0/0
      (parent re-ran); parent viewed 32 Soft rest and the 2x docked band;
      all files and `t36-edge-profile/` deleted by name. Not seen: hover /
      focus, open menus at 32, light, Standard bar, Fold/Fixed at 32,
      labels at 32 above 720px. Commit: none yet.
- [x] T37 (S34 a-e) Size 28 (default; docked air 10px, edges = panel tabs
      36-64 measured); Style Outline / Filled (default Filled: no borders,
      foreground 8% / 12% hover / 16% open, Play foreground 85% with an
      outline play icon); Corners Rounded 8px (default; Soft 10, Pill kept);
      Labels Full / Compact (Tags, View icon only); Filter Field / Button
      (search button, field anchored at its right edge widening leftwards to
      min(240, free space), Ctrl+F / `/` / Esc); Docked name
      (`library/DockedName.svelte`, name + meta, opacity only, once the meta
      line leaves view, hidden while filtering open or under 72px). CDP:
      nothing moves at rest vs docked, nor when the filter opens; Esc
      refocuses the button. Route: gentle-ai-worker mw2rfr44-4-7bvi; parent
      replaced the Filled field's 3px focus ring with the fill + 1px inset
      line. Check: lab check 0/0 (parent re-ran); parent viewed rest,
      docked, filter typed, 2x band, re-shot; all files and
      `t37-edge-profile/` deleted by name. Not seen: hover / pressed, motion,
      the Filled focus line itself, Standard bar, Fold/Fixed, Mica/Acrylic,
      Shuffle label at 28. Open: Soft (10) vs Rounded (8) may be redundant.
      Commit: none yet.
- [x] T38 (S35 a-g) Shared: `library/PageFrame.svelte` (root, look
      variables, scroller), `library/PageHeader.svelte` (title block,
      docking band, Play/Shuffle, search button, docked name),
      `library/tag-filter.svelte.ts` (one TagFilter per page), DockedName
      with a cover, ChoiceMenu action groups, `pageLook`, `sortTracks` /
      `compareTracks`. Playlist page in `playlist/` (PlaylistView,
      PlaylistHeader, AddPicker, RowMenu, NoticeStrip, page store, lab
      section "Playlist page" with Header tint, `?plTint=`, `?plEmpty=1`):
      176px cover, kind label, inline rename, meta, Add songs picker,
      automatic artist chips, imported source + fake Sync, ⋯ menu (Rename,
      Change cover with Undo, Pin/Unpin, Export notice, Delete with Undo),
      Custom order with numbers -> grip on hover, pointer drag with drop
      line and autoscroll, Alt+Up/Down, sort hint "Switch to Custom order",
      row ⋯ Remove with Undo, empty state; docks like the library with a
      20px cover in the docked name. Library regression: title, first row,
      toolbar children identical to `t38-library-before.txt` at rest and
      docked (that file was taken mid-extraction, L55). Route:
      gentle-ai-worker mw2ss8cq-5-j2ns (limit, L55), mw2zf4vh-1-wem2
      (closed terminal, L56), mw30c16f-1-7myo (finished, checkpoint 5).
      Check: lab check 0/0 (parent re-ran); parent viewed playlist rest,
      docked, row hover, automatic; all files and `t38-edge-profile/`
      deleted by name. Edits live on the page only (sidebar keeps the seed
      data). Not seen: drag after the last fix, Alt+Up/Down, Escape in a
      drag, deleted state, Fold/Fixed, Standard bar, light, narrow.
      Commit: none yet.
- [ ] T39 (S36 a-g) Playlist backdrop (Off / Colour / Blurred cover),
      fade into list, contrast, docked band colour, cover size, description,
      generated artwork covers. Route: gentle-ai-worker. Commit: none yet.
- [x] T40 (S37 a-d) Backdrop Off / Tint (rebuilt from T38's description:
      blurred cover at 22% behind the header only, since playlist/ was never
      committed) / Colour / Blurred cover; Fade Header / Partway / Reference
      1 (default: scrolls with the page, band 70% with the picture through,
      recovers behind the first rows, masked out at toolbar + Reach, last
      160px) / Whole list (T39a's path, unchanged); slider Reach into list
      120-720 (default 320), `?plBackdrop=`, `?plFade=ref1`, `?plReach=`.
      Docked band draws its own clipped copy of the backdrop under a dark
      layer (55% blur, 40% colour, 30% tint) on an opaque base, every fade
      but Whole list. Contrast: 0 under 4.5:1 across 3 backdrops x 5 fades
      x 9 playlists x 3 tops. Route: gentle-ai-worker mw3thl4g-1-qktm
      (T39b mw3kjm34-2-fmbs cancelled first, L65). Check: lab check 0/0
      (parent re-ran); parent viewed Reference 1 at rest, 300 and 900; all
      files and `t40-edge-profile/` deleted by name. Not seen: the lab
      slider rendered, Fold/Fixed, Gradient covers in contrast, light.
      Commit: none yet.
- [x] T41 (S38 a-f) `playlists/` (PlaylistsView, PlaylistsHeader,
      PlaylistCard, PlaylistListRow, CoverPlay, NameField,
      playlists-index.svelte.ts; `?plsView/plsSort/plsKind/plsQuery/plsNew/
      plsEmpty`): header on PageHeader (New playlist ▾ with fake Import,
      Search, Kind, Sort, View Grid/List), grid of ~176px auto-fill cards
      (hover Play on the cover, ⋯ Rename / Pin / Delete with Undo, pin mark,
      playing bars), list rows, inline New playlist, arrow keys / Enter /
      Space, empty and no-match states; renames, deletes, covers and
      created playlists shared with playlist-page.svelte.ts; DesktopApp
      mounts it with docking. New playlist at the library Play's exact x/y
      at rest and docked (CDP) via an interim scoped-CSS hide of PageHeader's
      Play/Shuffle (approved, T42 replaces it). Sidebar does not reflect
      renames, deletes or new playlists (reads data/playlists.ts). Route:
      gentle-ai-worker mw3us43w-2-a9tx. Check: lab check 0/0 (parent
      re-ran); parent viewed grid, card hover, list; all files and
      `t41-edge-profile/` deleted by name. Not seen: Fold/Fixed, Standard
      bar, light, Import menu, empty state. Commit: none yet.
- [ ] T42 Give PageHeader an actions slot (default Play + Shuffle) and move
      the index's "New playlist ▾" into it, removing T41's CSS workaround;
      library and playlist pages pixel-identical. Commit: none yet.
- [x] T43 (S39 a-d) Sidebar: Settings Foot / List (`?sidebarSettings=`,
      foot row with highlight, rail gear with "Settings · Ctrl+," tooltip,
      Ctrl+, in every mode), Cache Near full / Always (`?sidebarCache=`,
      `?cacheUsed=`, slider; >= 90% shows "Cache almost full · 9.6 of 10 GB"
      in the destructive colour, a red dot in the rail), History in sidebar
      Off / On (`?sidebarHistory=`). Panel: Recently played is the full
      library-wide history (data/history.svelte.ts, day groups, search, YT /
      SC marks, Save to library, Clear history + Undo, no cap, no See all,
      `?historyQuery=`); streamed rows do not play in the lab. Route:
      gentle-ai-worker mw446ro5-1-putn (sidebar code, died, L73),
      mw4506nh-1-olk2 (failed at start, no edits), mw4506ns-2-ul80 (history,
      L74), mw45ssej-3-anlg (sidebar verified, no source edits). Check: lab
      check 0/0 (parent re-ran); parent viewed history, a streamed row's
      menu, cache near full, rail gear tooltip; all files deleted by name.
      Not seen: light, keyboard focus order, Split control with the foot.
      Open: onSeeAllHistory still passed by RightPanel/DesktopApp (unused).
      Commit: none yet.
- [x] T44 (S40 a-j) `data/catalogue.ts` (fake YT Music / YouTube /
      SoundCloud catalogue, overlaps, previews, live, ~120 YT Music songs
      matching library songs, 400 ms, `?searchError=1`, `?searchSlow=`) and
      `search/` (search.svelte.ts: 450 ms debounce, newest request wins,
      cache per source + kind + query, source remembered, query kept on
      switch, scroll kept for Back, recents, Played from search;
      SearchHeader: 36px field focused on open, YT Music · YouTube ·
      SoundCloud segmented, Songs · Playlists · Artists chips with YT Music's
      disabled + tooltip, error line + Retry, Ctrl+F / `/`; SearchRow:
      source mark, views / plays, 30s preview, Live, hover + -> ✓, ⋯;
      CollectionRow; ResultHeader: opened playlist / artist page with Play,
      Shuffle, Save to library + Undo; SearchView: start view, Try buttons,
      dimmed results while searching, Back by link / Alt+Left / mouse back);
      DesktopApp mounts it with docking. Streamed results show a lab notice
      instead of playing. Hides PageHeader's Play/Shuffle with scoped CSS
      like the Playlists index (T42). Route: gentle-ai-worker
      mw46chp4-4-d6ur. Check: lab check 0/0 (parent re-ran); parent viewed
      start, YT Music songs, opened playlist; all files and `t44/` deleted by
      name. Not seen: Fold/Fixed, Standard bar, light, narrow, keyboard
      order. Open: half-typed queries that pause past 450 ms land in Recent
      searches. Commit: none yet.
- [x] T45 (S41 a-g) Title bar group: Always / Dynamic, Toolbar In the bar
      / Under the bar, height slider 36-72 with growth, Right panel In the
      bar / Card below; style, Size, Library Toolbar, panel Frame and
      Reaches title bar switches removed. Commit: none yet.
      - T45a (S41a, e) done by the parent, check 0/0: custom bar only;
        `chrome.ts` TITLEBAR_RANGE 36-72, EXTRA_CONTROLS_HEIGHT 28,
        WINDOW_RADIUS 8; `desktop.prefs.titlebarHeight` (`?titlebarHeight=`);
        `stages/desktop/titlebar.svelte.ts` (`titlebar.floor` set by the
        screen, `titlebar.height` = max(user, floor) capped at 72,
        `titlebar.grown`); Window takes `titlebarHeight`; stage Dock and
        TrafficLights removed (in 20c5a30).
      - T45b (S41b, c, f) pages. Design: the page ALWAYS reaches up under
        the bar (PageFrame `reach` = bar height) in all four states. A bar
        backdrop sticky at top 0, bar tall (window surface + bottom
        hairline), shown always (Always) or only once scrolled (Dynamic,
        fades in). Toolbar sticky at top 0 (In the bar; DesktopApp sets
        `titlebar.floor` = toolbar size + 2 x 10px air so the band fills
        the bar exactly, band padding = (bar - size) / 2) or at top = bar
        (Under the bar; floor 0, Title modes scroll / fold / fixed still
        apply). Same on Library, Playlist, Playlists index, Search.
        `ToolbarPlace` and `?libToolbar=` replaced by `barPresence`
        always|dynamic (`?barPresence=`) and `toolbarOnScroll` bar|below
        (`?toolbarOnScroll=`). Defaults: Always, In the bar, 36.
      - T45c (S41d) right panel `place` bar|card (`?rightPanelPlace=`),
        replacing Frame and Reaches title bar: bar = today's region
        reaching the bar row, card = today's card under the bar; floating
        stays a card. One "Title bar" lab section (DesktopApp) holds the
        height slider (shows when the toolbar grew it), Title bar,
        Toolbar on scroll and Right panel.
      - T45b/c route: gentle-ai-worker mw5dfr5f-3-9mt7 (two checkpoints,
        each check 0/0). Bar backdrop (`bar-shade`) lives in PageHeader,
        not PageFrame: the playlist page's isolated `.content` would paint
        a frame-level sticky over its band. PageFrame owns `scrolled` and
        a `gutter-cap`. Check: lab check 0/0 (parent re-ran); parent viewed
        Always + In the bar scrolled (bar grown 36 -> 48), Always + Under
        scrolled, Dynamic at rest, panel In the bar and Card below, lab
        section; all shots, shot.sh and the Edge profile deleted by name.
        Not seen: the fade itself, light, Mica/Acrylic, narrow, floating
        panel, Playlists index, live toggling, keyboard order. Past a 68px
        bar In the bar, the rest gap above the toolbar grows a few px
        (setting-driven). Old saved `toolbarPlace` / `frame` / `reachTop`
        are ignored. Commit: 759d7c2. Independent verification: unavailable
        (L86); open.
- [x] T46 (S42 a-d, L86) Title bar refinements: Dynamic backdrop on the
      toolbar's stuck state; Under air + "Bar tone" slider; Always title
      24px below the bar; Under + Card toolbar aligned with the card's
      tabs; confirm/fix the gutter-cap over the playlist band and stale
      comments. Route: gentle-ai-worker mw5f4s8n-5-iun6. Stuck state: a
      1px IntersectionObserver probe in PageHeader, told to PageFrame via
      a `pageFrame()` context. Measured (CDP, 1440x900): Dynamic shade 0
      6px short of docking, 1 docked/pinned on all four pages (Fold: once
      folded; Fixed: never); Under air 16px over 28px controls; Always
      title 24px below the bar on every page; Under + Card toolbar centre
      66 = card tab centre 66, unchanged across live panel open/close;
      Under + panel In the bar not aligned with "Up next" (14px apart,
      aligning would cram the toolbar against the hairline), same 16px
      air instead. L86 gutter-cap defect confirmed (grey 10x48 strip) and
      fixed. Check: lab check 0/0 (parent re-ran); parent viewed Card
      below with Queue open and Dynamic 6px short; all shots, cdp.ts,
      JSON and Edge profile deleted by name. No verifier (L88). Not seen:
      light, Mica/Acrylic, narrow, floating panel, the fade. Bar tone
      applied to the title bar backdrop: corrected by T47 (L89).
      Commit: c675e71.
- [x] T47 (S43 a-c) Toolbar tone on the pinned Under band only; Toolbar
      backdrop Neutral / Hint / Backdrop with the cover glow and its two
      sliders. Route: gentle-ai-worker mw5np08e-1-nn20 (killed by a
      terminal crash after its edits, check 0/0), continued by
      mw5p01qb-1-do2k: the glow used the Colour backdrop's
      readability-capped colour (at most +7/255, invisible), now
      `tones.light` (dominant colour lifted to OKLCH L >= 0.72,
      `covers.svelte.ts` LIGHT_FLOOR). Measured (CDP, 1440x900, sRGB):
      In the bar band 5,5,5 at tone 0 and 8; Under band 5 / 12 / 25 at
      tone 0 / 3 / 8; bar row 5,5,5 always; Neutral shows no playlist
      colour; Backdrop = c675e71; glow centre = cover centre in every
      Hint state; brightest glow pixel 11,10,5 / 16,13,5 / 22,18,5 at
      strength 6 / 10 / 16; no glow before the cover (name fades in at
      18ms, glow ~59ms, both 1 at ~209ms); no layout change across 31
      states. Under the bar Hint = Neutral (no docked cover there).
      Check: lab check 0/0 (parent re-ran); parent viewed Hint at 10 and
      16 (barely visible even at 16); t47 and t47b files deleted by
      name. No verifier (L88). Not seen: light, Mica, Tint backdrop,
      Gradient covers, narrow, live switching. Commit: 863962b; range
      widened in db199e2 (L94).
- [x] T48 (S44 a-b) Glow source Cover / Name and Second spot Off / Play /
      Tools with its own strength. Route: gentle-ai-worker mw5pmhvi-2-dn5y
      (killed by a terminal crash after its edits, check 0/0), checked by
      continuation mw5pttrl-1-ahrs (no source changes). Second colour
      `light2` in covers.svelte.ts: the strongest hue group >= 60 deg from
      the dominant with >= 15% of its weight, lifted like `light`, else
      the main colour; Gradient covers use their second stop. Measured
      (CDP, 1440x900, docked): Name oval centre 538.9 = name block centre,
      rx = half block + reach, follows a resize (1000 wide: 479.7 =
      479.7); Cover = S43c; Play spot 304.2 = Play centre; Tools spot
      963.5 = group centre; nothing shows before the docked name. Check:
      lab check 0/0 (parent re-ran); parent viewed the Play spot shot;
      t48 and t48b files deleted by name. No verifier (L88). Not seen:
      light, Mica, Tint, Gradient covers, live switching; layout parity
      with db199e2 checked by measurement only. Commit: f442523.
- [x] T49 (S45 a-f) Adaptive colour: store + lab section (level,
      intensity, per-element toggles, transition), colour from the playing
      cover, Layer 1 accents and Layer 2 ambient wired. Route:
      gentle-ai-worker mw5qj53s-2-uwed (killed by a terminal crash while
      bisecting a suspected page hang; it had commented out the
      `CSS.registerProperty` calls), continued by mw5r170c-1-q4b1: calls
      restored, no hang reproduced (Off, Ambient + Sound, Ambient +
      Lyrics, 8s each), `?adaptiveGrey=1` test toggle added (lab covers
      all have chroma 0.16, so the grey rule never triggers on its own),
      RightPanelLabSection hint, REPLICATION.md "Adaptive colour".
      Files: `screens/desktop/adaptive.svelte.ts`, `AdaptiveLabSection`,
      seek / volume via ScrubBar `fill`, PlayerWaveform `accent`,
      PlayingBars `accent`, RhythmBars, Lyrics Spotlight (adaptive at
      14%), Sound `--sound-on` + canvas palette, player bar wash, panel
      tint. Measured (CDP): seek green -> purple on song change; wash
      6% fades out by ~420px; panel tint 5% -> 2.5%; Play, body text and
      window background identical across Off / Accents / Ambient;
      crossfade ~280-950ms at 700; playlist backdrop pixels identical
      Off vs Accents; Intensity 50 halfway to white; per-place toggles
      and saving work. Existing Sound colour, panel tint and lyrics
      background options kept (L65). Check: lab check 0/0 (parent
      re-ran); parent viewed Ambient + Sound and the after-change Lyrics
      shot; t49 and t49b files deleted by name; orphan headless Edge
      (t49 profile) stopped. No verifier (L88). Open: a grey cover gives
      a solid white seek, unlike Off (55% foreground); seek / volume
      trail the crossfade by ~150ms; canvases switch instantly. Not
      seen: light theme, reduced motion, Edge / Waveform seek, live lab
      switching. Commit: da6be4b.
- [x] T49b (S45b, L100) Wire the EQ spectrum (SoundSpectrum) and the
      player bar rhythm (RhythmBackdrop) to adaptive colour; make the
      colour visible in the rhythm bars when adaptive is on; measure the
      row PlayingBars icon colour. Route: gentle-ai-worker mw5riqf6-2-k966
      (stopped by the provider quota after its edits and measurements;
      the parent read its JSON results and shot, no relaunch). Built:
      `adaptive.backdropGain` (1 + intensity/100 with a colour, else 1),
      SoundSpectrum, RhythmBackdrop and RhythmBars paint `--adaptive` at
      gain x alpha under the Playing bars / Sound toggles. Measured:
      Off identical to before (spectrum white a76, player rhythm a23,
      row rhythm a15); Accents spectrum (147,153,255) a153, player
      rhythm (144,155,255) a46, row rhythm (148,148,255) a31 (screen
      34,34,47 vs 26,26,32 before); row icon bars = --adaptive (screen
      146,153,255), white with Off. Check: lab check 0/0 (parent ran);
      parent viewed Accents + Sound; t49c files deleted by name; no
      orphan Edge. No verifier (L88). Commit: see L101.
- [ ] T5 (S6) Rail keeps Show/Sort from expanded mode. Deferred (`odd/later.md`).
- [ ] T6 (S5) Bring the sidebar to the app. Not decided. Needs a pinned field in
      the core's `Playlist` (`src-tauri/core/src/playlists.rs`): stored data,
      high risk (item 1).
- [ ] T7 Commits. The user decides; suggested slices: (a) app title bar T1+T2,
      (b) lab sidebar T3, (c) lab right panel T4 + T8-T10.

## Log

- L1 User's original request: "hey, i want to redesign the entire UI of the app
  and maintain a excellent UX for the user. For my app. I need your help for
  this and act as a professional designer and senior for guide me too."
- L2 Canvas designs written (untracked, keep for reference):
  `design/visual-identity/` (rejected full rebrand, S2), `design/window-controls/`
  (C chosen), `design/header-layout/` (B chosen). Their generators live in the
  gitignored `design/.lab-shots/gen-*.mjs`.
- L3 Platform advice for the GPUI migration (not built): macOS keeps native
  traffic lights; Windows draws its own glyphs but registers them with gpui-ce
  `WindowControlArea` Min/Max/Close so Snap Layouts work
  (`gpui_ce_windows/src/events.rs:976`); Linux reads `window_decorations()` and
  draws controls only for client-side decorations.
- L4 Lessons for this work:
  - The Tauri frontend cannot render in a browser (`src/lib/chrome.svelte.ts`
    calls `getCurrentWindow()` at import). Visual checks of app changes need
    `bun run tauri dev` by the user.
  - Never start a second lab dev server: the user's runs on :5180, and a failed
    start clears `design/node_modules/.vite/deps` (blank pages until restart).
  - Headless Edge `--user-data-dir`: under `design/.lab-shots/` for the lab, or
    `node_modules/.cache/` for the app; never in watched folders (Vite EBUSY crash).
  - Workers cannot `rm`; the parent deletes their leftovers in `design/.lab-shots/`.
  - Unrelated pre-existing changes, not part of this feature: `src-tauri/Cargo.toml`,
    `odd/tasks/fullscreen-player.md`.
- L5 T4 spec (as given to the failed worker), to relaunch as is:
  - New folder `design/src/screens/desktop/panel/`, mounted in `DesktopApp.svelte`
    between the main view and the right edge, below the title bar, above the
    player bar. One panel, tabs Queue / Lyrics / Details (role="tablist", arrow keys),
    close button.
    - Queue: now playing, then up next, from `design/src/data/player.svelte.ts`;
      rows with cover, title, artist, duration; static list is fine.
    - Lyrics: from `design/src/data/lyrics.ts`, reusing the fullscreen's
      active-line logic by import; active line kept in view; unsynced and
      instrumental handled simply.
    - Details: large cover, title, artist, album, year, fake format/plays/added.
  - Opening: the player bar's lyrics and queue buttons open their tab; the
    player bar's cover or title opens Details; a new `panel-right` title bar
    button shows/hides on the last tab; clicking the button of the open tab
    closes it; `aria-pressed` reflects the open tab; a keyboard shortcut
    (e.g. Ctrl+Alt+B).
  - Behaviour, lab "Right panel" section: Docked (takes width, animates),
    Floating (overlays the main view only, shadow, slide+fade, Escape closes,
    click outside does NOT close), Hybrid (default: docked while the main view
    keeps at least minMain px, otherwise floats; no flash on the switch).
    Controls: Behaviour, Open, Tab, "Min content width" 480-800 (default 600),
    read-only "currently docked/floating" line.
  - Resizable from its left edge, 280-480px, default 320, keyboard and
    double-click reset. Persist open, tab, behaviour, width, minMain.
  - URL params must not collide with the stage's `panel=0`: use
    `rightPanel=queue|lyrics|details|closed` and
    `rightPanelMode=docked|floating|hybrid`.
  - REPLICATION.md rows for the hybrid switch and the floating overlay.
  - Allowed edit surfaces: `design/src/screens/desktop/**`, `design/REPLICATION.md`.
  - Context in the app (read only): `src/components/queue-panel.svelte` (docked,
    19rem; comment at ~line 162 on why floating hid the list),
    `src/routes/+layout.svelte` (lyrics overlay the main view; details is a page).
- L6 Open question for the user, after T4: in Floating, should a click outside
  close the panel? Current spec says no (it is a companion).
- L7 T4 build decisions (2026-11-02):
  - The player bar cover no longer opens fullscreen: cover and title open
    Details (L5). Fullscreen stays on the right-hand button and the F key.
  - Hybrid counts the panel's width whether open or not, so opening never flips
    docked/floating mid-animation; a switch is instant (no close/reopen).
  - Floating is inset 8px with a 12px radius and a shadow; docked is flush with
    a left hairline.
  - Queue rows play on click; reorder/remove stay in the fullscreen queue.
  - Lyrics: a manual wheel scroll pauses the follow for 4 s; a click on a synced
    line seeks.
  - Ctrl+Alt+B (Cmd+Option+B) toggles the panel; ignored while fullscreen is open.
    Ctrl+B is unchanged.
  - Cleanup slip: deleting the T4 shots with `t4-*.png` also removed older,
    gitignored scratch shots in `design/.lab-shots/` (`t4-desktop.png`,
    `t4-phone-*.png`) from an earlier feature. Not recoverable; regenerable.
- L8 User (2026-11-02), verbatim: "Ok, now i have some questions for in terms UX
  for this right panel. The first question its the lyrics. Right now in the
  current app, the lyrics have two forms, the fullscreen mode, and the lyrics in
  the entire content. My question it is if the lyrics in the right panel shoould
  replace this view of the lyrics. Since to see lyrics in fullscreen for that
  exist the fullscreen mode, but we need to translate the current lyrics screen
  in that right panel capabilites. What you think in terms UX? Second, i have
  planning also putting the history or recently player there in the right
  panel, makes sense? This implies putting some tabs in that right panel, but
  can make it more pleaseant visual, like icons or somethings, seems off. Just
  responds my questions". After the answers (S8-S10): "ok, build them in the
  lab so i can test it".
- L9 User (2026-11-02), verbatim: "For now i can say, two thing. The background
  in the lyrics should use the cover but that filter similar to the original
  screen lyric. And second, the right panel looks better, but the UI in the
  right panel something looks off, the thin line. And i know its the design
  and UI in the app, the sidebar and header dont have a notorious lines. But
  im wondering myself if the right panel should make it more clear or make a
  exception. What your opinion in this?" First point built (T11); second
  answered as an opinion (recommendation: drop the hairline, docked panel as an
  inset rounded card on a slightly lifted surface, same frame as Floating), not
  built yet.
- L10 User (2026-11-02), verbatim: "i want to try it. Build it". Built as T12.
  Noted, not changed: the player bar keeps its own top hairline
  (`PlayerBar.svelte`, `border-t border-border/60`), now the only line left.
- L11 User (2026-11-02), verbatim: "Im going to be honest with you. The fact its
  looking like a card its awkward for me. And i dont know why. There's
  something off. You have some ideas?" Diagnosis given: a lighter rounded fill
  means "selected" in this app (sidebar item, playing row), so the card reads
  as a giant selected row; it is the only card in the window; its 8px insets
  align with nothing and leave the window lopsided. Proposal: a region (flush,
  full height, tone only). User: "I want to try it". Built as T13.
- L12 User (2026-11-02), verbatim: "Ok, its looking better. But now feels a
  little weird and rigid with the fact that the top its rectangle. Not just
  that, the color in the lyrics its looking very good. But i feel when changing
  the queue panel and changing the color not match. Or maybe are the tabs the
  problem, here i need your judgment to be honest". Judgment: the hard inner
  corner (round only top-left), the tint switching on/off between tabs (keep a
  faint tint on all tabs), and the Queue tab's stacked pill rows (make the
  inner switch two words). User: "build them together so i can try it". Built
  as T14.
- L13 User (2026-11-02), verbatim: "the top-left its too smooth. I like much
  better the quieter queue switch. And your idea in colour every tab its very
  good. But, here maybe im being too irritant i know, i like the queue and the
  details panel matching with the rest of the app. Not a color changing every
  time, for lyrics makes sense, thats why i said to maybe the color not in the
  tab, or maybe make it more darker the colours in tthe other tabs. Also im
  considering making the right panel and the windows bar combining so feels
  more compacted if that makes sense." First points built as T15; the title
  bar merge answered as an opinion, not built.
- L14 User (2026-11-02), verbatim: "Yeah, build it". Built as T16.
- L15 User (2026-11-03), verbatim: "Okk, i want to maintain both for the moment.
  I like both, For the end, i want to config the lyrics dont use the color of
  the cover, in fact, design another thing that fit to the lyrics in the right
  panel. in terms UX, i want to try it, and maybe we can decide to make another
  settings in appareance for the user". Built as T17.
- L16 User (2026-11-03), verbatim: "Ok, im satisfied with this aproach. I think
  we need to think now about the player in the bottom. Especially in UX terms
  first, i have plan to make something similar to the player in the studio
  visualizer. The classical version, and the other version of the button
  controls are in the left and the slider just line like a flex. Also im
  thinking of resizing or make bigger the items, like a classical version in
  size, or compact or more bigger. I need to think this through. You can help
  me?" Answered (layout vs size; Inline's open question is where the track
  info goes; recommended the top-edge seek line; three sizes on one scale).
  Then: "For now id like to try this options so i can say how feels, i need
  you building". Built as T18 with both Inline variants.
- L17 User (2026-11-03), verbatim: "Ok, the edge the idea its not bad. Same for
  the inline. But i think the things its more off its not just the positioning
  of the cover, are the distribuition of the space and the icons. Feels
  something off. For example, im going provide you some examples and i need
  your insight in terms UX [...] This examples are not for copying exactly,
  its to take ideas that makes sense for our apps." References: a slim bar
  with outline icons, a dot under active repeat, transport + seek as one
  centred cluster, visible seek handle; and a bar grouping track actions and
  app buttons with a divider (its green play button rejected, S2). Then:
  "Yeah build both together. But the spacing and icons problems its not for
  the classic design right?"
- L18 User (2026-11-03), verbatim: "Ok, im not decided yet. But the ordering in
  the controls in inline version or others dont should be the pause button and
  then the next/previous button like the second reference or you think there's
  reason to not do it in the same way. Also the positioning of the lyrics,
  queue buttons and the volume slider". Then: "yeah build it so i can try it".
  Built as T20.
- L19 User (2026-11-03), verbatim: "Ok, its not looking bad. We can add another
  option to add, the slider transform it in the waveform with the minutes like
  in the studio". Built as T21 (monochrome, bar-sized; Edge excluded).
- L20 User (2026-11-03), verbatim: "Ok, its not looking bad. Im considering
  another idea, another visualizer but not in fullscreen. Considering put
  something at the rythm of the music so feel [...] maybe another visualizer
  in another places, or add in the right panel the visualizer like we have in
  the studio but more clean. The point of this a visualizer more cleaner but
  the user can feel the ryhtm of the music without the need to go fullscreen,
  you got me?" Then: "Yeah, but for the right panel your idea is right. But i
  was looking something similar like we have in the studio direction
  visualizer, theres a visualizer very good looking and kinda fit in a right
  panel, the bpm and beats and all that. Also there no other place in the ui
  app for a subtle visualizer? Like in the sidebar or in the content?"
- L22 T24's first worker (mw1ddhch-5-yuv5) failed with a provider error
  before writing anything (scope files' timestamps predate it, check 0/0);
  relaunched unchanged after the session limit reset.
- L21 User (2026-11-03), verbatim: "Ok, its looking good. The right panel sound
  tab should be adapted to a right panel, the direction studio its beatiful i
  recommend check out. And implement all that ideas so i can try it, and if a
  reproducing a song in the all songs the live bars should be there right?"
  Built as T23 and T24 (two parallel workers, disjoint files).
- L23 User (2026-11-03), verbatim: "Ok, i have some ideas, in the sound tab
  implement more things of the studio, like the meters, the scope, and i kinda
  realized that the sound tab can be collapsed in the details tab maybe? What
  you think? Now the little visualizer in the playlist, i kinda expected bars
  like in the player bar". (a) and (b) built as T25; (c) answered with a
  recommendation (Details on top, a collapsible Sound section below, its
  open state remembered, no drawing while collapsed), not built yet.
- L24 User (2026-11-03), verbatim: "yeah, i want both. Also dont delete the
  left/right meters, unless it dont make sense in your opinion keeping both".
  The T25 worker was told to keep SoundLevels.svelte; the switches are T26.
- L25 User (2026-11-04), verbatim: "Ok, i like how is looking now. I need to
  adreess some things first. The visualizer in the header, quit it. Its
  inconsistent, but can we put it the current selected song in the content.
  And in the sidebar, quit too the little visualizer, but put another
  visualizer like in the player but for the sidebar". Read "selected song" as
  the playing row (the highlighted one in the list). Built as T27.
- L26 User (2026-11-04), verbatim: "Ok, its looking good. But in the sidebar i
  actually mean on the hover of the current, whether the playlist or the
  library, a spectrum behind in hover, like in the list". "In hover" read two
  ways (only while hovered / always on that row): built as a lab switch, T28.
- L27 User (2026-11-04), verbatim: "Ok, now its much better. Now the
  equalizer. You notice in the settings we have a equalizer, now. The
  equalizer its a thing that the user might want to change constantly and its
  in relations for the song or music. So i think it makes sense in the right
  panel. Give me your insight in terms UX and if another config its worht it
  put it in the right panel. The question its how, we should we creae a icon
  in the player or just to make there like the details tab?" Then: "yeah,
  except for the output popover, the buttons in the player bar its for things
  frequents, the output popover its likely not very used overall. So having in
  another position or directly live in settings". Built as T29.
- L28 User (2026-11-04), verbatim: "a thing, the current settings for the
  equalizer and sleep timer and so on, its for a improvement too in UX and UI,
  and integrate correctly in the new refresh ui, i dont want a simple copy of
  the current one. If there's room for improvement, i would like to do that
  too". The running T29 worker was steered with S27(d).
- L29 T29's worker (mw1mbbn1-6-cnos) failed with a provider error after
  writing the data layer only (fake `equalizer` and `sleep` stores with the
  S27(d) additions, EQ in the fake feed, player fade hook,
  `focusEqualizer()` / `showingEqualizer` in right-panel state,
  `sound/SoundSwitch.svelte`); check 0/0. A continuation worker builds the UI
  on top of those files after the session limit reset.
- L30 User (2026-11-04), verbatim: "the sleep timer its in the bottom. Can be
  very hard reach it if the queue its large. Also, just to confirm. The
  equalizer in UX its better than the slider right? I mean, for a user
  non-musician can be confusing, theres way to combine slider and the
  equalizer. Also the sound tab needs reordering, the equalizer it is in the
  bottom and im wondering myself if the spectrum and equalizer its repetitive
  or make it better". Then: "yeah build all three, after this, write down so i
  can resume in another session". Built as T30.
- L31 T30 checked by the parent (check 0/0, shots viewed, scratch files
  deleted). Handoff "## Resume here" refreshed at the user's request ("write
  down so i can resume in another session").
- L32 User (2026-11-04), verbatim: "continue desktop-ui-refresh , but in this
  turn, i wanna improve the content if possible. Its the turn of the pages,
  first, the library page. Give me your insight if theres room for
  improvements, specially in terms UX and UI, for example, the tag manager i
  have in mind, the search bar positioning, etc." Answered with an insight
  (header height, search position and wording, grouping disabling controls,
  tags spread over three places, smaller wins); no files changed.
- L33 User (2026-11-04), verbatim: "with the tag manager i have in mind i mean
  for this design reference: [clipboard image], but like always, even this
  design i have in mind you should be improve and matching the design of the
  overall app, if you think its good in terms UX or you have another design in
  mind. But yeah, id like you build this fixes now". Recorded as S29, built as
  T31.
- L34 T31 checked by the parent (check 0/0, shots viewed, a stacking bug
  fixed: rows over the Tags popover). Scratch files deleted by exact name.
- L35 User (2026-11-04), verbatim: "Its looking good, Theres two details,
  maybe a option, like a visual thing, because showing the last yesterday
  song or the tags for visuals, you know? Also the header top, that
  animation, i dont what it is, if its the spacing, maybe its the button and
  the shuffle fixed, or maybe its the space its left when the header top its
  fixed in comparison with the right panel. There's a term UX for explain to
  me? Or maybe im overthinking?" Answered: the fold is an in-flow head that
  shrinks while scrolling, so the rows move twice (layout shift); the
  library's top and the panel's tab row do not share a line (alignment);
  row details are information density, proposed as View menu options.
- L36 User (2026-11-04), verbatim: "yeah build both so i can try it".
  Recorded as S30, built as T32.
- L37 T32 checked by the parent (check 0/0, shots viewed, headings made
  opaque). Scratch files deleted by exact name.
- L38 User (2026-11-04), verbatim: "Works better, but the top of the library
  not match when the right panel it is in the mode custom. Also another thing
  i notice, you mention the layout shift, but the filter panel its shrinked
  thats okay? Even worse when i scroll and using the filter bar changes
  again". Answered: the field squeeze is a layout shift too, toggled again
  when filtering brings the title back into view; fix by dropping the
  compact label; align to the raised panel's first row by setting. Built as
  T33.
- L39 T33 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name.
- L40 User (2026-11-04), verbatim: "Ok, its better, but i dont know if its me
  or its a UX term, i feel like when the right panel it in the title bar, the
  title library and the fixed should be in the header too. Even if the custom
  title bar lines up with "Up next" , there's still extra space which are not
  used. Unless that extra space its overthinking of me or you think could be
  filled with another thing in a way more creative". Answered: a unified
  title bar (dead space left of the raised tabs, two top lines); proposed the
  library toolbar in the title bar as a lab switch.
- L41 User (2026-11-04), verbatim: "Yeah, build it with a lab switch so i can
  try it. The other alternative its to make the tittle bar more bigger so the
  pills can stay 36px right?" Answered yes (WinUI tall title bar, 48px);
  both built as switches. Recorded as S31, built as T34.
- L42 T34's worker (mw2gkr6u-4-8kdv) failed on the session limit after
  partial edits (14:38-14:43): `titlebarSize` pref, URL and stage switch,
  `CUSTOM_TITLEBAR_HEIGHT` per size, `library/titlebar-slot.svelte.ts`,
  `toolbarPlace` state and lab switch, the strip snippet registered by
  LibraryHeader and drawn by DesktopApp; check 0/0. A continuation worker
  verifies and finishes on top of those files.
- L43 T34 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name.
- L44 User (2026-11-04), verbatim: "Well, being honest its looking bad. I
  dont like it. When i say the title in the in the title bar, have to feel
  its being part of the content too. I feel its breaking the layout this
  aproach. Then, before of the scrolling maintain the original design, thats
  when we scrolling and the title stay fixed and then there stay in the
  title bar. You understand me?" Then: "Build it, also the tall mode its
  looking very good, keep it. But before doing something, in terms UX, my
  idea is good or there's another thing i dont count". Answered: a docking
  header; unaccounted: one element not two copies (focus), Tall for a
  seamless handoff, drag gaps, and where a docked title gets its room.
- L45 User (2026-11-04), verbatim: "go for A, but there's other a option C,
  its change the design. The thing is is worth changing the design? in terms
  UX obviously, whats your call?" Answered: not for the Library (the sidebar
  already says Library); yes later for playlist/album/artist pages. Recorded
  as S32, built as T35.
- L46 T35 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name.
- L47 User (2026-11-04), verbatim: "Its perfect, but there's a problem. You
  notice too right? The spacing in the docker title bar simply not match.
  Looks off, maybe its the size of the icons and font. I have two ideas for
  the solution, changing the size of the desing, that means make the buttons
  more smaller, and things, we want avoid layout shifting, or make it the
  title bar bigger so the spacing can match. And with the spacing i mean that
  the button and text its too close to the edge, dont feel clean and feels
  claustrophobic, you have some ideas?" Answered: 6px of air vs ~10px for
  the bar's other items; recommended 32px controls at rest and docked.
- L48 User (2026-11-04), verbatim: "Yeah build it, also a suggestion,
  changing the rounded buttons around about the play buttons and shuffle and
  maybe the other buttons too, not too circle and less rounded. I feel would
  look better in that way". Recorded as S33, built as T36.
- L49 T36 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name.
- L50 User (2026-11-04), verbatim: "About the corners i mean by this
  reference: [clipboard image], also i admit its looking better. But i dont
  know why i feel the need change the size of the text and icons too to
  match of the size of the right panel. But the problem its the spacing
  between the axis y, are you sure its matching right? Also i have some
  ideas too, there's some icons to make space and room, and its smart, like
  the tag icon just only, the text its unnecesary since the icon, also the
  filter bar, change it for a obvious more icon and make just a button, when
  click then a transition in the bar to make a search, that works in terms
  UX? Also considering to add the library name too, without layout shifting
  obviously, but if we can make it a design this way, we can recycle when we
  go to the playlist. What you think in these ideas in terms UX?" Parent
  verified: centres match (24) but panel tabs are h-7 (28px) vs 32px
  controls, so edges differ by 2px; text 13px / icons 16px already equal.
- L51 User (2026-11-04), verbatim: "yeah, do that?". Recorded as S34,
  built as T37.
- L52 T37 checked by the parent (check 0/0, shots viewed, Filled focus ring
  lightened). Scratch files deleted by exact name.
- L53 User (2026-11-04), verbatim: "I prefer the other version in the play
  icon and color with the filled look, was just a reference for the radius.
  But now i can say, it looks perfect. I like this, we can move to the next
  page. The page for the playlist now, considering the design was doing, how
  is the aproach for the playlist page itself? in terms UX obviously". Parent
  restored Play (white primary, solid icon) in Filled (check 0/0, shot
  viewed); answered with a playlist page proposal.
- L54 User (2026-11-04), verbatim: "yeah, build it so we can try it and
  how's feels". Recorded as S35, built as T38.
- L55 T38's worker (mw2ss8cq-5-j2ns) failed on the session limit mid-way
  through step 1 (sharing): created `library/PageFrame.svelte`,
  `library/PageHeader.svelte`, `library/tag-filter.svelte.ts`; edited
  LibraryHeader, LibraryView, ActiveFilters, ChoiceMenu, DockedName,
  TagsPopover, library.svelte.ts (20:11-20:26); no `playlist/` yet; check
  0 errors, 2 warnings. Its library "before" measurement is in
  `design/.lab-shots/t38-library-before.txt`. A continuation worker
  verifies and finishes on top of those files.
- L56 User (2026-11-04), verbatim: "again, i close the terminal
  accidentally, resume again". The continuation worker (mw2zf4vh-1-wem2)
  died with the session after editing LibraryView, PageFrame and
  TagsPopover (23:26-23:27) and fixing the 2 warnings (check 0/0); still
  no `playlist/`. A second continuation verifies and finishes.
- L57 T38 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name.
- L58 User (2026-11-05), verbatim: "Ok, its looking good. I think i mostly
  satisfied, just the details of how its the tint doing it. I think its a
  good details more expanded in colors but maintain the contrast obviously.
  Similar a how spotify do his colors in playlist. And the expanded and how
  the tint, also playlist will have descriptions so would be nice added in
  the lab too. And im considering a different desing, like the size of the
  cover in the large, or instead of tint, the same thumbail cover but with a
  filter, here some references: [two clipboard images], what you think?"
  Answered: blurred-cover backdrop, Spotify colour, contrast cap, docked
  band colour, cover size, description, generated artwork; proposed
  reference 2's fade.
- L59 User (2026-11-05), verbatim: "yeah build it, but you stick to the
  reference 2 its a mistake, and personally i like more reference 1, i think
  you missed a setting in the lab so how much the color of the playlist fade
  into the list. Like reference 2 and reference, this covers spotify aproach
  and my reference so we can compare". Recorded as S36, built as T39.
- L60 T39's worker (mw31ks4p-2-myxw) died with the user's closed terminal:
  last code edit 00:59 (PlaylistBackdrop, PlaylistView, covers.svelte.ts;
  artwork.ts, playlists.ts, PageFrame, PageHeader earlier), contrast runs
  and shots until ~01:24; no report; check 0/0. User (2026-11-05),
  verbatim: "took too long to the worker, the terminal was gone because i
  close the terminal again accidentally, but i can see the changes, and i
  can say that the title bar applying color or backdrop of the cover dont
  work, simply dont work. Also in the fade into list in playlist page, you
  missed of reference two that opacity in the list too fade into and
  recovering opcacity."
- L61 User (2026-11-05), verbatim: "sry i mean reference 1". Read as
  reference 1's dip at the toolbar band and recovery behind the rows
  (S36b correction). Continuation worker mw3ibx6y-1-o5mg reproduces the
  title bar failure first, then finishes T39.
- L62 User (2026-11-05), verbatim: "close the terminal accidentaly,
  resume". Continuation mw3ibx6y-1-o5mg died with it after code edits
  08:19-08:22 (PlaylistBackdrop, PlaylistView, PlaylistHeader,
  PlaylistLabSection) and a contrast run ending 08:27; check 0/0. Parent
  read its samples: title bar fixed (bar over the column rgb(111,56,3) vs
  sidebar (5,5,5) at rest; docked band takes the darker backdrop colour);
  reference 1 profile not met (pl1 header L 0.0078 < band 0.0122, no dip,
  header near black; pl3 header 0.067, band 0.015, rows 0.0205: weak
  recovery). A third continuation starts from checkpoint 2.
- L63 User (2026-11-05), verbatim: "sorry, the terminal crasshed this time,
  resume please". Third worker mw3jby06-1-d8nb died with it after code
  edits 08:45-08:55 (PlaylistBackdrop, PlaylistHeader, PlaylistView,
  PlaylistLabSection, covers.svelte.ts, artwork.ts, PageFrame) and a
  contrast run at 08:59; check 0/0. Parent read its files: checkpoint 2
  mostly met (header > rows > band for pl1, pl3, pl4 at rest and scrolled;
  pl2 at rest has header 0.045 < rows 0.056); contrast FAILS in Blurred +
  Behind list (row titles ~3.8:1, artists ~2.9:1, chips ~2.7:1 over row
  backdrops near rgb(155,120,1)) and one Blurred + Partway band label
  (4.21:1, pl7 "Custom order"). Next: a short worker for the contrast
  fixes only (checkpoint 4), then one for checkpoints 3 and 5, so a crash
  loses less.
- L64 T39a (worker mw3k5nu3-1-z0i7, contrast only) checked by the parent:
  check 0/0; 0 FAIL in t39-contrast-artwork.txt (162 states; was 152
  FAIL); viewed pl1 and pl3 Behind list scrolled 600 (picture clearly
  behind the rows, band darker). Fix: the shade profile rides the scroll
  until the band docks (`lift`), rows level ROWS_KEEP 0.8, band dip 14px.
  Header > rows > band at rest for pl1-pl4 (pl2 margin slim, 1.2x).
  T39b (remaining S36 items, shots, library regression) launched.
- L65 User (2026-11-05), verbatim: "thats not the result i want, you
  misunderstood me, two things, here are your covering all the list, i
  never say that, just the way reference 1, with behind list and then the
  list its going normal. Also the title bar windows, i mean not using the
  filter when fixed, i mean by that, not work, also you just delete all
  other versions, i never say that i just wanted a comparison". Parent
  cancelled T39b (mw3kjm34-2-fmbs) before edits on these surfaces.
  Verified: the lab section has Backdrop Off/Colour/Blurred, Fade
  Header/Partway/Behind list; S36 had replaced T38's Header tint and T39a
  changed Behind list in place. Recorded as S37, built as T40. Then: "limit
  was hit, continue".
- L66 T40 checked by the parent (check 0/0, 0 contrast failures, shots
  viewed). Scratch files deleted by exact name. T39b's verification
  (cover size, description, sidebar artwork, library regression) still
  open.
- L67 User (2026-11-05), verbatim: "Ok, not bad. For now its fine. Now the
  playlist page displaying all the playlist. How's your idea in terms UX and
  acoplying for the design we are following?" Answered with a shelf
  proposal. T39b's verification stays open.
- L68 User (2026-11-05), verbatim: "start building now". Recorded as S38,
  built as T41.
- L69 T41 checked by the parent (check 0/0, shots viewed). Scratch files
  deleted by exact name. T42 added for the header slot cleanup.
- L70 User (2026-11-05), verbatim: "Looks fine, now i wanna ask you
  something, its about two things, the settings and history, especially in
  the sidebar, im consering if change his positioning, for the settings i
  have four spaces as ideas, the place where it is the cache, or in the
  player bar, or in the tittle window bar, or if should stay in the
  sidebar. And the other thing its the history, its really worth it have it
  sidebar when the history its like 50 songs or something, in the right
  panel the history its already covered, so i feel like its repetitive.
  However, i need you insight about these in terms UX, not write anything
  just responds me". Answered: Settings in the sidebar foot; history
  reachable from the panel, not the sidebar.
- L71 User (2026-11-05), verbatim: "id say in the foot just holds
  settings, cache its even rarely used and repetitive when we already have
  the settings, so its just replacing cache with a settings. And about the
  right panel, yeah, just when we click "se all", and then there in the
  right panel show the full history, "the recently played" should cover
  youtube/souncloud too, im thinking its better this way and more intuitive
  with "recently played" but i feel see all become repetive, whats your
  call?" Answered: foot = Settings (cache only near full); no See all, the
  panel's Recently played is the full history.
- L72 User (2026-11-05), verbatim: "yeah build it, but i want a toggle to
  put the settings in the footer sidebar or in the sidebar list for a
  comparison." Recorded as S39, built as T43.
- L73 User (2026-11-05), verbatim: "terminal crashed, please resume". T43's
  worker (mw446ro5-1-putn) died after sidebar edits (18:28: sidebar.svelte.ts
  with settingsPlace / cacheShow / cacheUsed / history state and URL params,
  AppSidebar, SidebarLabSection); history (data/history.svelte.ts,
  QueueTab) not started; no shots; check 0/0. Split into two short parallel
  workers with disjoint surfaces: T43a verifies and finishes the sidebar
  (S39 a-c), T43b builds the history (S39 d).
- L74 T43b (worker mw4506ns-2-ul80) checked by the parent: check 0/0;
  viewed history at rest and a streamed row's menu. Built:
  data/history.svelte.ts (120 fake plays over 10 days, ~1/5 streamed, live
  player.played on top, clear/undo, saveToLibrary), panel/queue/
  HistoryMenu.svelte, QueueTab's Recently played (day groups, sticky
  headings, search, YT/SC marks, Save to library, Clear history + Undo,
  no cap, no See all; `?historyQuery=`). Streamed rows do not play in the
  lab (the fake player holds library songs only; a notice says so).
  onSeeAllHistory still passed by RightPanel/DesktopApp, unused. Shots
  deleted by name. T43a (sidebar) failed at start on a provider error
  (no edits) and is relaunched.
- L75 T43 closed by the parent (check 0/0, shots viewed, scratch deleted by
  exact name).
- L76 User (2026-11-05), verbatim: "i want to move to the next page, and its
  the final one, the search page, when searching for online songs, need a
  improvement in terms UX and matching with the new look of the app. You can
  see the actual page today in production so we can see the flaw and the
  improvements". Parent read provider-search.svelte / .svelte.ts (not the
  running app): two stacked tab rows that change per source, source before
  song, opened collections replace the search with "Back to playlists",
  contradicting copy, old PageShell look, empty start. Proposed All
  sources + sections.
- L77 User (2026-11-05), verbatim: "no, the all sources dont work. As you
  say, the network are slower and its "noise", since all source sometimes
  repeats songs, the user change the source when wanna search for a song
  specifally in the source, if not found the song in a source, simply change
  the source. Thats why the top results or mergin artists, songs, playlist
  merge also dont work. Its noise for the user wants to search and the
  network request would be worse, what you think?" Agreed: one source, one
  kind, one request; switching fast instead.
- L78 User (2026-11-05), verbatim: "yea, so i can try it and how's feels".
  Recorded as S40, built as T44.
- L79 T44 checked by the parent (check 0/0, shots viewed, scratch deleted).
  Parent verified the worker's finding: the core gives SoundCloud all three
  search kinds; S40c corrected (the app's TS comment is stale).
- L80 User (2026-11-05), verbatim: "its done, write down all the necessary
  so i can resume in another session". Handoff "## Resume here" rewritten;
  open: T42, T39 leftovers, cleanups, user decisions (switch winners, app
  port, commits T7, T6).
- L81 User (2026-11-06), verbatim: "continue desktop-ui-refresh, but in
  this turn i wanna focus in concrete details, little to little. This is
  for tune and the final version to do the design in production.  First,
  the tittle bar window. You understand what i mean right? First, you
  probably know the title bar have two version, Standard or Size, but i
  suspect maybe i wanna more bigger even, so maybe a slider with the
  minimum trheeshold and then maximize the title bar. Second idea, the
  title bar can have the docked toolbar in the content or not  or have the
  icons on the right panel or not. This is configuration. Third, a
  configuration the toolbar when scrolling keep below of the title bar.
  But the title bar is existing, and final, show the title bar in content
  always, meaning if we enter to playlists or in all songs the title bar
  its showing, or adjust dynamic meaning theres not title bar in the
  content and when scrolling the toolbar positione in the tittle bar. I
  write this very disorganized, but first i need you if you understand me
  what you need to do". Parent restated it as height slider, two on/off
  dockings and three scroll modes, proposed one merged Toolbar placement.
- L82 User (2026-11-06), verbatim: "yeah i mean by that, and that setting
  overlap with other settings. I wanna rework it to decide if the right
  panel icons its acopled in the title bar or it just card and below of
  the title bar. Also, my idea it is the title bar height its adjust so
  when the toolbar becomes sticky and stay in the bar, its adjust. Also
  the always dont work, with always i mean the title bar always showing,
  even if the toolbar stay sticky under the bar or place it in the bar.
  With dynamic means the title bar become part of the content. So when i
  enter to all songs in rest, the bar its part of the content of the page,
  and when scrolling the toolbar stay sticky like today in the bar, or
  under the bar like i said. You undersandt me, you can explain me to plan
  now, with your merge idea?" Parent planned four settings: Always /
  Dynamic, Toolbar In the bar / Under the bar, height slider with growth,
  Right panel In the bar / Card below.
- L83 User (2026-11-06), verbatim: "yeah, before do a commit as refreshing
  the ui lab. And build all the steps in once so i can feel it, about the
  right panel in the bar / card below. I was imagining the current
  settings overlap like region or card. This settings should be replace
  the title bar custom, or window, or macos or nothing. You can see the
  majority of the settings just work when custom window its activated, but
  this setting overlap". Recorded as S41, built as T45.
- L84 Parent committed the lab on new branch `feature/desktop-ui-refresh`
  as 20c5a30 "feat(design): refresh the desktop UI lab" (design/ and this
  document only; `src/`, `src-tauri/Cargo.toml`, `odd/later.md` and
  `odd/tasks/fullscreen-player.md` left uncommitted). `bun run check` 0/0
  before the commit.
- L85 T45 built (T45a parent, T45b/c worker mw5dfr5f-3-9mt7 after a
  terminal crash killed the first explorer) and checked by the parent;
  committed as 759d7c2 "feat(design): one title bar group for the desktop
  lab". Next: the user tries the four settings and tunes details.
- L86 Risk: item 6 (visual lab, svelte-check only). Independent verifier
  gentle-ai-verify mw5dzxka-4-vl5w reported check 0/0 and, from the diff,
  one suspected defect (PageFrame `gutter-cap` paints the window surface
  over the playlist band's gutter copy when docked on a backdrop page)
  plus stale comments, then failed as unavailable before its verdict. Not
  retried. Its 46 shots, `t45v-cdp.ts` and Edge profile deleted by name.
  Needs the user's decision.
- L87 User (2026-11-06), verbatim: "I tested, i write some things i wanna
  change. First error, the bar in dynamic mode should be appear the bar
  only when the toolbar reach the top. There's no bar until the toolbar
  reach to be docked. For example, in a playlist, appear the bar before
  the toolbar can acoply in the bar. That should dont happen. Second, when
  the toolbar it is under the bar, the spacing looks off, and the color
  should be slightly different, third error, in always mode the spacin for
  the content looks off too. When i enter a playlist in always mode, the
  title of the content  its very close to the bar. And lastly, when under
  the bar, and the right panel its under too, the toolbar and the tabs
  should be aligned too, looks off." Recorded as S42, built as T46 (with
  L86's suspected gutter-cap defect and stale comments).
- L88 User (2026-11-06), verbatim: "also, dont run verify spent too much
  tokens, and i forget mention the spacing looks off under the bar, i mean
  when the toolbar its under the bar but the right panel tabs are still in
  the title bar." S42b clarified; sent to worker mw5f4s8n-5-iun6. User
  decision: no independent verifier for T46 (and T45 stays without one);
  the parent's check, measurements and shots plus the user's tryout are
  the acceptance.
- L89 User (2026-11-06), verbatim: "The limit was hit while working, but i
  tested the things and i can say it, first, the tone bar you misunderstood
  me, i mean the toolbar when it is under the bar only. And the other thing
  i wanna say and i wanna you answer me only in this,, its the backdrop when
  toolbar it is under the bar, also when its docked in the bar. When the
  toolbar its docked in the bar, the blurred cover dont work in the docked
  toolbar, colour either, and the tint, as you can say this filter it is
  for the playlist itself, but i feel something off with the toolbar,
  maybe dont add colour, and if added color should be subtle, like a
  detail". Parent proposed a neutral pinned/docked toolbar and a lab
  switch Toolbar backdrop Neutral / Hint / Backdrop.
- L90 User (2026-11-06), verbatim: "i want the hint as the faint wash, but
  i was thinking not in the entire toolbar, more like in certain areas like
  ilumination, like in a drawing and you paint the colour in a way that
  feels like a light, you underdanst me?" Parent proposed the light coming
  from the docked cover: a soft oval glow of the dominant colour behind
  it, fading out within ~200-300px, fading in with the cover.
- L91 User (2026-11-06), verbatim: "you idea is right, you can build the
  refinements". Recorded as S43, built as T47.
- L92 T46 committed by the parent before T47 as c675e71.
- L93 T47 committed by the parent after a second terminal crash (worker
  relaunched as a continuation). Open for the user's tryout: the glow is
  very faint even at strength 16.
- L94 User (2026-11-06), verbatim: "its looking good now, the glow its too
  subtle, make the slider much more larger". Parent widened Glow strength
  to 6-60% (default 24) in `playlist-page.svelte.ts` GLOW_STRENGTH; S43c
  updated. User keeps the no-verifier decision (L88). Commit db199e2.
- L95 User (2026-11-06), verbatim: "feels so right, i was thinking
  expands a little to the right the glow, i mean, not only the cover,
  expands too the title of the playlist and the count songs. And maybe add
  another spot of glow so i can test it". Recorded as S44, built as T48.
- L96 T48 committed by the parent after a third terminal crash (worker
  relaunched as a continuation); commit f442523.
- L97 User (2026-11-06), verbatim: "Ok, for now its looking good. I want
  to do another thing, this is a idea i have to a config in the app to
  adaptative theme or colours, which means the colors change depending of
  the cover of the current song playing. But we need to think what area or
  places the color should change, i need your UX experiencie to guide me
  here. I was thinking places like the player bar slider, volume, the
  spotlight in the lyrics, the eq equalizer and sounds, we should change
  the text or the background subtle of the app? Maybe that is some layers,
  maybe a config to adjust each layer, what your think?" Parent proposed
  Layer 1 accents, Layer 2 ambient, Layer 3 places to keep neutral, the
  rules, and app levels + lab toggles.
- L98 User (2026-11-06), verbatim: "yeah, build this, all the needs, but
  you can skip layer 3". Recorded as S45, built as T49.
- L99 T49 committed by the parent after a fourth terminal crash (worker
  relaunched as a continuation); commit da6be4b.
- L100 User (2026-11-06), verbatim: "the playing bars and the bars and the
  spectrum of the equalizer are left out, its still white. Why?" Parent
  found: SoundSpectrum.svelte always paints the foreground (not wired);
  player-bar/RhythmBackdrop.svelte not wired; RhythmBars wired but so
  faint the colour reads grey (28,25,32 on 20,20,21); the row's
  PlayingBars icon wired in code. Fixed as T49b (S45b scope).
- L101 T49b committed by the parent after the worker hit the provider
  quota (its edits and measurements were complete).
