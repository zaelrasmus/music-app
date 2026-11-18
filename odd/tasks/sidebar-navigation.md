# Sidebar navigation: two modes, no toggle, back and forward

The sidebar loses its hidden mode and its title bar toggle; the title bar
gains back and forward arrows above the sidebar. Branch `feat/sidebar-navigation`.

## Specs

- **S1 Hidden mode goes.** User: "also i the mode where the sidebar its
  completely hidden its useless in this point." Agreed: the sidebar has two
  modes, expanded and icons; Ctrl+B switches between them; Settings →
  Appearance → Sidebar offers Expanded and Icons only; a saved "hidden"
  setting loads as icons.
- **S2 The toggle goes.** User: "That icon is very off" and "Actually, the
  toggle icon its not longer neccesary, the user can colapse the sidebar
  directly with the mouse right?" Agreed: the title bar's sidebar toggle is
  removed. Collapsing stays on the resize edge (drag), Ctrl+B and Settings.
  Resting the pointer on the edge for about a second shows a label: "Drag to
  resize · Ctrl+B" expanded, "Drag to expand · Ctrl+B" in the rail.
- **S3 Back and forward.** User: "And i thinking about add pointers for
  previous page or next page. I feel like something like that its missing in
  my app, but example, when i enter a playlist and i want to go back to the
  playlist page." and "In sidebar icons mode there's less space for the arrow
  and the sidebar toggle, and if you need to put the arrows in the title bar
  with the content, could destroy our design." Agreed:
  - Two arrows, 24px halves of one 48px control, in the title bar above the
    sidebar column, centred over the icon column in the rail and at the same
    place expanded; never over the page. Their look follows L11.
  - Also the mouse's side buttons and Alt+← / Alt+→.
  - A step is a change of view or opening (or closing) a playlist; searching,
    sorting, filtering and scrolling are not steps. Views keep their state.
  - A new step after going back clears forward. A step to a deleted playlist
    is skipped. An arrow with nowhere to go stays in place, dimmed.
  - No "← Playlists" link inside the playlist page.
- **S4 Playlists from a playlist.** Check whether clicking Playlists in the
  sidebar while a playlist is open leaves the user on that playlist; if so,
  it opens the list of playlists.
- **S5 Docs.** The docs describing the toggle, hidden mode and "not
  back-buttonable" match the new behaviour.

## Tasks

| ID | Specs | Route | Commit |
|---|---|---|---|
| T1 | S1, S2 | inline | `2461656` |
| T2 | S3, S4 | worker (context backstop) | `ef77f8c` |
| T3 | S5 | inline | this commit |

## Log

- **L1** (2026-11-17) User: "The next thing i wanna talk about its the top of
  sidebar. That icon is very off, also i the mode where the sidebar its
  completely hidden its useless in this point. And i thinking about add
  pointers for previous page or next page. I feel like something like that
  its missing in my app, but example, when i enter a playlist and i want to
  go back to the playlist page. You get me? First, analyze this in UX terms"
- **L2** User: "i aprove you recomendations, but i have a doubt. In sidebar
  icons mode there's less space for the arrow and the sidebar toggle, and if
  you need to put the arrows in the title bar with the content, could destroy
  our design. You have a way to surpass this or its neccesary make
  sacrificies?" Answer: the toggle only lived in the title bar because of
  hidden mode; the arrows go above the sidebar as a 56px pair.
- **L3** User: "i have one thing in mind, Actually, the toggle icon its not
  longer neccesary, the user can colapse the sidebar directly with the mouse
  right? What you think?" Agreed, with a hover label on the edge.
- **L4** User: "yeah, i approve the changes"
- **L5** Before this feature, the earlier rail option, pin badge and
  Recently played row were committed on this branch as `aa276eb`.
- **L6** T1 done (`2461656`): `SidebarMode` is `expanded | icons`,
  `sidebar.toggle()` replaces `cycle()`/`reveal()`, the title bar toggle and
  page-header's `TOGGLE_END` are gone, the edge label lives in
  `app-sidebar.svelte` (`edgeEnter`/`edgeLeave`, `tipX`). `npm run check`: 0
  errors (3 old warnings in track-row and virtual-list).
- **L7** Design for T2, from exploration:
  - S4 is real: `playlistsClick` (`src/components/app-sidebar.svelte`) calls
    `nav.go("playlists")` without `playlistStore.close()`, and
    `playlists-panel.svelte` renders the open playlist while
    `playlistStore.open` is set, so the user stays on the playlist.
  - A place is `{ view, playlist }`, with `playlist` the open playlist id only
    while `view === "playlists"`, else null. Record a step when the place
    changes, observed in one `$effect` (e.g. in `+layout.svelte`), not by
    hooking `openPlaylist`: `reloadOpen`/`refreshOpen`/transfer re-open the
    same id and must not count. `openPlaylist` sets `open` only after an
    await, so add a synchronous intent id (set at the start of
    `openPlaylist`, cleared by `close()` and on failure) and observe that;
    then `nav.go("playlists")` + `openPlaylist(id)` in one tick is one step.
  - Back/forward apply a place: `nav.go(view)`, then for `playlists` open or
    close the playlist as needed; the observer must not record that as a
    new step. Skip places whose playlist no longer exists. Cap the stacks
    (about 50).
  - Input: Alt+Left/Alt+Right in `+layout.svelte`'s `shortcut()` before the
    `typing` guard (beside Ctrl+B); mouse buttons 3 (back) and 4 (forward)
    on `mouseup`, with `preventDefault`. `provider-search.svelte` already
    handles Alt+Left and button 3 on an opened artist/collection page
    (`providerSearch.opened`, `back()`): one Back for the user. While search
    shows an opened page, Back (keys, mouse, title bar arrow) is its
    `back()`, otherwise the history; the two must never both fire.
  - Title bar (`src/components/titlebar.svelte`): the arrows are the first
    flex child, where the toggle was, `pointer-events-auto`, two 28px
    buttons (56px) centred over the 60px rail and at the same x expanded;
    hover pill as the old toggle's (28px tall); `aria-label`/`title`
    "Back (Alt+←)" and "Forward (Alt+→)"; disabled and dimmed with
    nowhere to go. The header has `pl-1`: check the centring.
  - `src/lib/nav.svelte.ts`'s comment "Nothing in this app is linkable or
    back-buttonable" changes to describe the history.
- **L8** T2 done (`ef77f8c`) by a worker: `src/lib/back-forward.svelte.ts`,
  `playlistStore.openId` (a stale load is now ignored), the observer in
  `+layout.svelte`, the arrows in `titlebar.svelte`, provider-search's own
  Alt+Left/button-3 handlers moved into the one Back. S4 fixed in
  `playlistsClick`. `npm run check`: 0 errors, the 3 old warnings. Not run
  in the app: the arrows' look, the side buttons on real hardware. Known
  edges: a failed open leaves a step back to it; Alt+arrows also navigate
  with a dialog open; Playlists closes an open playlist from any view.
- **L9** T3: `design/REPLICATION.md` notes the app has no hidden mode or
  toggle; `odd/tasks/desktop-ui-port-switches.md` is a lab snapshot (as of
  `d8593a7`) and stays as it was; the design lab keeps three modes.
- **L10** Independent verify (Risk: item 6): S1-S5 pass, nothing blocking,
  `npm run check` 0 errors. Fixed two of its non-blocking findings: Alt+←/→
  no longer also navigates when a focused control (seek bar, waveform,
  splitter, tabs) already used the arrow (`defaultPrevented`), and
  `reloadOpen` no longer re-opens the shown playlist while another is
  loading. Left as they are: a failed open clears forward; the edge label
  keeps its text if the mode changes while it shows; a stale load still
  ends `loading` (as before).
- **L11** User, with screenshots of the first arrows: "its overall good, But
  the looks with the arrows icons its very very very off". A tinted box with
  chevrons followed; user: "here's the looks, to be honest im not sure.
  Especially when the sidebar is expanded", then: "I wanna have another idea,
  more creative. Looking in discord for example, i can see the arrows are
  more thin and rectangle." Now: thin, wide arrows drawn in the title bar
  (18x12, stroke 1.5, small head), bare, `text-foreground/60`, hover full
  colour and a 2px nudge the way the arrow points (motion-safe), unavailable
  `text-foreground/20`. User: "for now im satisfied with the looks";
  committed as `4a3bbd5`. Each half is a 24x28 hit target (was 28px by the
  bar's height); independent verify: nothing blocking.
- **L12** User: "btw the sidebar in mode icons i wanna also show all the
  playlist with the pins playlist." That was the Rail playlists setting
  (`aa276eb`); user: "Ok, but that option is redundant with other settings
  dont you think?", then "yeah, do it". Rail playlists goes: Top's rail
  follows Show playlists and Sort playlists, ungrouped (`menuSpec` with
  `grouped: false`); a saved `sidebarRailPlaylists` is ignored. The pin
  badges show whenever the rail lists all.
