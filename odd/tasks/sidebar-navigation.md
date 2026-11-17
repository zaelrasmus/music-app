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
  - Two arrows, 28px each (56px), in the title bar above the sidebar column,
    centred over the icon column in the rail and at the same place expanded;
    never over the page.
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
| T1 | S1, S2 | inline | |
| T2 | S3, S4 | inline | |
| T3 | S5 | inline | |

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
