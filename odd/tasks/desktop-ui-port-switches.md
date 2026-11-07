# Lab switch inventory (for desktop-ui-port)

Every look choice in the design lab (`design/`), as of commit d8593a7 on
`feature/desktop-ui-refresh`. Use it to settle D1 in
`odd/tasks/desktop-ui-port.md`: for each row, keep the lab default, pick
another option, or (user-setting candidates only) ship it as an app setting.

**Kind**
- **look:** a design choice to settle once; it ships as a constant.
- **user-setting candidate:** could plausibly be an app preference.
- **stage-only:** simulates the OS or desktop; never ships.
- **test-only:** a screenshot aid; never ships.

**Spec** points at `odd/tasks/desktop-ui-refresh.md` `## Specs`.

**Caution about defaults:** stores hold the defaults, but a saved
`localStorage` value overrides them, so a lab that has been used may not
show these.

## Title bar

**Stores:**
- `design/src/stages/desktop/desktop-settings.svelte.ts` (height)
- `design/src/screens/desktop/library/library.svelte.ts` (presence, scroll, tone)
- `design/src/screens/desktop/panel/right-panel.svelte.ts` (place)

**Lab section:** `TitlebarLabSection.svelte`

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Height | 36-72 px; grows to fit a docked toolbar | 36 | `titlebarHeight` | S41a | user-setting candidate |
| Title bar presence | always / dynamic | always | `barPresence` | S41b, S42a, S42c | look |
| Toolbar on scroll | bar / below | bar | `toolbarOnScroll` | S41c | look |
| Toolbar tone | 0-8 % (Under the bar only) | 3 | `barTone` | S42b, S43a | look |
| Right panel place | bar / card | bar | `rightPanelPlace` | S41d | look |

**Decided:**
- S41e: the custom bar only.
- S43a: the tone tints the Under band only.
- S42a: Dynamic shows the bar only once the toolbar is stuck.
- S42c: with Always, the title sits 24 px below the bar.
- S41f: every page behaves the same.

## Library page

**Store:** `design/src/screens/desktop/library/library.svelte.ts`. The other
pages read it through `pageLook`.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Title (on scroll) | scroll / fold / fixed | scroll | `libTitle` | S30a | look |
| Toolbar size | 36 / 32 / 28 | 28 | `libSize` | S33a, S34a | look |
| Corners | pill / soft 10 / rounded 8 | rounded | `libCorners` | S33b, S34b | look |
| Style | outline / filled | filled | `libStyle` | S34b | look |
| Labels | full / compact | compact | `libLabels` | S34c | look |
| Filter | field / button | button | `libFilter` | S34d | look |
| Docked name | on / off | on | `libDockedName` | S34e | look |
| Tag chips | dot / tinted | dot | `libTagStyle` | S29f | look |
| Letter rail | on / off | on | `libRail` | S29h | user-setting candidate |
| Rows: show tags | on / off (View menu) | on | `libRowTags` | S30c | user-setting candidate |
| Rows: show sort detail | on / off (View menu) | on | `libRowDetail` | S30c | user-setting candidate |
| Sort | auto / title / artist / dateAdded / duration / lastPlayed / playCount | dateAdded | `libSort` | S29b | user-setting candidate |
| Direction | asc / desc | the sort's natural one | `libDir` | S29b | user-setting candidate |
| View | flat / artist / album | flat | `libView` | S29c | user-setting candidate |

**Test-only:** `libQuery`, `libTags`, `libMatch`, `libTagsOpen`, `libManage`,
`libScroll`.

**Decided:**
- S34: the filled / compact / button / 28 px / 8 px set is the user's
  reference.
- L53: Play stays white.
- S30a: with the toolbar In the bar, the title scrolls away.

## Playlist page

**Stores:** `design/src/screens/desktop/playlist/playlist-page.svelte.ts` and
`covers.svelte.ts`. The toolbar and title follow the Library table.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Backdrop | off / tint / colour / blur | blur | `plBackdrop` | S36a, S37a | look |
| Toolbar backdrop | neutral / hint / backdrop | neutral | `toolbarBackdrop` | S43b | look |
| Glow strength | 6-60 % (Hint) | 24 | `glowStrength` | S43c, L94 | look |
| Glow reach | 150-400 px (Hint) | 260 | `glowReach` | S43c | look |
| Glow source | cover / name (Hint) | name | `glowSource` | S44a | look |
| Second spot | off / play / tools (Hint) | off | `glowSpot` | S44b | look |
| Spot strength | 6-60 % | 18 | `spotStrength` | S44b | look |
| Fade into list | header / partway / ref1 / list | ref1 | `plFade` | S36b, S37 | look |
| Reach into list | 120-720 px (Reference 1) | 320 | `plReach` | S37b | look |
| Cover size | 176 / 232 | 176 | `plCover` | S36e | look |

**Test-only:** `plCovers` (artwork / gradient; real covers come from the app),
`plEmpty`.

**Decided:**
- S36b / S37b: Reference 1 + Blurred cover are preferred.
- L95: the user liked Hint ("feels so right"), but the default is still
  Neutral (see D1).

## Playlists index

**Store:** `design/src/screens/desktop/playlists/playlists-index.svelte.ts`.
No lab section.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| View | grid / list (saved) | grid | `plsView` | S38a | user-setting candidate |
| Sort | recent / plays / name / created (saved) | recent | `plsSort` | S38a | user-setting candidate |
| Kind filter | all / mine / imported / automatic | all | `plsKind` | S38a | user-setting candidate |

**Test-only:** `plsQuery`, `plsNew`, `plsEmpty`.

## Search

**Store:** `design/src/screens/desktop/search/search.svelte.ts`.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Source | ytmusic / youtube / soundcloud (remembered) | ytmusic | `searchSource` | S40b | user-setting candidate |
| Kind | track / playlist / artist | track | `searchKind` | S40c | user-setting candidate |

**Test-only:** `searchQuery`, `searchOpen`, `searchError`, `searchSlow`.

**Decided:**
- S40a: one source and one kind per request; no "All".
- S40e: the cache is per source + kind + query.
- The 450 ms debounce is a constant.

## Sidebar

**Store:** `design/src/screens/desktop/sidebar/sidebar.svelte.ts`.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Direction | continuity (Top) / calm (Centered) | continuity | `sidebarDirection` | S5 | user-setting candidate |
| Mode | expanded / icons / hidden | expanded | `sidebar` | S5 | user-setting candidate |
| Control model | cycle / split | cycle | `sidebarControl` | S5 | look |
| Flyout opens on | hover / click | hover | none | S5 | look |
| Show | pinned / all | pinned | `sidebarShow` | S5 | user-setting candidate |
| Sort | recent / plays / name / created / pins | pins | `sidebarSort` | S5 | user-setting candidate |
| Group by type | on / off (Show all) | off | `sidebarGroup` | S5 | user-setting candidate |
| Spectrum | hover / always | hover | `sidebarSpectrum` | S26 | look |
| Settings placement | foot / list | foot | `sidebarSettings` | S39a | look |
| Cache meter | near / always | near | `sidebarCache` | S39b | look |
| History in sidebar | on / off | off | `sidebarHistory` | S39c | look |
| Transition | 120-500 ms | 240 | none | S5 | look |
| Width | drag 176-380 px | 236 | none | S5 | user-setting candidate |

**Test-only:** `sidebarPins`, `cacheUsed`, `openPlaylist`.

**Decided:**
- S5: the sidebar choices go in Settings → Appearance.
- S6: deferred (`odd/later.md`).

## Right panel (Queue, Lyrics, Details, Sound)

**Stores:**
- `design/src/screens/desktop/panel/right-panel.svelte.ts`
- `panel/sound/sound.svelte.ts`
- `panel/lyrics/lyrics-tools.svelte.ts`
- `design/src/data/equalizer.svelte.ts`

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Behaviour | docked / floating / hybrid | hybrid | `rightPanelMode` | S7 | user-setting candidate |
| Min content width (hybrid) | 480-800 px | 600 | none | S7 | look |
| Lyrics background | spotlight / mono / cover / plain | spotlight | `rightPanelLyricsBg` | S11, S17 | user-setting candidate |
| Sound colour | mono / cover (adaptive overrides) | mono | `rightPanelSoundColour` | S23a | look |
| Sound lives in | tab / details | tab | `rightPanelSound` | S24c | look |
| Meters | segments / lines | segments | `rightPanelMeters` | S24d | look |
| Queue/Details tint | 0-10 % | 0 | `rightPanelTint` | S15 | look |
| Width | drag 280-480 px | 320 | none | S7 | user-setting candidate |
| EQ layer | Simple / Detailed (remembered) | Simple | `eqDetailed` | S28b | user-setting candidate |

**Test-only:** `rightPanel`, `rightPanelSoundOpen`, `rightPanelQueue`,
`lyricsTrack`, `lyricsPicker`, `lyricsRomanised`, `historyQuery`.

**Decided:**
- S7: hybrid.
- S17: both lyrics backgrounds stay.
- S24c: both Sound placements stay.
- S24d: both meter styles stay.
- S23a: Mono.
- S27: the output device stays in Settings.

## Player bar

**Store:** `design/src/screens/desktop/player-bar/player-bar.svelte.ts`. The
Rhythm switch also drives the row backdrop and the sidebar spectrum.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Layout | classic / inline / edge / split | classic | `playerLayout` | S18, S19 | user-setting candidate |
| Size | compact 64 / default 78 / large 96 | default | `playerSize` | S18 | user-setting candidate |
| Controls | refined / current | refined | `playerControls` | S19, S20 | look |
| Seek | line / waveform | line | `playerSeek` | S21 | user-setting candidate |
| Rhythm | off / subtle / strong | subtle | `playerRhythm` | S22, S25d | user-setting candidate |

**Test-only:** `playerShuffle`, `playerRepeat`.

**Decided:**
- S18: "Lab switches only; not in Settings yet".
- S19: Refined is the default.
- S20: the control order is fixed.
- S22: Subtle is approved.

## Adaptive colour

**Store:** `design/src/screens/desktop/adaptive.svelte.ts`.

| Setting | Options or range | Lab default | URL param | Spec | Kind |
|---|---|---|---|---|---|
| Level | off / accents / ambient | accents | `adaptive` | S45f | user-setting candidate |
| Intensity | 0-100 % | 100 | `adaptiveIntensity` | S45f | user-setting candidate |
| Transition | 0-1500 ms | 700 | `adaptiveFade` | S45e | look |
| Seek bar / Volume / Playing bars / Lyrics spotlight / Sound tab | on / off each (Accents) | on | `adaptiveSeek` ... `adaptiveSound` | S45b | look |
| Player bar wash / Panel tint | on / off each (Ambient) | on | `adaptiveBarWash`, `adaptivePanelTint` | S45c | look |

**Test-only:** `adaptiveGrey`.

**Decided:**
- S45f: the app setting is Level + Intensity; the per-element toggles and
  the transition are lab-only.
- S45d: Layer 3 stays neutral.
- Open (T49): a grey cover gives a solid white seek, while Off gives 55 %.

## Stage-only (never ships)

- wallpaper, taskbar
- material + tint + blur
- window size presets, maximized
- extra windows
- `theme` (forced per visit)
- `stage`, `panel`

S41e: the stage overlays only the caption buttons; the app draws its own bar.
