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
| T2 | S2, S4, S5 | worker (core, Rust) | `4951079` |
| T3 | S4, S5 | worker (page), after T2 | `447f446` |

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
- **L6** (2026-11-26) T2 done (`4951079`): `core/src/artist_page.rs` and seven
  commands (`artistSource`, `artistOverview`, `artistSongs`, `artistVideos`,
  `artistReleases`, `artistPlaylists`, `openRelease`; wrapper
  `src/lib/api/artist-page.ts`). YouTube Music: one `youtubei/v1/browse`
  for the overview (~0.6 s), Top songs see-all with continuations, album
  browse. SoundCloud: api-v2 toptracks, tracks, albums,
  playlists_without_albums. YouTube channel: yt-dlp `/videos` (approximate
  dates), `/releases`, `/playlists` (~2.7 s each). Tracks are
  `CatalogTrack` (`SearchResult` plus `release`). Sorts per list with
  reasons. Tests: `cargo test -p music-core -j 2` all pass (759 lib, 12
  integration files), `cargo check -p music-app`, `npm run check` 0 errors.
  Follow-ups: list the new binding roots in `contract.rs`; widen
  `searchYtMusic` in `src/lib/api/providers.ts` to `CatalogTrack[]`.
- **L7** (2026-11-26) T3 done: the Tabs page in the app. Store
  `src/lib/artist-page.svelte.ts` (`ArtistPage`: `artistSource`, then the
  overview, then Songs in the background; every other tab on its first
  visit; per-tab `Section` with its own error and Retry, load more by
  `continuation`; sort, filter and By release groups computed on the page,
  `shown` being exactly the visible order). `providerSearch` opens every
  artist there (`openArtist`), keeps `opened` on the artist's collection so
  the app's Back steps out one level, opens cards with `openRelease` as the
  existing opened-collection view ("Album on YouTube Music", Back "to
  <artist>"), keeps a trail of artists for Fans also like, and plays lists
  as shown (`playFrom`, `playList`, `shuffleList`, bulk save kept);
  playlists from Search are unchanged. Components in `src/components/artist/`:
  tabs (ARIA tablist, arrows, Home/End, counts, "…" loading), Overview
  (popular, latest release or upload, releases, playlists, videos, Fans
  also like, "All …" switching tab), Songs (sort menu with reasons, the
  filter, release-or-date cell, By release heads with Play and Open, More,
  the capped notice), grids (cards with a play corner; release pills;
  16:9 videos), placeholders and errors. `provider-search.svelte` keeps each
  tab's scroll, and the page's scroll and focus across an opened release.
  `search-row` gained `cell` and `noun`, `result-title` `kindLine` and
  `backTo`; YT Music search rows show their album; `searchYtMusic` returns
  `CatalogTrack[]`. `npm run check` 0 errors, the 3 old warnings. Not run
  in the UI.
- **L8** (2026-11-26) User, after trying the page: "i tried and its good.
  Good job". No independent verify was run (the user had asked to hold
  them, and chose to try it instead). Feature closed.
