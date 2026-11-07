# Feature: desktop-ui-port

Bring the desktop design approved in the lab (`design/`, feature
`desktop-ui-refresh`) into the production app (`src/`, `src-tauri/`).

**Status:** prepared 2026-11-07. No code yet. Start with `## Resume here`.

## Resume here (handoff, 2026-11-07)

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

## Decisions needed (ask one at a time, then record in `## Log`)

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

- [ ] T1 (S1, D1-D6) Settle the decisions with the user, one question at a
      time; record each in `## Log`. Route: parent.
- [ ] T2 (D2) Commit or drop the uncommitted T1-T2 app changes. Route:
      parent.
- Further tasks are written per phase once D4 is settled.

## Log

- L1 User (2026-11-07), verbatim: "ok, we are ready to implement the design
  of the lab in the main app in production, prepare everything so we can
  start in another session". Parent prepared this document and the switch
  inventory from two read-only explorer maps (lab switches; production
  app). No code changed.
