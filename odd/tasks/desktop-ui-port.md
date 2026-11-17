# Feature: desktop-ui-port

Bring the desktop design approved in the lab (`design/`, feature
`desktop-ui-refresh`) into the production app (`src/`, `src-tauri/`).

**Status (2026-11-17): done.** Every planned phase and wave is built,
tried by the user ("i tried everything and works good", L34) and merged
to `main` by fast-forward (L35). What is left was deferred on purpose and
is listed in `odd/later.md`, section "Desktop UI port".

## Resume here (2026-11-17, for the next session)

**This feature is closed.** A new session picks up the deferred work:

1. Read `odd/later.md`, section "Desktop UI port": every deferred item,
   with where its context lives (T-numbers and L-numbers below).
2. Pick one item with the user; it becomes its own feature document under
   `odd/tasks/` (the port's rules below still apply to UI work).
3. Still valid from this document: `## Port rules`, the settings model
   (S3-S4), the user preferences and the working lessons in the original
   handoff below, and the habits that held for every core feature (S14):
   Rust tests first, one commit per feature, one read-only independent
   review per migration before its commit.

**Where things are:**
- Branch `main` holds the port and the lab (`design/`, frozen reference).
- Migrations added by the port: 0029 pins, 0030 descriptions, 0031 play
  history, 0032 EQ presets (`src-tauri/core/migrations/`).
- The playlist page's provisional look values: one file,
  `src/components/playlist/playlist-look.ts`.
- Checks: `bun run check` (0 errors, 3 old warnings), `cargo test` in
  `src-tauri/core` (836, one flaky timing test, see `odd/later.md`) and
  in `src-tauri` (25).

**User preferences learned in this port (keep them):**
- Settling what a phase holds is not a go-ahead: wait for "start" (L32).
- Something not decided is built as a provisional constant and written
  down as pending, never called a decision (L19).
- Decide each phase's settings with the user before building it (L3, S3).

## Original handoff (2026-11-07, history; its preferences still apply)

**Read in this order:**
1. This section.
2. `## Decisions needed`.
3. `odd/tasks/desktop-ui-port-switches.md`, the inventory of every lab
   switch.
4. The source design: `odd/tasks/desktop-ui-refresh.md`. Its `## Specs`
   S1-S45 hold the user's words; quote them, never paraphrase.

**Branch and commits:**
- Branch: `feature/desktop-ui-refresh`.
- The lab is committed through d8593a7.
- Nothing of this port is written yet.

**Uncommitted in the working tree:**
- App: `src/components/titlebar.svelte`, `window-controls.svelte`,
  `activity-button.svelte`, `theme-toggle.svelte`,
  `fullscreen/fullscreen-player.svelte`. That is +88/-67 lines: refresh
  T1-T2, the app title bar and the soft window glyphs, plus small
  touches.
- `src-tauri/Cargo.toml`: line endings only, no content change.
- `odd/tasks/fullscreen-player.md`: 3 lines.
- `odd/later.md`: untracked.

D2 decides what happens to these.

**The lab is the reference:**
- It runs on the user's own dev server, http://localhost:5180
  (`?stage=desktop&panel=0`). Never start or stop it.
- Every look choice is a lab switch with a `?param=`. Each store's header
  comment lists them.

**Same stack, so the port is mostly moving components:**
- The lab and the app are both Svelte 5 + Tailwind v4.
- The port replaces the lab's fake data (`design/src/data/*`) with the
  app's stores and `src/lib/api/*`.
- Native rebuild notes (`design/REPLICATION.md`) are not needed for this
  port.

**Checks:**
- App: `bun run check` (svelte-check). There are no frontend tests.
- Rust: `cargo test` in `src-tauri/` (core tests in `src-tauri/core/tests/`;
  shell tests `architecture.rs` and `frontend_boundary.rs`).
- `frontend_boundary.rs` requires that the frontend talks to the core only
  through `src/lib/api/`.
- Lab: `cd design && bun run check`, which is 0/0 at d8593a7.

**User preferences (keep them):**
- **Black and white identity.** Colour only where it means something: the
  playlist's cover, the playing song (adaptive colour).
- **No layout shift.** Nothing in a toolbar moves on scroll, filter, or
  panel open or close. Spacing follows settings, not transient state.
- **Keep alternatives (L65).** Never remove a version the user may compare,
  unless the user says so (S41e did).
- **No independent verifier (refresh L88)**, because of token cost. The
  parent's checks and measurements plus the user's tryout are the
  acceptance.
- **Reply in English; artifacts in English.**

**Working lessons from the refresh:**
- **Terminal crashes.** The user's terminal often crashes and kills
  background workers.
  - Keep worker jobs short, with checkpoints that each leave the checks
    green.
  - On resume, read file timestamps, then relaunch a continuation that
    verifies first.
  - Crashed workers leave headless Edge processes holding
    `.lab-shots/<task>/profile`. Find them by command line and stop only
    that tree.
- **Screenshots.** Take headless Edge shots under `design/.lab-shots/<task>/`,
  view them, and delete each file by exact name, never by glob.
- **Usage limits.** A worker stopped by a usage or quota limit may have
  finished its edits. Read its outputs before relaunching.

## Specs

- **S1 Goal.** User (L1): "ok, we are ready to implement the design of the
  lab in the main app in production, prepare everything so we can start in
  another session".
- **S2 Source of truth.** The lab at d8593a7 plus the refresh specs
  S1-S45. Where a lab switch exists, D1 says which option ships.
- **S3 Settings model (L4).** User: "i want the settings the appareance UX
  pleasure and not overwhelmend, but how you can see, the settings are very
  specific and detailed and i wanna keep both or a balancing". Layer 1:
  named choices in Settings → Appearance. Layer 2: the exact value under a
  collapsed "Fine-tune", bound to the same stored value. Layer 0:
  constants. A constant needs a reason (L5): a losing option, or pure
  tuning. Undecided is not a constant.
- **S4 P2 settings (L5, approved).** Title bar: Size (+ Fine-tune height),
  Presence, When scrolling. Sidebar: Mode (exists), Icons, Sort, Group by
  type. Player bar: Layout, Size, Seek, Rhythm. Remembered: sidebar mode,
  width. Constants: tone 3 %, Refined controls, sidebar control (cycle),
  flyout (hover), spectrum (hover), cache meter (near full), history (off),
  transition (240 ms), Settings at the sidebar foot, page toolbar per
  refresh S34. Right panel place waits for P6; pinned Show and pin order
  wait for P10 (until then the sidebar lists every playlist).
- **S5 Appearance design.** User: "i aprove the design, you can start
  building this phase now". The approved design, parent's words:
  - Appearance groups: Theme (exists) · Title bar · Sidebar · Player bar.
    Each row: label, one chip per choice (`settings-choice.svelte`), a
    line describing the selected choice. Everything applies live.
  - **Title bar Size:** Standard (36) · Large (48) · Extra large (60);
    48 and 60 are proposals judged at the tryout. Only the number
    `titlebarHeight` is stored; the name is derived; a value matching no
    name selects no chip ("Custom"). Fine-tune: height slider 36-72 px.
    Refresh S41a holds: with the toolbar in the bar, the bar grows to fit
    the docked toolbar.
  - **Presence:** "Always visible" (pages start 24 px below the bar,
    refresh S42c) · "Blends with the page" (no bar at rest; it appears when
    the toolbar docks, refresh S42a). Default Always.
  - **When scrolling:** "Toolbar in the bar" (default) · "Toolbar under the
    bar". With Presence, four free states (refresh S41c). Tone 3 % on the
    Under band only (refresh S43a; corrected in L7).
  - **Sidebar Icons:** Top (continuity) · Centered (calm), refresh S5.
    Default Top. The existing Mode row stays.
  - **Player bar Layout:** Classic · Inline · Edge · Split, each chip with a
    small schematic. Default Classic. Waveform with Edge follows the lab;
    if the lab does not allow it, the Seek chip is disabled with a reason.
  - **Player bar Size:** Compact · Standard · Large (64 / 78 / 96 px, one
    scale). Default Standard.
  - **Seek:** Line · Waveform, stored in the existing `showWaveform` key
    (no migration); it leaves Extras. Line decodes nothing, as today.
  - **Rhythm:** Off · Subtle · Strong, default Subtle; with the system's
    reduced motion it is off and the row says why.
  - Sleep timer and A-B loop stay in Extras, as today (L5).
  - Each setting lands in the same commit as the behaviour it controls.
- **S6 Title bar and page frame (P2).** Refresh S41-S44 (custom bar only,
  S41e; every page the same, S41f), with S5's settings. The right panel's
  alignment rules (refresh S41d, S42b's panel half, S42d) wait for P6; the
  queue panel keeps today's place.
- **S7 Player bar (P2).** Refresh S18-S22 and S25 with S5's settings, on
  the real player store and the existing visualizer feed. No adaptive
  colour yet (P9).
- **S8 Sidebar (P2).** Refresh S5, S26, S39 with S5's settings, on the
  real playlists; no pins, no fake data (port rules 4-5).
- **S9 Library page (P3, L9).** User: "aprove the plan, dot chips as a
  constant and the letter rail. But i would go with core B, i wanna iterate
  fast". Refresh S29-S30 and S32 on the existing core query, frontend only:
  - Constants: the S34 toolbar look, the title scrolls away and the
    toolbar docks (P2), no small title when docked (refresh S32c), tag
    chips in rows **Dot** (neutral chip with a colour dot, two then +N,
    refresh S29f).
  - Remembered, controlled from the toolbar, no Settings entry: Sort +
    order (only the orders the core query supports), View (Flat list / By
    artist / By album, grouping the filtered sorted list, refresh S29c),
    View → Show: Tags, Sort detail (refresh S30c, both on) and Letter rail
    (refresh S29h, on).
  - Tags popover (refresh S29d) with what the core supports: Any / All
    with its one-line meaning, tag search, include rows with dot, name and
    count, Enter on a search with no match creates the tag, Manage (rename
    inline, colour swatches, new tag, delete with undo: the delete runs
    when the undo notice closes). **Core B:** Exclude, Untagged and Exact
    are hidden until P10. Active filters strip while tags filter (refresh
    S29e), without excluded chips.
  - **Filter (L11, replaces S34d's button):** a field always showing; on a
    narrow window it becomes the icon button. The switch follows the
    toolbar's available width, never the filter's state, so typing or
    clearing never moves it.
  - Rows show the sorted value when not already visible; totals in days
    past 48 hours (refresh S29g).
  - Out of P3: aligning with the right panel (refresh S30b, P6).
- **S16 Waves 3 and 4 (P10, L29-L31).** User: "Ok, this is my decision.
  #14 its deferred and everything else stays." Deferred to
  `odd/later.md`: real BPM, EQ Compare / headroom (L29), playlist sync
  (#14, L31). Each feature its own commit, tests first, a read-only review
  for a migration (S14).
  - **W3.1 Sleep timer:** end of queue and the fade-out before stopping
    (and +5 min, as the lab: refresh S28, T30; design/src/data/sleep.svelte.ts
    for the choices and the 30 s fade), in the Queue tab's footer and the
    player bar's moon (T15b).
  - **W3.2 Custom EQ presets:** save the current curve under a name,
    apply, rename, delete; beside the 7 built-in presets in the Sound tab
    (T19). Stored in the core.
  - **W3.3 Scope:** the core sends a short window of raw samples with the
    visualizer frame; the Sound tab draws the waveform live (refresh S24;
    the lab's SoundScope), on the shared visualizer hub while the tab
    shows. Decorative; the user chose to keep it (L30).
  - **W4.1 Undo for deleting a playlist:** deferred like tags: the
    playlist leaves the screen at once, a toast offers Undo, the real
    delete runs when the toast closes. Frontend only, no migration.
  - **W4.2 A real 30 s preview flag:** the SoundCloud provider marks a
    preview from the API's policy instead of guessing from a 30 s length
    (T25); the search row's mark and tooltip use it.
  - **W4.3 The blurred backdrop on an opened search result:** the cover
    colour code accepts an image address, not only a library playlist
    (T25). Frontend only.
- **S15 Wave 2 (P10, L27).** User: "i aprove the per-play history and the
  likes turns instead \"In your library\". So you can start". Each
  feature: its own migration (next after `0028`) and its own commit, Rust
  tests first, one read-only independent review of the migration before
  the commit (S14). Dev builds run on a copy of the user's data; Android
  runs the same migrations.
  - **W2.1 Pins:** a pinned flag and a pin order on playlists. Turns on
    the sidebar's Show Pinned / All and its Pin order sort (refresh S5,
    S6 deferred stays deferred), Pin to sidebar / Unpin in the ⋯ menus
    (playlist page, index cards and rows, sidebar), the pin marks.
  - **W2.2 Descriptions:** an optional text on playlists, edited in place
    on the playlist page (refresh S36 "playlist will have descriptions").
  - **W2.3 Per-play history:** a new table with one row per play (track,
    when, where it was played from: library, a playlist, search, a
    station...), written where the core records a play today (after 30 s,
    `player.rs`); `last_played` / `play_count` keep working. Turns on: the
    history page grouped by day with repeats; the Queue tab's Recently
    played from the log; an exact "Played from search"; Clear history.
  - **W2.4 Likes dropped (L27):** in-library already means "I want it".
    The fullscreen heart waiting in `odd/later.md` becomes the "In your
    library" toggle (add / remove), frontend only, no migration.
- **S14 Core features (P10, L26).** User: "i accept the verification and
  and i will do some exceptions, but the exceptions will be when we reach
  that. For now i aprove the wave 1". Four waves (the list in L26); each
  feature its own commit, Rust tests first (RED, then GREEN), then the
  binding, the API and the UI already built and hidden. Wave 2 migrations
  and #14-15 get one read-only independent review each (L26). The user
  names exceptions when each wave is reached. **Wave 1, approved:**
  - **W1.1** Send each track's date added, last played and play count to
    the frontend (and year / format if the core already reads them): the
    library rows' sort detail (refresh S29g, "Show in rows: Sort detail"
    in View) and the Details tab's rows (S10, L17).
  - **W1.2** Create a tag without a song (a new command): Enter on a
    search with no match creates the tag; Manage's New tag (refresh S29d).
  - **W1.3** Each playlist's total duration and last played: the
    Playlists index's List view columns (refresh S38c).
  - **W1.4** Tag filters Exclude, Untagged and Exact on the library query
    (refresh S29d-e): additive, today's Any / All unchanged; the popover's
    exclude (minus button, right-click, `-`), Untagged row, Exact, and
    excluded chips in the active filters strip.
- **S13 Adaptive colour (P9, L25).** User: "i aprove the plan for p9. And
  i aprove the grey cover". Refresh S45 (a-f) on the app's palette code
  (`src/lib/fullscreen/artwork-palette.ts`, `palette.ts`):
  - The colour means "what is playing now": the playing track's cover,
    its dominant colour lifted to read as light.
  - Layer 1, Accents: the seek bar's played part (Line and Waveform and
    Edge), the volume fill, the playing bars (current row in lists, the
    sidebar), the lyrics spotlight on the current line, the Sound tab's
    EQ curve and meters.
  - Layer 2, Ambient (about 3-6 %): a soft wash behind the player bar from
    its cover, and the right panel's tint.
  - Layer 3 never (refresh S45d): no colour on body text, selection,
    focus, toggles, the Play button or the window background.
  - Settings → Appearance, after Theme: **Adaptive colour** Off · Accents ·
    Accents + Ambient (default Accents); **Intensity** 0-100 % (default
    100) under a collapsed Fine-tune. Per-element switches are constants,
    all on. Transition 700 ms, a constant; instant under reduced motion.
  - **A grey cover behaves exactly like Off** (L25): no colour to show.
  - On a playlist page the backdrop keeps the playlist's colour; the
    song's colour stays on the playback controls (refresh S45e).
  - No core work.
- **S12 Search (P8, L22).** User: "i will use B, and i aprove". Refresh
  S40 (a-j) on the app's real search (`provider-search.svelte`,
  `src/lib/provider-search.svelte.ts`):
  - Constants (refresh S40): one source and one kind per request, no All,
    no merged kinds, no top result; source as one segmented control YT
    Music · YouTube · SoundCloud, switching keeps the query and reruns it;
    kind chips Songs · Playlists · Artists, a kind the source cannot
    answer stays visible and disabled with a tooltip (today only YT
    Music's, per the core's `searchable_kinds`); the app's 450 ms
    debounce, previous results dimmed with a spinner in the field, no
    empty flash; no results: "Nothing for “x” on <source>" with one-click
    "Try <other source>"; errors as one line under the field with Retry;
    results cached per source + kind + query for the visit; the search
    field as the header's hero, focused on open, docking with the
    toolbar.
  - Remembered: the source. Not remembered: the kind, which opens on
    Songs.
  - **Recent searches (B):** remembered across restarts, the last 8, each
    removable, shown before typing.
  - Rows like the library's (cover, title, artist, source mark, duration;
    hover Play, "+" add to library turning ✓, ⋯ with Add to playlist, Go
    to artist, Open on <source>); playlist and artist results as rows.
    Opening one: its page in the playlist page's design; Back returns to
    the search with results and scroll kept.
  - Core B: plays / views, the 30 s preview mark, Save to library on an
    opened result and "Played from search" show only where the core
    already sends their data; otherwise hidden until P10.
  - Copy: no claim that playing saves to the library (refresh S40j).
- **S11 Playlists (P7, L19).** User: "Ok, i aprovve the plan. But here's
  some exception. All the settings that you say constant, actually ive not
  decided yet. So i cant say its a constant, i wanna do this, build today
  as constant but write down like pending task to decide., the smae
  applies for second spot and cover size or the hint". Refresh S35-S38,
  S43-S44:
  - `playlists-panel.svelte` splits into two pages: the playlist page and
    the Playlists index. Order: playlist page (T21), index (T22), one
    tryout (T23).
  - **Provisional constants, pending the user's decision (T24)**, all in
    one file so each is one line: header backdrop Blurred cover (lab: Off
    / Tint / Colour / Blurred); fade into the list Reference 1, reach
    320 px (lab: Header / Partway / Reference 1 / Whole list; reach
    120-720); docked toolbar backdrop Hint (lab: Neutral / Hint /
    Backdrop; refresh L95 "feels so right"); glow source Name (Cover /
    Name); glow strength 24 % (6-60), reach 260 px (150-400); second spot
    Off (Off / Play / Tools), its strength 18 % (6-60); cover size 176 px
    (176 / 232). None of these is a Settings row.
  - Playlist page: refresh S35 header (cover, kind label, name renamed
    in place, meta), the library's toolbar with a ⋯ menu instead of View,
    docking and the docked name with a cover thumbnail; custom order with
    numbers and drag to reorder, a "Switch to Custom order" hint under
    other sorts; per kind: Add songs / the artist chips / the imported
    source line with Sync; remove from playlist with Undo (the app's
    toast, as tags do).
  - Playlists index (refresh S38): header and meta, New playlist, filter
    by name, kind filter (not remembered), sort (remembered, the
    sidebar's four orders), view Grid / List (remembered); cards with a
    hover Play and a ⋯ menu (rename, delete with Undo); the playing
    playlist marked.
  - Core B: descriptions and pins are hidden until P10; Change cover,
    Export, Sync and Import show only where the core already supports
    them.
- **S10 Right panel (P6, L12).** User: "i aprove the plan with exceptions,
  first the meters, always constant as segments, and the EQ Simple,
  constant too just detailed." Refresh S7-S17, S23-S28, S41d, S42b (panel
  half), S42d, S30b:
  - One panel with tabs Queue, Lyrics, Details, Sound (refresh S10 icon
    tabs). It replaces the queue panel, the lyrics overlay (refresh S8)
    and the Settings EQ section (refresh S27; the output device stays in
    Settings). The Details tab is the lab's playing-track view (L17); the
    app's Details page, the "Fill in missing details" review, stays a page
    reached from Settings. The sidebar's Recently played row goes
    (refresh S39c): the Queue tab's Up next / Recently played switch
    (refresh S9) has See all, which opens the full history page.
  - Settings → Appearance → Right panel: Lyrics background (Spotlight ·
    Mono · Cover · Plain, default Spotlight, refresh S11, S17); Tabs (In
    the title bar · Below it, default In the title bar, refresh S41d).
    Sound is always its own tab, a constant (L18); no Sound row.
  - Remembered: the panel width (drag 280-480 px, 320 default), its open
    tab and whether it is open.
  - Constants: behaviour Hybrid with a 600 px minimum content width
    (refresh S7), tint 0 % (refresh S15), Sound colour Mono (refresh
    S23a), meters Segments (L12), EQ one layer, Detailed (L12, confirmed
    L13).
  - Ctrl+Q opens Queue, Ctrl+L opens Lyrics; the same key on the open tab
    closes the panel. The player bar's queue and lyrics buttons do the
    same.
  - Hidden until P10 (core B): BPM in the Sound tab, custom EQ presets
    (the 7 existing presets work), per-play history, likes.
  - **Sleep timer (L13), as the lab (refresh S28, T30):** a fixed footer
    of the Queue tab (choices open upward), plus a moon with the time left
    in the player bar while a timer is set. The player bar's sleep button
    and Extras' "Show sleep timer" go. Only the choices the core supports
    (minutes, end of track); end of queue and the fade wait for P10.
  - Order: Queue, Lyrics, tryout, Details, Sound, tryout; one commit per
    tab.

## Port rules (settled, L2)

1. **The lab is a catalog, not a spec.** Each switch ships one winner. The
   switch itself does not ship: no `?param`, no lab sections, no stage
   tuning. A switch survives only when promoted to a real setting.
2. **Defaults win unless the user says otherwise.** A look ships the lab
   default as a constant; the user names exceptions. A user-setting
   candidate is also a constant by default; it becomes a setting only
   when the user would flip it by context.
3. **Decide each phase just before building it (D1).** Walk only that
   phase's switches from `desktop-ui-port-switches.md`, after the user has
   tried the previous slice in the app.
4. **Port, don't copy.** Markup and CSS move nearly as they are; state is
   rewritten onto the app's stores and `src/lib/api/*`. Fake data never
   ships.
5. **Missing core data means hidden UI.** Pins, likes, descriptions,
   per-play history, tag exclude filters do not render until their core
   work lands (P10), each in its own commit.
6. **One region at a time in the real shell.** Every slice runs in
   `bun tauri dev` with `bun run check` and `cargo test` green. The branch
   is the flag; no feature flags.

**Order (D4):** P0 housekeeping → P1 foundations (tokens, ui-prefs) → P2
shell: title bar + page frame, player bar, sidebar without pins (first
tryout) → P3 library (second tryout) → P6 right panel tab by tab (Queue,
Lyrics, Details, Sound) → P7 playlists → P8 search → P9 adaptive colour →
P10 core features one per commit (pins, likes, play log, descriptions, tag
filters, EQ presets, sleep fade, BPM). P4 sidebar and P5 player bar are
folded into P2. The shared page frame moved from P1 to P2: `PageHeader`
reads the title bar looks (`pageLook`, `ToolbarOnScroll`) and the right
panel.

## Decisions (settled in L2; the original questions are kept below)

**D1 Switch winners.** For every row of
`odd/tasks/desktop-ui-port-switches.md`:
- **look:** ship the lab default, or another option.
- **user-setting candidate:** ship as a constant, or as a setting (which
  page: Settings → Appearance?).

Notable open points:
- Hint vs Neutral toolbar backdrop. The user liked Hint (refresh L95), but
  the lab default is Neutral.
- Player bar layout and size (S18: "not in Settings yet").
- Adaptive colour: Level + Intensity as a setting (S45f).
- Lyrics background as a setting (S17 "not decided yet").
- A grey cover's seek colour: white vs Off.

**D2 Uncommitted app changes (T1-T2).**
- Option 1: commit them as their own unit before the port.
- Option 2: drop them, because the port rewrites the title bar (S41) anyway.

**D3 Branch.**
- Recommended: a new `feature/desktop-ui-port` from
  `feature/desktop-ui-refresh`, so the lab stays available as the
  reference.
- Alternative: merge the lab to `main` first.

**D4 Order of phases** (proposal below), and whether the first slice is
frontend-only.

**D5 Core scope.** Which faked features get real core work in this port,
and which wait. See the table under P10. Several of them are high risk
item 1 (stored data / migrations).

**D6 Fate of the lab** after the port: keep it as the design playground, or
freeze it.

## Map: lab to app (from the explorer, 2026-11-07; mapped by file names and imports)

**App shell:**
- `src/routes/+layout.svelte` holds the shell: `Titlebar`, a row of
  (`AppSidebar`, `<main>` + `LyricsView` overlay, `QueuePanel`),
  `PlayerBar`, `FullscreenPlayer`.
- Shortcuts are at `:55-125` (Ctrl+B, Ctrl+Q, Ctrl+L).
- `src/routes/+page.svelte:97-111` switches `nav.view`
  (`$lib/nav.svelte`): library / search / playlists / history / details /
  settings. There is no router.

| Lab | App today |
|---|---|
| Title bar (`TitlebarLabSection`, `stages/desktop/titlebar.svelte.ts`) | `src/components/titlebar.svelte`, `window-controls.svelte` |
| Shared page frame (`library/PageFrame`, `PageHeader`, `DockedName`, `ChoiceMenu`, `TagsPopover`, `TagChip`, `ActiveFilters`, `LetterRail`) | `page-shell.svelte`, `list-header.svelte`, `sort-control.svelte`, `tag-filter.svelte`, `tag-chip.svelte` |
| Library | `library-view.svelte`, `track-row.svelte`; store `src/lib/library-view.svelte.ts` |
| Playlist page + Playlists index | one component today, `playlists-panel.svelte` + `src/lib/playlists.svelte.ts` |
| Search | `provider-search.svelte`, `collection-row.svelte`, `search-field.svelte`; `src/lib/provider-search.svelte.ts` (no cache) |
| Sidebar | `app-sidebar.svelte`, `src/lib/sidebar.svelte.ts` |
| Right panel (Queue, Lyrics, Details, Sound tabs) | not unified: `queue-panel.svelte` (no tabs), `lyrics-view.svelte` (an overlay), `details-view.svelte` (a page), `equalizer-settings.svelte` (in Settings) |
| Player bar | `player-bar.svelte`, `scrub-bar.svelte`, `sleep-timer.svelte` |
| History | `history-panel.svelte` |
| Adaptive colour | palette code exists for fullscreen: `src/lib/fullscreen/artwork-palette.ts`, `palette.ts`, `playlist-cover.ts` |
| Settings | `settings-view.svelte` + `settings-section.svelte` per topic |

**Styling:**
- Tailwind v4 + shadcn-svelte (bits-ui, tailwind-variants). The kit in
  `src/components/ui/` is button, dropdown-menu, input, slider and sonner.
- App tokens: `src/routes/layout.css` (`:root`, dark at `:152`, `.dark`
  variant).
- Lab tokens: `design/tokens.json` → `tokens.generated.css`, with
  `[data-theme="dark"]`.
- The values spot-checked are identical; the dark selector differs. A full
  token diff is not done yet (P1).

**Settings plumbing:**
- **UI prefs:** Tauri `LazyStore("settings.json")` via `readSetting` /
  `writeSetting` (`src/lib/settings.svelte.ts:9-37`). TS only.
- **Domain prefs:** the core `settings!` table (`src-tauri/core/src/settings.rs`)
  → regenerated ts-rs binding `src/lib/bindings/Settings.ts` → command in
  `src-tauri/src/shell/commands/settings.rs` and `src/lib/api/player.ts` →
  store. Check how the bindings are regenerated before the first one
  (`core/tests/bindings.rs`).

## Phases (proposal for D4; each phase is reviewable commits of about 400 lines)

**P0. Decisions.** D1-D6. Commit or drop T1-T2 (D2). Create the branch (D3).

**P1. Foundations, frontend only.**
- Diff the lab and app tokens; add the tokens the lab adds; keep `.dark`.
- Port the shared page frame and header (PageFrame, PageHeader, DockedName,
  ChoiceMenu) with the settled looks as constants.
- Add a `ui-prefs` store on `readSetting` for the D1 user settings.

**P2. Title bar (S41-S44).**
- The custom bar with its height.
- Always / Dynamic and In / Under the bar, per D1.
- Docking through the page frame.
- Right panel place.
- Replaces T1-T2's title bar.

**P3. Library page (S29-S34)** on the existing core queries.
- Tag exclude / Untagged / Exact and the grouped query with filters need
  core work (P10).

**P4. Sidebar (S5, S26, S39).**
- Everything except pins, which needs a `pinned` field in the core
  `Playlist`: refresh T6, high risk item 1, in P10.

**P5. Player bar (S18-S22, S25).**
- Layouts, sizes, Refined controls, seek and waveform.
- Rhythm on the existing visualizer feed (`src/lib/fullscreen/visualizer-feed.ts`,
  `VisualizerFrame` has bins / energy / bass / active).

**P6. Right panel (S7-S17, S23-S28).** One panel with Queue / Lyrics /
Details / Sound tabs, replacing:
- the queue panel
- the lyrics overlay
- the details page
- the Settings EQ section's place (Sound tab or Details, per D1)

This is the largest UI restructure; split it per tab.

**P7. Playlists index + Playlist page (S35-S38, S43-S44).**
- Split `playlists-panel.svelte` into the two lab pages.
- Backdrop and glow use the existing playlist cover code.
- Descriptions need core work (P10).

**P8. Search (S40).**
- One source + kind per request.
- Cache per source + kind + query, frontend only.
- Opened result page.

**P9. Adaptive colour (S45)**, reusing `artwork-palette.ts`, plus the settings
Level / Intensity if D1 says so.

**P10. Core features (D5; each high-risk item in its own commit):**

| Feature | Core today | Risk |
|---|---|---|
| Playlist description | missing (`Playlist` struct, `core/src/playlists.rs:9-31`) | item 1 (migration) |
| Pinned playlists | missing | item 1 |
| History of every play, streamed included | partial: one row per track, `last_played` / `play_count` after 30s (`player.rs:2096-2118`) | item 1 (new log table) |
| Likes | missing | item 1 |
| Tag exclude / Untagged / Exact, grouped query with filters | partial (`core/src/tags.rs`) | item 3 if the query contract changes |
| Custom EQ presets | partial: 7 presets frontend-only (`src/lib/equalizer.svelte.ts:24-31`); core stores gains + enabled | item 1 if stored |
| Sleep fade / end of queue | partial: `Sleep::{In, EndOfTrack}` (`player.rs:314-324`), no fade | none |
| Real BPM | missing (no BPM in `VisualizerFrame`) | none |
| Search cache | frontend only (P8) | none |

## Tasks

- [x] T1 (S1, D1-D6) Settle the decisions with the user; record them in
      `## Log`. Route: parent. Evidence: L2.
- [x] T2 (D2, D3) Commit the T1-T2 app changes as one unit on
      `feature/desktop-ui-refresh`, then branch `feature/desktop-ui-port`.
      Route: parent. Evidence: 9014327, 21397c7 (later docs), branch at
      881079e.
- [x] T3 (P1) Token diff lab vs app; add the lab-only tokens to
      `src/routes/layout.css`, keep `.dark`. Route: parent. Finding: the
      colour tokens are identical (42 light, 41 dark); radius, spacing and
      text match. Lab-only: `--font-mono`, `--transition-duration-*`,
      `--ease-*`, `--default-transition-*`, used 230+ times by the lab's
      desktop components. No lab component reads `data-theme`, so `.dark`
      stays. Side effect: the app's default transition easing becomes
      `ease-standard` (was Tailwind's `cubic-bezier(0.4, 0, 0.2, 1)`).
      Evidence: check 0 errors (4 old warnings), vite build ok, the five
      variables present in the built CSS.
- [ ] T5 (L3) Before P2: walk the P2 switches and settings with the user.
      Route: parent.
- [x] T5 (L3) settled in L4-L5 and S3-S5.
- [x] T4 (S4, S5) Settings plumbing. Changed from one `ui-prefs` store to
      the app's idiom, one store per area with `restore()`
      (`sidebar.svelte.ts`, `extras.svelte.ts`); each P2 task extends its
      own. Parent added the shared chip row `settings-choice.svelte` and the
      Appearance groups `appearance-titlebar.svelte`,
      `appearance-sidebar.svelte` (Mode row moved there),
      `appearance-player-bar.svelte`, wired in `settings-view.svelte`.
- [x] T6 (S5-S6) Title bar: height, Size + Fine-tune, Presence, When
      scrolling; port PageFrame / PageHeader / DockedName so every page
      docks. Route: worker A, background (resumed after the usage limit).
      Every page gets the frame through `page-shell.svelte`; tone constant
      in `src/components/page/page-look.ts`. Not ported: Fold / Fixed
      title modes, Hint backdrop and glow (P7), docked cover (P7), letter
      rail (P3), right panel place (P6). Evidence: check 0 errors; the four
      states read in code, not run (T9).
- [x] T7 (S5, S7) Player bar: Layout, Size, Seek, Rhythm, Refined
      controls. Route: worker B, background, parallel with T6 (resumed
      after the usage limit). Edge keeps its line, so Waveform is disabled
      there; Rhythm is off under reduced motion. Not ported: the
      waveform's hover lyric line and lyric ticks (the lyrics store has no
      public track id), the moon sleep status, the cover opening Details
      (P6), the EQ button (P6). Evidence: 1d0908d, ad1a2a2 (restore moved
      into `+layout`), check 0 errors.
- [x] T10 (S6, L7) Filter scroll reset keeps the docked toolbar
      (virtual-list `scrollMargin`, `scrollToTop` to the list's offset
      minus the pinned toolbar) and title bar pills 28 px at every height
      (was 24 at 36 px; same as the sidebar toggle). Route: worker,
      mw6f4e18-3-i2rn. Parent moved the stuck probe's line 2 px down in
      `page-header.svelte` so a reset landing exactly at the sticky place
      still reads as stuck. Left for T9: a filter whose results are too
      short to keep the scroll position still lets the toolbar slide down.
      Evidence: ecdb569, check 0 errors.
- [x] T11 (S7, S8) One shared visualizer feed for fullscreen, the bar's
      rhythm and the sidebar's S26 row spectrum; no waveform measuring
      under Edge. Route: worker, mw6f7761-4-aw7m. Hub
      `src/lib/visualizer-hub.svelte.ts` (reference-counted, one core
      session); the 600 ms restart guess and the unmount leak are gone.
      Spectrum on the playing source's row (playlist by queue name,
      Library by the "your library" context) on hover or focus, 6 % /
      11 % by Rhythm, none when Rhythm is Off or under reduced motion.
      Evidence: check 0 errors; motion not run (T9).
- [x] T8 (S5, S8) Sidebar: Icons, Sort, Group by type. Route: worker C,
      background, parallel with T6. Sorts: Recently played, Most played,
      Name, Date created (core `PlaylistSort`); Group by type from the
      binding (automatic = artist rules, imported = source, else made by
      you). Not ported: the S26 row spectrum (the core visualizer feed has
      one listener at a time; needs a shared fan-out), pins (P10).
      Parent kept "Recently played" in the nav until P6 (L6). Evidence:
      check 0 errors in the sidebar files.
- [x] T12 (S9) Library page: toolbar (filter field, Tags, Sort, View),
      tags popover with Manage, active filters strip, Dot chips, sort
      detail, letter rail, By artist / By album. Route: one worker (the
      popover and the page share `library-view.svelte.ts`). Hidden (L10,
      P10): sort detail, Enter-to-create and New tag, Exclude / Untagged /
      Exact. The filter is the S34d button. Tag delete runs when its undo
      notice closes; parent made a failed delete show the tag again.
      Grouped views draw every row (as the old By artist did). Evidence:
      check 0 errors, boundary 4/4, architecture 5/5; not run (T13).
- [x] T13 Second tryout with the user: "feels good" (L11).
- [x] T14 (S9 Filter, L11) Filter field always showing, icon on a narrow
      toolbar; compare the lab's TrackRow with the app's rows (report).
      Route: worker, mw6teulw-1-8svp. Field 240 px; icon below a 640 px
      toolbar (container query `page-head`), so state never moves it.
      Row report: the visible gap is the rhythm behind the playing row
      (refresh S25b), live playing bars (S22), tags hiding by row width
      and the +N weight (S29f), row motion timing; about 90-140 lines with
      a shared rhythm canvas. Not built yet (L12). Evidence: check 0
      errors.
- [x] T15 Right panel shell + Queue tab (S10). Route: worker,
      mw6tncc6-2-u5ri. Tabs row in Appearance; hybrid at 600 px; width
      280-480 remembered; page head aligned for all four title bar states;
      Up next / Recently played (newest 20, today's history store) with
      See all; Clear has Undo; the sidebar's Recently played row gone.
      Parent removed `queue-panel.svelte`, `queue-row.svelte` and
      `queueStore.open` / `toggle()`. Note for T16-T19: with tabs in the
      bar the real title bar buttons take about 225 px, so at 280-320 px
      the tabs show icons only and four tabs may not fit at 280 px.
      Evidence: 9549b45, d159939, check 0 errors; not run (T17).
- [x] T15b Sleep timer into the Queue tab's footer, moon status in the
      player bar, the bar button and Extras toggle removed (S10, L13).
      Route: worker, mw6u9yhi-3-jemn. Footer `sleep-footer.svelte`: Off,
      the core's minutes, end of this track; choices open upward. The moon
      opens Queue with the choices open; in Compact Inline and Compact
      Edge it shows without the time, as in the lab (label and tooltip
      keep it). `showSleepTimer` removed; parent deleted
      `sleep-timer.svelte`. Evidence: check 0 errors; not run (T17).
- [x] T16 Lyrics tab, replacing the overlay (S10). Route: worker,
      mw6ugto0-4-s46q. Synced lines, seek by click, `[` / `]`, romanised,
      offset, the "Which one is this?" picker; Lyrics background row
      (Cover = blurred artwork, Mono = greyscale, no palette code needed).
      `lyricsStore.open` kept as "panel open on Lyrics" for the fullscreen
      player. Tab budget: the bar's buttons take 225 px, so tabs fit in
      the bar row from 315 px (2 tabs, icons) / 363 px (4 tabs, icons);
      narrower, they drop to their own 44 px row under the bar. Parent
      deleted `lyrics-view.svelte` and made the selection's Escape skip an
      Escape already used. Open (T17 question): at the 320 px default,
      four tabs no longer fit in the bar row, and the page head's raised
      alignment does not follow the dropped row. Evidence: check 0
      errors; not run (T17).
- [x] T17 Tryout: Queue and Lyrics. "feels good" (L16).
- [x] T18 Details tab: the playing track as in the lab, on the fields the
      core sends (cover, title, artist, album, length, source); the review
      page stays (S10, L17). Route: worker, continuation of
      mw6v8bh3-5-mvm3 (mw6vfj1p-6-ba68). The player bar's cover and title
      toggle it (the cover opened fullscreen before; fullscreen stays on
      its button and F). Three tabs fit in the bar row from 290 px.
      Evidence: check 0 errors; not run (T20).
- [x] T19 Sound tab (S10, L18). Route: worker, mw6vlflt-7-ea86 (cut by a
      usage limit) then mw7b32bn-1-m1ji. Fourth tab, always (L18; C3
      dropped). Shown: the equalizer, Detailed only (curve on fader
      tracks, 7 presets with a hover preview, On/Off, Reset; gains snap
      to 0.5 dB), the spectrum behind the curve (the frame's 64 bins),
      meters in Segments (the frame's left / right). Hidden: tempo (no
      BPM), scope (no waveform in the frame), custom presets, Compare and
      headroom (P10). The feed is held only while the tab shows. The EQ
      section left Settings; parent deleted `equalizer-settings.svelte`.
      Tab budget: four tabs in the bar row from 314-318 px (not
      measured), under the 320 px default. Evidence: check 0 errors,
      boundary 4/4, architecture 5/5; not run (T20).
- [x] T20 Tryout: Details and Sound. User: "ok, the playlist now" (L19).
- [x] T21 (S11) Playlist page. Route: worker, mw7by1yd-2-bnv2. Looks in
      `src/components/playlist/playlist-look.ts` (pending T24): backdrop
      Off / Tint / Colour / Blurred, glow source and second spot all
      switchable by the constant; only the Reference 1 fade is built, and
      the toolbar's "Backdrop" look is not. ⋯ menu: Rename, cover, Use
      generated art, Download for offline, Export, Add N to library,
      Delete (no undo, as today). Imported: no Sync (the core has none).
      Remove is deferred until the Undo toast closes (a re-add would go to
      the end and lose the artist rule's origin). The "Back to playlists"
      chevron is gone (the sidebar's Playlists row returns to the list).
      Parent deleted `sort-control.svelte`, `tag-filter.svelte` and
      `playlistStore.removeTrack`. Evidence: check 0 errors, boundary
      4/4, architecture 5/5; not run (T23).
- [x] T22 (S11) Playlists index. Route: worker, mw7cl69k-3-8ud6. Sort
      keeps the existing keys `playlistGridSort` / `playlistGridDirection`
      (each user's order carries over) with an Order group; view key
      `playlistsView` (Grid default); kind not remembered. Play on hover
      plays from the top; Delete in ⋯ is at once, no Undo and no
      confirmation, as before (the core cannot undo it). List view hides
      duration and last played (the core's playlist record has neither).
      Import: YouTube opens Search on Playlists (SoundCloud has no
      playlist search), plus "Import a .musicapp file". Kept from the app:
      the name filter matches an automatic playlist's artists, round
      artist covers. Evidence: check 0 errors; not run (T23).
- [ ] T23 Tryout: the playlist page and the index.
- [x] T25 (S12) Search page. Route: worker, mwi4oi7z-1-8ns8. New keys
      `searchSource` (the app had none) and `searchRecents` (last 8; a
      search that extends the newest one replaces it). Shown from real
      data: plays / views (`viewCount`), the 30 s preview mark (a guess:
      a SoundCloud result exactly 30 s long, tooltip "Likely…"), Save to
      library on an opened result (the existing import, as a playlist of
      your own; no Undo), Played from search (streamed history songs not
      in the library; the core does not record where a play came from).
      Not shown: the blurred backdrop on an opened result (`cover-tones`
      reads only a library playlist). "Open on <service>" uses the
      opener plugin. Kept: the full track menu, Live, the first-N notice,
      16:9 thumbnails. Parent deleted `artist-header.svelte` and
      `SEARCH_ROW_HEIGHT`. Evidence: check 0 errors, boundary 4/4,
      architecture 5/5; not run (T26).
- [x] T26 Tryout: the Search page. "its fine for now" (L24).
- [x] T27 (S13) Adaptive colour. Route: worker, mwijkcpj-2-rsoc. Store
      `src/lib/adaptive.svelte.ts` (keys `adaptiveColour`,
      `adaptiveIntensity`), colour lifted to OKLCH L >= 0.72, registered
      `--adaptive*` properties crossfading 700 ms. Accents: seek (Line,
      Edge, Waveform), volume, playing bars (rows, Queue tab; parent added
      search rows, recent plays and playlist cards), sidebar spectrum and
      the player bar's rhythm (the lab colours it), Lyrics spotlight, the
      Sound tab's EQ curve, spectrum and meters below -12 dB. Ambient:
      player bar wash 6 %, panel tint 5-2.5 %, scaled by Intensity. Off,
      a grey cover and an unreadable remote cover all draw exactly as
      before (seek stays 55 %). Known: coloured to grey drops at once, no
      crossfade; the light theme is untested. Evidence: check 0 errors;
      not run (T28).
- [x] T28 Tryout: adaptive colour. "ok" (L26).
- [x] T29 (S14 W1.1, W1.3) Track and playlist facts to the frontend.
      Route: worker, mwikxivx-3-2dr6. No migration: `date_added`,
      `last_played`, `play_count` (migration 0002) and the playlist's
      `last_played` (0017) already existed; the playlist total is a
      `SUM` sharing the member count's rules. Year and format are not
      stored by the core: not sent, not built. RED: compile errors on the
      missing fields; GREEN: track_facts 1, playlists 25. Shown: the
      library rows' sort detail with "Sort detail" in View (key
      `libraryShowDetail`, on), Details tab Plays / Added (library tracks
      only) / Last played, the index List view's Duration and Last played.
      Known: plays and last played refresh only when the library reloads;
      Android builds untested here (needs the NDK; its FFI copies fields
      by name and does not get the new facts). Commits: the core for both
      features in one (they share `playlists.rs`), then each UI.
- [x] T30 (S14 W1.2, W1.4) Tag creation and tag filters. Route: worker,
      mwilxgkf-4-v9zs. `create_tag` / `createTag(name)` follows `assign`:
      a taken name returns the existing tag; trimmed, case-insensitive,
      blank or over 60 refused. Enter with no match creates the tag (not
      added to the filter, as the lab); Manage has "New tag". Filters:
      Exclude drops any song carrying an excluded tag; Untagged is the
      songs with no tag (clears the included ones, as the lab); Exact is
      every included tag and no other; include + Any / All unchanged
      (pinned by a test). The playlist page filters through its own query:
      include + Any / All only; `playlist_tracks` refuses Exact instead of
      reading it as Any. RED / GREEN: library_query 15, playlists 26. A
      `#[allow]` moved above `#[tauri::command]` for the boundary
      scanner. Android: same `search::query` signature, no change.
      Committed as core then UI (the two features interleave in
      `tags-popover.svelte`, `api/library.ts`, `library_query.rs`).
      Evidence: core 795 passed, shell 23, check 0 errors; not run (T31).
- [x] T31 Tryout: wave 1. "everything good" (L27).
- [x] T32 (S15 W2.1) Pins. Route: worker mwjfbi8n-1-lmus, then review
      mwjgc1c6-2-ov4e (verdict "safe to commit", nothing blocking).
      Migration `0029_playlist_pins.sql`: `ALTER TABLE playlists ADD COLUMN
      pin_position INTEGER;` (NULL = unpinned, 0..n-1 dense; no UNIQUE,
      as `playlist_tracks.position`). Pin appends, unpin and delete close
      the gap, each in one transaction; no reorder (the lab has none).
      Sidebar: Show Pinned / All (key `sidebarPlaylistShow`, All while no
      pin exists), Pin order (the new default sort for users who never
      chose one), pins first with marks under All, the rail's covers,
      the flyout's Pinned group with toggles; Appearance gains "Show
      playlists" (not asked; mirrors Sort and Group). ⋯ menus: Pin to
      sidebar / Unpin. RED / GREEN: playlists 29, the 0029 migration
      test. Review notes (not blocking): `BEGIN IMMEDIATE` would avoid a
      spurious SQLITE_BUSY on concurrent pin/delete (as
      `reorder_playlist_track` today); cheap tests missing for unpinning a
      missing playlist, deleting the first / last pin, and the cascade of
      a pinned playlist; Android has no pins (its FFI drops the fields).
      Evidence: core 799, shell 23, check 0 errors; not run (T36).
- [x] T33 (S15 W2.2) Descriptions. Route: worker mwjgh9im-3-hait, then
      review mwjh2i17-4-t1ma ("safe to commit"). Migration
      `0030_playlist_descriptions.sql`: `ALTER TABLE playlists ADD COLUMN
      description TEXT;`. `set_playlist_description`: trimmed, empty is
      NULL, at most 300 characters (counted as characters), a missing
      playlist is an error and a refusal keeps the old value. Shown under
      the name for every kind (the lab does not split them), two lines
      then more / less, edited in place (Enter saves, Shift+Enter breaks a
      line, Escape cancels), "Add a description" when empty. The
      reviewer's should-fix (a save could reach another playlist opened
      mid-edit) fixed by the parent: the draft keeps the playlist it was
      opened on, and another playlist opening drops it. Notes: a failed
      save drops the draft; `maxlength` counts UTF-16 units; no test reads
      the exported manifest. Exports do not carry descriptions (the format
      is unchanged): asked the user. Evidence: core 803, shell 23, check
      0 errors; not run (T36).
- [x] T34 (S15 W2.3) Per-play history. Route: worker mwjh8gki-5-4h9x (cut
      by a usage limit) then mwjq3kin-1-6edk; follow-up T34b
      mwjr8g26-3-zjsr; review mwjr8fpu-2-uka8 ("safe to commit").
      Migration `0031_play_history.sql`: table `plays` (track_id FK
      CASCADE, played_at, source CHECK library / playlist / search / radio
      / queue / unknown, playlist_id FK SET NULL only for playlist plays,
      context_name; AUTOINCREMENT; indexes newest-first, track,
      playlist). Written by `history::record` from `record_play` (30 s),
      in one transaction with `last_played` / `play_count`. Callers pass
      the source (`PlayQueueFrom`); the core itself knows queue and radio;
      library, playlist and search plays now pass theirs (T34b); history,
      queue and fullscreen replays stay unknown. Clear history clears the
      log only. New `player-played` event. History page grouped by day
      with repeats, time and source, search, paging, Clear with an inline
      confirmation; Queue tab Recently played and Played from search from
      the log. Review should-fixes left for T34c: the paging cursor stops
      early if its row is gone (latent: nothing deletes tracks); player
      tests for queue, radio and a playlist id. Notes: a future rebuild of
      `tracks` must turn foreign keys off outside a transaction or it
      wipes the log; no retention limit; a restored session logs
      "where you left off" as its name. Evidence: core 812, shell 23,
      check 0 errors; not run (T36).
- [x] T34c (S15 W2.3) The review's should-fixes: a `(played_at, id)`
      cursor with a test that deletes the cursor row; player tests for
      queue, radio and a playlist id; never show "where you left off" as a
      source. Route: worker mwjrm769-4-6hjn. Cursor: RED (empty next page
      once the cursor row was gone), GREEN play_history 8. Player tests
      for existing behaviour (GREEN only: their code is outside the
      worker's files), confirmed run by a printed marker, no audio skip.
      History labels: Library, Search, Radio, Queue, the playlist's name;
      unknown shows nothing unless its name is a playlist's. The Queue
      tab still heads a restored queue "Next from where you left off" (its
      own context, unchanged). Evidence: core 815, shell 23, check 0
      errors.
- [x] T35 (S15 W2.4) The fullscreen heart as "In your library". Route:
      worker mwjrm7ix-5-id4x. `fullscreen/library-toggle.svelte` right of
      the title (the heart's place in the lab's MixHero): a plus for a
      streamed track not in the library, a check once it is; the check
      removes it ("Remove from library", the track menu's words). Local
      files: hidden, the slot kept so the title does not move. Uses
      `setInLibrary` as the track menu does; state read from
      `trackStore.tracks` by `player.trackId`; no shortcut (the design had
      none). Parent: the track menu now reloads `trackStore` after a
      change, as the selection bar does, so the toggle and the Details tab
      stay right whichever view changed it. Evidence: check 0 errors; not
      run (T36).
- [x] T36 Tryout: wave 2. "works good" (L34).
- [x] T37 (S16 W3.1) Sleep timer: end of queue, fade, +5 min. Route:
      worker mwk7amb2-1-38jb (the parent approved one line in
      `src/lib/player.svelte.ts`: `sleepStore.sync` passes the new
      fields, all four required). `Sleep::EndOfQueue`: stops (as end of
      track does) when the ending track has nothing queued by hand after
      it and is its context's last; repeat ignored, autoplay does not
      take over; never stops with Loop on, or repeat-one before the last.
      Fade: in the last 30 s the core scales the volume in `apply_volume`
      (saved and shown volume unchanged); back at once after the stop, on
      cancel, a new timer or +5 min. +5 min adds 300 s to a minutes timer
      only. RED / GREEN: four player tests (confirmed run by a marker)
      and a queue unit test. Android: maps its own `Sleep` into the core's;
      it does not get the new choices. Evidence: core 820, shell 23, check
      0 errors; not run (T41).
- [x] T38 (S16 W3.2) Custom EQ presets. Route: worker mwk8am8y-2-hwhx,
      then review mwk90yiz-3-j13t (cut by a usage limit) resumed as
      mwkjzzth-1-t35x: "safe to commit". Migration `0032_eq_presets.sql`:
      table `eq_presets` (id AUTOINCREMENT, name, name_key UNIQUE, gains as
      a JSON array, created_at); a table rather than `settings!` so one bad
      row costs one preset and ids stay stable. Names: trimmed, not empty,
      at most 24 characters, unique ignoring case (Unicode), a built-in's
      name refused, an existing name refused (the lab overwrote and
      appended " 2"). Wrong band count refused, out-of-range clamped.
      Apply goes through `set_equalizer_bands`; delete waits for its Undo
      toast, the curve unchanged. Sound tab: user presets after the
      built-ins, "Save as preset…" while Custom, rename / delete from ⋯
      or right-click. Evidence: core 826, shell 23, check 0 errors; not run
      (T41).
- [x] T38b (S16 W3.2) The review's should-fixes: a row with the wrong band
      count must not keep its name taken; a test that the core's and the
      frontend's built-in names match; the name of a preset waiting on its
      Undo; gains stored as f32; `is_unique_violation`. Route: worker
      mwkk6c3m-2-84j4, in parallel with T39. Save and rename run in one
      transaction and replace a row that no longer decodes; a good row
      still refuses its name. RED / GREEN: eq_presets 7. New shell test
      `src-tauri/tests/eq_built_ins.rs` (passes; no RED by design). A
      pending deleted preset's delete runs before a save or rename takes
      its name. Evidence: shell 25, check 0 errors.
- [x] T39 (S16 W3.3) Scope. Route: worker mwkk6cf5-3-mydj. The visualizer
      frame carries `waveform`: 256 points, each the mean of 4 mono samples
      ((L+R)/2, the FFT's window before its taper), about 21 ms at 48 kHz,
      starting at the newest rising zero crossing so a steady tone stands
      still, clamped to -1..1, rounded to 1/1000; zeros without audio.
      Always sent (the session cannot say what a viewer needs): about
      1.5-1.8 KB of JSON a frame at 30 frames a second, estimated, not
      measured. `VisualizerFrame` is hand-typed in `api/visualizer.ts`
      (not ts-rs). Sound tab: Scope between the Equalizer and the Meters,
      72 px canvas, a 1.5 px line with a fading trail, Mono or the song's
      colour under Accents, flat when paused, hidden under reduced motion.
      RED / GREEN: visualizer unit tests 16 + 4 failing, then 20. Android
      does not use the frame. Evidence: core 832, check 0 errors; not run
      (T41).
- [x] T40 (S16 W4.1-W4.3) Delete undo, preview flag, search backdrop.
      Route: worker mwkkwl00-4-fkon (cut by a usage limit with most of it
      written) then mwkv55r6-5-kbfq (verified the disk, finished C3).
      W4.1: `playlistStore.deleteLater`: the playlist leaves every list at
      once, a toast offers Undo, the real delete runs when it closes; an
      open one returns to the index and Undo does not reopen it; a window
      closed while pending keeps it. W4.2: `SearchResult.preview` is true
      only for SoundCloud's `policy: SNIP` (yt-dlp's search has no policy,
      so `mark_previews` makes one API request per search, at most 4 s,
      rows unmarked on failure); RED (compile errors) then GREEN
      soundcloud 14; Android's `discover.rs` builds the record with
      `preview: false`. W4.3: `imageTones(url, seed)` gives an opened
      search result the playlist page's backdrop and Reference 1 fade (no
      Hint glow); an unreadable remote cover gets no backdrop, a missing
      one the gradient's colours. Evidence: core 836, shell 25, check 0
      errors. The parent's full run failed one test,
      `gapless_measurably_shortens_the_handover` (player_progress, a
      timing test; wave 4 touches neither the player nor the engine); run
      alone three times it passed (gapless on 73-76 ms against the 500 ms
      limit, off 154-340 ms): flaky under the full suite's load, listed in
      `odd/later.md`. Not run in the app (T41).
- [x] T41 Tryout: waves 3 and 4. "works good" (L34).
- [-] T24 (S11, L19) **Deferred (L21), listed in `odd/later.md`:** the playlist look values built
      as provisional constants (backdrop, fade and reach, toolbar
      backdrop Hint, glow source, strength and reach, second spot and its
      strength, cover size). The user decides each after trying them;
      until then they stay as built.
- [ ] T9 First tryout with the user, on `bun tauri dev` (P2 committed
      through 441cb84). To judge: tone 3 %; Large 48 / Extra large 60 px
      (with "Toolbar in the bar" the bar is at least 48 px, so Standard
      and Large match there, L7); the four Presence x When scrolling states
      on every page; the pills at 28 px; a short filter result letting the
      toolbar slide down (T10). To check: the player bar's four layouts and
      three sizes, Waveform disabled under Edge, Rhythm with fullscreen
      open and closed, the sidebar's Top / Centered glide, flyout, sort,
      grouping, the row spectrum on hover, window dragging over the bar.

## Log

- L1 User (2026-11-07), verbatim: "ok, we are ready to implement the design
  of the lab in the main app in production, prepare everything so we can
  start in another session". Parent prepared this document and the switch
  inventory from two read-only explorer maps (lab switches; production
  app). No code changed.
- L2 User (2026-11-07) asked, verbatim: "Not everything in the lab will
  ship and in the same way, the lab its a reference after all, but here
  its decision final so we can port it. Also i wanna establish a priority
  so we know what came first so we can try quickly the new design." The
  parent proposed the six `## Port rules` and the order; user, verbatim:
  "yes, i accept. You can start building." Settled: D1 = rule 2 + rule 3
  (decide per phase, defaults win); D2 = commit T1-T2 as one unit; D3 =
  new branch `feature/desktop-ui-port` from `feature/desktop-ui-refresh`;
  D4 = the order under `## Port rules`; D5 = P10, one feature per commit
  in that order; D6 = keep the lab as the playground, frozen during the
  port.
- L3 User (2026-11-07), verbatim: "Just before the start phase 2 we need
  to think the settings and some decisions in that phase".
- L4 User (2026-11-07) on the P2 table, verbatim: "i want the settings the
  appareance UX pleasure and not overwhelmend, but how you can see, the
  settings are very specific and detailed and i wanna keep both or a
  balancing. For example, the height in the title bar , i wanna that field
  configurable for the user. And the tone i dont know how to feel because i
  feel the tone should be constant". Parent proposed the three-layer model:
  layer 1 named options visible in Settings → Appearance; layer 2 the
  exact value under a collapsed "Fine-tune", bound to the same value
  ("Custom" when it matches no name); layer 0 constants. Test: would a user
  notice it daily, and does it depend on their context (screen, DPI,
  eyesight, taste). Title bar height = layer 1 + 2. Tone = layer 0, one
  constant (lab value 3 %), judged at the first P2 tryout. User, verbatim:
  "yeah, i aprove this model, although we need to thinking of the which
  settings are worth to be settings and what settings are worth make it
  constant or remenbered."
- L5 User (2026-11-07) approved Seek replacing `showWaveform` and Sleep
  timer / A-B loop kept as today, then challenged the constants, verbatim:
  "the always presence, when coul be dynamic like in the lab, i need hear
  you justification why that settings should be constant." Parent
  admitted the error: Presence (S41b), Toolbar on scroll (S41c "a
  configuration"), Sidebar direction (S5 "add both as option in the
  settings appareance") and Player Layout / Size (S18 "not in Settings
  yet") are settings. A constant needs one of: a losing option, pure
  tuning, or (not a constant) still undecided. Revised P2 list, layer 1:
  Title bar = Height (+ Fine-tune), Presence, Toolbar on scroll; Sidebar =
  Direction, Sort, Group by type; Player bar = Layout, Size, Seek, Rhythm.
  Remembered: sidebar mode, width. Constant: tone 3 %, Refined controls,
  sidebar control / flyout / spectrum / cache / history / transition /
  Settings at the foot, page toolbar (S34). User, verbatim: "i aprovve,
  but i need more detailed how you will do the settings for the things you
  got wrong".
- L6 (2026-11-07) Workers T6 and T7 were cut by a usage limit with no
  checkpoint; both resumed in their own sessions (mw6ewmlk-1-7sgn,
  mw6ewmlu-2-w7r9). T8 removed "Recently played" per refresh S39c, whose
  reason is the right panel's history; that panel arrives in P6, so the
  parent kept the row until then (otherwise the history view has no way
  in). Known gaps: the S26 spectrum needs a shared visualizer feed; the
  filter's scroll reset un-docks the toolbar (virtual-list `resetKey`
  scrolls to 0; parent fixes it after T6).
- L7 (2026-11-07) T6 report. S5's "and the docked toolbar" was the
  parent's error: refresh S43a (later, decided) tints the Under band only;
  T6 follows S43a. With "Toolbar in the bar" the bar is at least 48 px so
  the docked toolbar fits (refresh S41a), so Standard and Large look the
  same in that mode: a T9 tryout question. Outside T6: the theme and
  activity buttons' hover pill stretches with tall bars; virtual-list
  `scrollMargin` and `scrollToTop` (T10).
- L8 User (2026-11-07) after the first tryout, verbatim: "there's a bug,
  the tooltip when hovering the icons in the sidebar, appears a tooltip
  flash in the top and its very strange, while you fix this, you can tell
  me the decisions for the phase 3, its overall good". Cause: the rail
  label stays mounted and fades out over 110 ms, but its position fell
  back to `top: 0` the moment the pointer left, so it faded at the top.
  Fix: keep the last position as the text already was.
- L9 Parent proposed P3: constants (S34 look, docking, no docked title,
  Dot chips), remembered toolbar choices (sort, view, Show: tags, sort
  detail, letter rail), core A (extend `query_library` with exclude,
  untagged, exact) or B (hide them until P10). User, verbatim: "aprove the
  plan, dot chips as a constant and the letter rail. But i would go with
  core B, i wanna iterate fast". Recorded as S9; T12.
- L10 T12 found two more core gaps under core B: the `Track` binding has
  no date added / last played / play count (so the rows' sort detail has
  no value), and there is no create-tag command (only assign to a track).
  Parent decided per port rule 5 and core B: hide the sort detail and its
  Show checkbox, Enter-to-create and Manage's New tag; both join P10.
- L11 User (2026-11-07) after the library tryout, verbatim: "feels good,
  the list song are not changed though, i suppose its for later. Also, a
  quick fix, the filter bar always should be showing, but responsive in
  screen small then its a icon. While you make the fix, we can go the
  decisions for the right panel". S9 gains the Filter bullet; T14.
- L12 Parent proposed P6 (settings: lyrics background, tabs place, Sound
  place as settings; meters in Fine-tune; width and EQ layer remembered;
  hybrid, 600 px, 0 % tint, mono Sound as constants; the overlay, the
  Details page, the Settings EQ and the sidebar's Recently played row go;
  order Queue, Lyrics, tryout, Details, Sound, tryout; Ctrl+Q / Ctrl+L;
  BPM and custom EQ presets hidden until P10; sleep timer stays in the
  bar and also shows in the Sound tab). User, verbatim: "i aprove the plan
  with exceptions, first the meters, always constant as segments, and the
  EQ Simple, constant too just detailed." Read as: meters constant
  Segments; EQ one constant layer, Detailed only (asked to confirm, it
  matters only for T19). Recorded as S10.
- L13 User (2026-11-07), verbatim: "eq always detailed, the sleep timer
  living in the panel as the lab". EQ Detailed confirmed. The sleep timer
  moves to the panel as in the lab (Queue tab footer, moon status in the
  bar), replacing L5's "Sleep timer / A-B loop kept as today" for the
  sleep timer only; A-B loop stays in Extras. T15b.
- L14 User (2026-11-07), verbatim: "the song list is for later for now".
  The row polish from T14's report is listed in `odd/later.md`.
- L15 Parent: with tabs in the title bar, four tabs need 363 px beside
  the bar's 225 px of buttons, over the 320 px default; options A (380
  default), B (Sound inside Details), C (accept the own row). User,
  verbatim: "i see, the icon of change the icon and put more closer to
  that line separation, that should work?". Parent: tightening saves 10-14
  px of the 43 needed; removing the theme button saves 49 and the theme
  already lives in Settings → Appearance. User, verbatim: "yeah, take the
  theme icon out of the bar, and its now in the settings. That settles?".
  Done: the theme button and the hairline leave the bar (the hairline
  only separated the app's buttons from the window's); the bar's corner
  is 176 px, the lab's budget; four icon tabs fit from 314 px.
- L16 User (2026-11-07) on the Queue and Lyrics tryout (T17), verbatim:
  "im trying and feels good, you can continue". T18 launched.
- L17 T18's worker stopped before editing: the app's "Details page" is
  the "Fill in missing details" review of untagged local files, not the
  playing track; S10's "replaces the Details page" was the parent's error
  in L12. Options: A both in one tab, B the tab is the playing track and
  the review stays a page, C the tab is the review. User, verbatim: "go
  with b". Year, format, plays and date added are not sent by the core:
  hidden until P10 (rule 5).
- L18 T19's first worker was cut by a usage limit before writing
  anything; resumed as mw7b32bn-1-m1ji. User, verbatim: "a thing i wanna
  do the worker, i want the sound tab keeps his own tab as constant. I
  already decided". Sound is always the fourth tab: no Sound setting, no
  Inside Details (T19 C3 dropped); the worker was told mid-run.
- L19 User (2026-11-08), verbatim: "ok, the playlist now. We can now do
  the decisions". Parent proposed P7 (two pages; Blurred, Reference 1,
  Hint, Name, Off, 176 as constants; view and sort remembered; core B;
  page first). User, verbatim: "Ok, i aprovve the plan. But here's some
  exception. All the settings that you say constant, actually ive not
  decided yet. So i cant say its a constant, i wanna do this, build today
  as constant but write down like pending task to decide., the smae
  applies for second spot and cover size or the hint". Recorded as S11
  with T24, the pending decision.
- L20 User (2026-11-08) before the T23 tryout, verbatim: "in the playlist
  the toolbar when its not docked, it stays with the background, but the
  entire list blends with the cover except for the toolbar before
  scrolling. And its awkward, i need the toolbar blends with the cover
  too, and when its docked go to the background and glow and all of
  that". Cause: Reference 1's darker translucent band (70 % surface,
  frosted) at the toolbar at rest. Fix: the band is clear at rest; the
  surface still ramps in over the last 48 px before it sticks, and the
  docked band keeps its surface and the Hint glow.
- L21 User (2026-11-15), verbatim: "i wanna that the pending looks keeps
  deffered for now. What's next?". T24 deferred to `odd/later.md`; the
  T23 tryout was not reported on. Next: P8 Search decisions.
- L22 Parent proposed P8 (S40 as constants; source remembered, kind not;
  recent searches A per visit or B remembered, the last 8; "Played from
  search" and core-dependent marks only with real data). User, verbatim:
  "i will use B, and i aprove". Recorded as S12; T25, T26.
- L23 User (2026-11-15) before the T26 tryout: `bun run tauri dev` failed
  with "[vite] (ssr) Error when evaluating SSR module ... transport invoke
  timed out after 60000ms". Parent's diagnosis on a private port (1499):
  the same commit served in 1 s from a clean worktree, and so did
  fef74f1 (not the port's code); the main checkout hung over 100 s even
  with a fresh Vite cache; with the watcher also ignoring `android/`,
  `design/` and `prototypes/` it served in 1 s. Cause: Vite's watcher
  does not read .gitignore and registered about 55,000 ignored files
  (`design/.lab-shots` ~25k, `android/rust/target` ~17k,
  `design/node_modules`, `prototypes/`), blocking the server on Windows.
  User, verbatim: "yeah do that". Fixed in `vite.config.js`.
- L24 User (2026-11-15), verbatim: "the 25k screenshhots you can delete
  and the fix is working. I tried the search page and its fine for now.
  What's next?". T26 done. Parent deleted `design/.lab-shots` (ignored by
  `design/.gitignore`, nothing tracked, no Edge process using it) and
  proposed P9 adaptive colour; waiting for the user's answer.
- L25 Parent proposed P9 (S45 layers 1 and 2, no layer 3; setting Off /
  Accents / Accents + Ambient, default Accents, Intensity in Fine-tune;
  per-element switches and the 700 ms transition constant; a grey cover
  behaves like Off; no core work). User, verbatim: "i aprove the plan for
  p9. And i aprove the grey cover". Recorded as S13; T27, T28.
- L26 User (2026-11-15) after the adaptive colour build, verbatim: "ok.
  we can start with the decisions". Parent listed the 17 hidden features
  in four waves: (1) track facts, create a tag, playlist duration and last
  played, tag Exclude / Untagged / Exact; (2) pins, descriptions, per-play
  history, likes (migrations, high risk); (3) sleep end of queue + fade,
  custom EQ presets, scope, EQ compare / headroom, real BPM; (4) imported
  playlist sync, undo for deleting a playlist, a real 30 s preview flag,
  the opened search result's backdrop. Asked scope, order, and a
  read-only review per migration. User, verbatim: "i accept the
  verification and and i will do some exceptions, but the exceptions will
  be when we reach that. For now i aprove the wave 1". Recorded as S14.
- L27 User (2026-11-16), verbatim: "everything good. Now for wave 2, pin
  and descriptions i aprove. But what you mean per-play history. And what
  about the likes, in a perspective UX the likes is useful in something.
  because in my perspective, if a song it is in the library its because
  you like it. Wouldn be redundant add a like option? Or im missing
  something". Parent: per-play history is one row per play (today only
  last_played and play_count per track); likes are redundant with the
  library, a Favourite tag or a pinned playlist covers "favourites";
  recommended dropping likes and turning the heart into "In your
  library". User, verbatim: "i aprove the per-play history and the likes
  turns instead \"In your library\". So you can start". Recorded as S15.
- L28 T34's first worker was cut by a usage limit before writing
  anything; resumed as mwjq3kin-1-6edk. User, verbatim: "the limit was
  hit, so i need you resume the work. Also, the descriptions in exports
  for now its deferred". Descriptions in exports listed in
  `odd/later.md`.
- L29 User (2026-11-16) on wave 3, verbatim: "The BPM keeps deffered, and
  the EQ compare too, now the custom EQ presets and the sleep timer stay.
  But i dont understand the scope, what you mean with that". BPM and EQ
  Compare / headroom listed in `odd/later.md`. Wave 3 keeps custom EQ
  presets and the sleep timer's end of queue + fade; the scope waits for
  the user's answer after the parent explains it. The wave 2 tryout (T36)
  was not reported on.
- L30 Parent explained the scope (the waveform drawn live; needs the core
  to send raw samples; decorative; recommended deferring). User,
  verbatim: "ok, i decide scope stays too. And before we continue, you can
  tell me the wave 4?". Wave 3 = custom EQ presets, sleep end of queue +
  fade, scope.
- L31 Parent explained wave 4 (#14 sync: high risk, needs a design;
  #15 delete undo the way tags do, no migration; #16 a real preview flag
  from SoundCloud's policy; #17 the search result's backdrop) and
  recommended deferring #14. User, verbatim: "Ok, this is my decision.
  #14 its deferred and everything else stays. So we have the wave 3 and
  this wave 4 in combination so we can say the migrations its like 80-90%
  complete right?". Recorded as S16; T37-T41.
- L32 The parent launched T37 without being told to start (mwjsj6fg-6-d7va).
  User, verbatim: "wait i dont say start". Cancelled before it wrote
  anything (the working tree unchanged). Settling what a wave holds is not
  a go-ahead: wait for the user to say start.
- L33 User (2026-11-17), verbatim: "start now". Waves 3 and 4 start, one
  task at a time (each regenerates the bindings): T37, T38, T39, T40. T37
  resumed in its own session.
- L34 User (2026-11-17), verbatim: "i tried everything and works good. So
  the migration to the new UI its basically 80-90% done right? What are
  the things we left?". T36 and T41 done. Parent's answer: everything
  planned is built and tried; what is left is the deferred list in
  `odd/later.md` (song rows, the playlist page's look values, playlist
  sync, BPM, EQ compare / headroom, descriptions in exports, the flaky
  gapless test), Android not showing the new features, the reviewers'
  non-blocking notes, and delivery (push, PR, merge: the user's call).
- L35 User (2026-11-17), verbatim: "im going to continue in another
  sessions, so write down the defers so another session can catch up the
  pending. And merge this port to main since its ready". Parent wrote the
  deferred work into `odd/later.md` ("Desktop UI port": Android, the
  reviewers' notes, the light theme, plus the earlier items) and a new
  `## Resume here`, then fast-forwarded `main` to the port (the repository
  has no merge commits; the merge also brings the lab's 13 commits from
  `feature/desktop-ui-refresh`, the port's base). Not pushed.
