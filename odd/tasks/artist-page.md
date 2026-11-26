# Online artist page

The artist page opened from Search (YouTube Music, SoundCloud, plain YouTube
channels) becomes easy to browse: popular songs, albums and singles, newest
first, instead of one flat list. Design first, then the core, then the page.

## Specs

- **S1 The problem.** User: "I enter to a artist online and i wanna look for
  more songs. Usually its a flat list but its difficult to navigate, where his
  more popular tracks, the most viewed, or tracks order by albums, or by date.
  Something i wish a page more similar like in spotify or something. Im not
  talking about the playlist in automatic". Scope: the artist page opened from
  Search, not automatic playlists.
- **S2 Providers.** All three: YouTube Music artists, SoundCloud artists, plain
  YouTube channels. Each shows the sections its provider can give.
- **S3 Design first, three directions.** User: "i wanna design in the canvas
  with different aproachs. Thats because i dont want simply spotify look, its
  more like the best in terms for UX while stay clean, so three different
  directions in the design could help me to choose".
- **S4 Build.** After the user picks a direction: the core fetches the
  sections per provider, and the page shows them. Details follow the chosen
  design.
- **S5 Chosen: Tabs.** User handoff: "Implement the design artboard
  design/artist-page/02-tabs.html ... Title: Tabs. Tradeoff: Deepest
  browsing: every kind of content gets its own full, sortable view; anything
  past Overview costs a click and the other tabs are out of sight". The
  artboard is the visual spec (not copied verbatim): header, then tabs per
  provider:
  - YouTube Music: Overview / Songs / Releases / Videos.
  - SoundCloud: Overview / Tracks / Albums / Playlists.
  - YouTube channel: Overview / Uploads / Releases (only when the channel
    has one) / Playlists.
  - Songs (Tracks, Uploads): a full list with a sort (Popular, Newest,
    Oldest, A-Z, By release; a sort the provider cannot give is disabled
    with its reason) and the existing filter.
  - Releases, Albums, Playlists: a grid of cards; one opens like a
    playlist, and Back returns with scroll and focus kept.
  - Each tab loads on its own; a slow one shows placeholders.

## Tasks

| ID | Specs | Route | Commit |
|---|---|---|---|
| T1 | S1-S3 | worker (design) | this commit |
| T2 | S2, S4, S5 | worker (core, Rust) | |
| T3 | S4, S5 | worker (page), after T2 | |

## Log

- **L1** (2026-11-25) User: "now its lookin good. Now i want to do a rework and
  a thing in concrete. The looks for artist page online. This is a issue its
  happening with me right now. I enter to a artist online and i wanna look for
  more songs. Usually its a flat list but its difficult to navigate, where his
  more popular tracks, the most viewed, or tracks order by albums, or by date.
  Something i wish a page more similar like in spotify or something. Im not
  talking about the playlist in automatic, you get me right?"
- **L2** Exploration: today the page is one flat list of up to 200 uploads in
  yt-dlp's order (`core/src/collections.rs` `expand_collection`,
  `MAX_EXPANDED` 200), no sort, sections, paging or cache. YouTube rows carry
  view counts but no upload date or album; SoundCloud rows carry no play count.
  Not reached yet: YouTube Music `youtubei/v1/browse` (Top songs, Albums,
  Singles & EPs, Videos, Fans also like); SoundCloud `api-v2` toptracks,
  albums, playlists; YouTube channel `/releases` or `/playlists`. yt-dlp calls
  cost seconds each; HTTP calls are fast.
- **L3** User chose all three providers (S2) and design first with three
  directions (S3).
- **L4** (2026-11-25) T1 design: `design/artist-page/` with three artboards,
  each with a Provider switch (YouTube Music / SoundCloud / YouTube channel)
  and a slow-section loading state: `01-sections.html` (Sections: Popular,
  Releases shelf with a filter, More like this), `02-tabs.html` (Tabs:
  Overview, Songs with sort and filter, Releases, Videos or Playlists),
  `03-one-list.html` (One list, many lenses: Popular · Newest · By release
  and a strip of release covers). Waiting for the user's choice.
- **L5** (2026-11-25) The user chose `design/artist-page/02-tabs.html`
  (Tabs) through the canvas handoff; `01-sections.html` and
  `03-one-list.html` stay as alternatives. Work moves to branch
  `feat/artist-page` (from `feat/rhythm-columns`).
