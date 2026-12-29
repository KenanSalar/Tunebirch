# Plan: a Home page (#235, from #233)

Status: approved, Phases 1 to 4.5 built, Phase 5 open. Each phase waits for its own go and is ticked here
in its own change. The files and lines below hold at `8c45ab28`,
Phase 4.5's at `4ddef2eb`. They were read, and the queries were timed.

- [x] Phase 1: albums by date added
- [x] Phase 2: the page, its switch and the four rows
- [x] Phase 3: menus, picking and headings
- [x] Phase 4: hiding rows, and the measurements
- [x] Phase 4.5: playing from Home, what its rows hold, and pins
  - [x] A: what the rows hold, the play button and the arrows (steps 1 to 7)
  - [x] B: songs as compact lists (steps 8 and 9)
  - [x] C: pins (steps 10 to 13)
  - [x] D: measured again (step 14)
- [ ] Phase 5: Tests

All of it ships in one PR, which you open once every phase has landed on `feat/home-page`. Phase 1 is
useful without the rest.

## Context: what changes for the user

Today picking something to play starts with a search or a sort. Recently Played lists songs only,
nothing shows the albums played or added last, and the Albums tab sorts by name, year or artist.

After Phase 1, the Albums tab also sorts by date added, newest first on the first click.

After Phases 2 to 4:
- **Home** stands above Favorites in the sidebar, and a switch in Settings takes it away.
- Home shows up to four rows of 15 covers: Jump back in, Recently added, Most played, and Favorites
  you haven't played lately.
- An album opens, a song plays with its row queued, and a right-click brings the usual menu.
- A row's heading opens the full page behind it. Each row can be hidden in Settings.

After Phase 4.5:
- An album plays from its cover on hover, and arrows page through a row.
- Songs are compact lists, so they no longer look like albums and more of them fit.
- A new row brings back albums you haven't played, other ones each day.
- Albums, artists and playlists can be pinned to the top of Home.

What keeps working: the other pages and their order, the page Tunebirch opens on, Search's and an
artist's rows of cards, and Radio's switch. With Home off, two things differ: the new sort, and
Browse's Library Folders button, which gives up the house icon.

## Does it fit, and is the issue correct?

It fits. Everything comes from the library's own database, so it needs no account and no network, and it
runs no query and holds no cover while it is off. Only Phase 4.5's pins need a migration. The two album
rows are what Tunebirch lacks. Most of the issue holds up; these points need correcting or adding:

| Issue says | What the source says |
|---|---|
| Favorites, "the longest unheard first" | With few favorites that shows a song played an hour ago. With imported ones, the never played come first and the same 15 stay until you play them. It needs a cutoff and an order for the never played (Decisions) |
| "The right-click menu is the one these cards have everywhere else" | `HorizontalCardStrip` has no menu, no picking and no play count. Only the grids' `CardCell` does. Phase 3 brings it to the strip |
| Its heading opens "Most Played" | That is a tab of Recently Played, not a page, so the heading has to pick the tab too |
| "The Albums tab sorted by date added" | A new sort starts ascending (`callbacks/mod.rs`, `next_sort`), so the first click would show the oldest. And `SortPillRow` can only mark three pills as sorted |
| "The only thing that changes is the new sort", and one of two house icons has to change | Both can't hold. Browse's button changes, switch or not |
| Try "the switch turned off while Home is open" | It can't happen: Settings is a page itself. What can is going Back to Home afterwards |
| (missing) | **"Home" is already translated as the keyboard's key**: "Pos1" in German, "Début" in French, "Inizio" in Italian. The page would carry that name |
| (missing) | **Back can land on a page that is switched off.** An artist opened from Radio remembers Radio, and `radio::disable` doesn't clear it, so Back selects a page nothing draws. Every album opened from Home would do the same |
| (missing) | **A play counts when a song ends**, not when it starts (`transport.rs:260,310,334`). An album whose first song you stop isn't in Jump back in |
| (missing) | **After a first scan every album ties.** 4,752 of the large library's 4,847 albums share one date, so the tie-break is the order people see |

"Wants checking on a large library": done, on a copy of the 51,025-track library held in memory, with
30,629 songs marked played and 5,125 favorites. SQLite's own shell ran it, without the app's collation.

| Row | Time |
|---|---|
| Jump back in | 4.8 ms |
| Recently added | 7.4 ms |
| Most played | 0.1 ms |
| Favorites | 1.2 ms |
| Albums tab, all 4,847 by date added | 7.6 ms |

So no index, no stored column and no cache. The covers are the cost, not the queries.

## What each row holds

As built in Phase 2. Phase 4.5 changes the last two and adds a fifth.

| Row | Cards | Order | Its heading opens |
|---|---|---|---|
| Jump back in | albums with a finished song | latest play of any of its songs | Recently Played, Songs |
| Recently added | albums | latest date added of any of its songs, then name | Albums by date added, newest first |
| Most played | songs with a play | the Most Played tab's own order | Recently Played, Most Played |
| Favorites you haven't played lately | favorites with no play in 30 days | longest ago first, then those never played | Favorites, Songs |

## Decisions

The first six are product choices. Say so if you want another.

- **Home is on by default**, for updated installs too, and the switch turns it off. Off by default, it
  would only be found by someone looking through Settings.
- **"Lately" is 30 days, and favorites never played come last.** The row is for songs you once played
  and forgot. Never played ones fill what is left of it, until Phase 4.5 takes them out.
- **An album counts as new when any song in it is.** A bonus track brings its album back to the front.
  The other way round, music added to an old album would show nowhere.
- **Within one date, names run A to Z in both directions.** `order_by` turns every key round with the
  direction, which would open a freshly scanned library on Z.
- **An open Home doesn't move when a song ends.** It catches up each time you come back to it, from Now
  Playing too, so no card moves under the pointer. A change to the library shows at once, a heart, a
  rating and a fetched artist picture counting as one, and brings the plays since along. A play is
  written up to 2 s after its song ends, so coming back sooner than that misses it until the next time.
- **Recently added's heading is the same as clicking the sort**, so Albums stays sorted that way.
- **The house is Home's.** Browse's button takes `folder`, the icon Browse has in the sidebar. Both are
  in the font already.
- **The key gets a translation context, the page doesn't**: `@tr("keyboard key" => "Home")`. The
  extractor and the compiler both take it (tried, and `translations.rs:155` in
  `i-slint-compiler-1.19.1`); the catalog test has to learn it.
- **Songs get no date added sort.** It needs a new column in the track lists, and a smart playlist
  already does it.
- **A cover tier of Home's own**, as Search has: 60 covers, 180 px, or 256 px above the 1.25 scale
  where the row covers switch. Each load reads the scale, so nothing retunes the tier in between. That
  is 5.8 MB or 11.8 MB while Home is open. The grids' shared tier holds as few as 32 covers in a small
  window, so 60 cards would push each other out of it.
- **No shortcut to open it.** Only Search and Settings have one.
- **Its settings are a card on the Library page**, not a 15th category.

## Structure

`UI/` is `crates/tunebirch-ui/ui/`, `V/` is `crates/tunebirch-views/src/ui/`, `A/` is
`crates/tunebirch-app/src/`, `Q/` is `crates/tunebirch-store/src/database/queries/`.

| File | Owns |
|---|---|
| `tunebirch-core/src/entities/home.rs` (new) | `HomeRow`: the four rows in order, and each one's stored key, as `UndoKind` has |
| `Q/entity_keyset.rs` | `AlbumSort::DateAdded`, and a direction per sort key |
| `Q/album.rs` | the albums played last |
| `Q/track/ranking.rs` | the head of Most Played, and the favorites not played lately |
| `A/library/home.rs` (new) | a row's cards: `AlbumStats` or `MostPlayedFavorite`, both there today |
| `A/services/settings/home.rs`, `A/library/settings/home.rs` (new) | `HomeFlags`: on or off, and the keys of hidden rows, so a row added later starts shown |
| `V/optional_pages.rs` (new) | the pages a switch takes away: where a saved index goes without them, and what leaving one behind clears |
| `V/home/{mod,load}.rs`, `V/home/callbacks/{mod,lifecycle,actions}.rs` (new) | the handle, its covers and models; loading; enter and leave; clicks and headings |
| `V/settings/home_settings.rs` (new) | the switch and the row switches |
| `UI/globals/home.slint` (new) | the rows, the switches, the callbacks, and `HomeText`, the headings the page and Settings share |
| `UI/views/home-view.slint`, `UI/views/settings/home-section.slint` (new) | the page and its Settings card |
| `UI/components/section-link.slint` (new) | a heading that opens a page: button role, Tab stop, ring, chevron |
| `UI/components/grid/horizontal-card-strip.slint` | the menu, picking and heading link, each off unless its mount asks |

The page is one loop over the rows Rust hands it, not four mounts, so a fifth row is one more
`HomeRow` and its query.

Collapsed first, in the phase that needs it:
- Recently added is the first 15 of `album_ids` by date added, not a query of its own, so Home and the
  Albums tab can't disagree (Phase 2).
- `radio::fold_disabled_nav_index` and the half of `radio::disable` that isn't about stations move to
  `optional_pages.rs`, and Home and Radio share them (Phase 2).
- The sort a click on Albums sets and saves becomes a function, which the heading calls too (Phase 3).

Line cap (700): `app-window.slint` (644) gains about 12 lines. `settings.slint` (669) isn't touched,
Home having a global of its own. No other file this plan grows is over 600.

## Prior art

Ideas only: sonora, fooyin and Strawberry are GPL, nori and rox AGPL.
- **sonora** `crates/state/src/home.rs:386-431`: rows on screen keep their cards, and changes land when
  you leave. Taken. Not taken: rows shuffled on every load.
- **nori** `crates/core/src/home.rs:277-321`: an album's last play is the latest of its songs', and
  albums never played are left out. Taken, and its ties by name (`browse.rs:829-837`).
- **fooyin** `src/gui/autoplaylist/autoplaylistdialog.cpp:682-698`: "Forgotten Favourites" is loved
  or highly rated, played before, and not in the last six months. The cutoff is taken, shorter.
- **rox** `crates/rox-library/src/order.rs:938`: date added per album is the latest too. Not taken:
  albums grouped by name alone (`listen_reach.rs:70`), which merges two artists' "Greatest Hits".
- **Strawberry** `src/smartplaylists/smartplaylistsmodel.cpp:66-120`. Not taken: Most played without a
  "was played" condition, which fills a new library's row with unplayed songs.

## Phase 1: albums by date added

1. `AlbumSort::DateAdded`, token `date_added`: the latest `date_added` of the album's songs, then the
   name, always ascending. `order_by` takes a direction per key for it, the other sorts unchanged.
2. `next_sort` starts `date_added` descending and every other field ascending, as today.
3. A fourth pill in `tab-pills.slint`, under the existing "Date added" string, and a fourth place in
   `SortPillRow`. The choice is saved as the others are; an older build reads it as Name. Four labels
   don't fit the narrowest band in 13 of the 16 languages, and leave no room for the count line in the
   rest, so there the row closes to its icons, as every pill row in My Library does.
4. Tests this breaks, fixed here: `my_library_tests.rs` types its sort rows as three.
5. Docs: the Albums caption in README names the sorts.

Check by hand: first click newest first, second click oldest first, names A to Z within one date both
ways, a restart, a filter with the sort on, an album added while the tab is open, and in English and
German, as the window narrows and widens: the labels of every My Library tab and detail closing and
coming back, the count line readable throughout, a sort picked off the icons, and the search box
folding at one width on all of them.

## Phase 2: the page, its switch and the four rows

1. **The Back bug**, confirmed by reading: with Radio open, open the playing artist from the player bar,
   switch Radio off in Settings, return to My Library and press the artist's Back. `radio::disable`
   leaves the detail's origin at 10 and `return_to_section` selects it, so the panel is empty. Alt+←
   gets there too, closing the detail through `apply_same_view`.
2. `optional_pages.rs`: the saved index folded once at boot for both pages; leaving a page behind
   clears its history entries, the three details' `origin-nav-index` naming it, the selected index and
   a stranded tooltip. `radio::disable` keeps only what is about stations.
3. Nav index 11: 4 to 7 are retired and fold to My Library. `MAX_NAV_INDEX`, the router branch, its
   fall-through and `view-title` in `app-window.slint`, a gate in `SectionGates`, `view_tag.rs`, and
   `SidebarOrder`, whose places shift by one from Favorites down while Home is on.
4. `HomeFlags.home_enabled`, on by default, and the card on Settings' Library page. The switch mounts
   the page with no restart, as Radio's does.
5. The queries, and `A/library/home.rs` over them. Songs keep to `IN_LIBRARY`; an album has no songs
   from outside it. The favorites are asked for as `is_favorite = TRUE`, without which SQLite skips
   their index and reads the whole table, and the cutoff comes from `days_before`, as smart playlists'
   does.
6. Loading, off the event loop and only while Home is on screen: row by row from the top, each row's
   covers decoded before its cards are written, so the first row shows early and nothing above it moves
   later. A newer load or a leave drops the older one's result.
7. Every leave clears the rows and the covers and every enter reads them again, so there is no stale
   mark to keep. It follows `library_changed` only, plays being picked up on the next enter.
8. Rows are written with `apply_rows_keyed`, never `splice_rows`, which hands a card another row's data
   under an open menu.
9. An album opens through `open_album_cross_tab`, so its Back returns to Home. A song plays through
   `player_play_tracks`, found in the row by id, as Most Played does.
10. With no row to show: an empty library says how to add a folder, with a button to Settings, and one
    with nothing played yet says to play something. The strings exist. Neither shows while loading. Any
    album fills Recently added, so the second needs songs without one, until Phase 4 hides rows.
11. "Home" as the page's name, the key's context, and `translations.rs` reading contexts from `@tr` and
    `msgctxt`. `msgmerge` leaves the key's old translation on the page's entry and doesn't mark it, so
    both are set by hand in all 15 catalogs.
12. Browse's Library Folders button takes `folder`.
13. Tests this breaks, fixed here: `cross_tier.rs` pins the last index to Radio's, `cover_generation.rs`
    lists the cover tiers, and Radio's fold test moves with the fold, now covering both pages. Two more
    list the live nav indexes (My Library's, `cross_tab_nav_tests.rs`) and gain 11.
14. Docs: `ui-patterns.md` says Home stands outside the contract the three library pages share.
    `radio.md`'s "a new way onto nav 10" names `optional_pages.rs`.

Check by hand: a fresh install with nothing played, an empty library, the large library, an album added
while Home is open, songs with no album, a favorite removed, a song finishing while Home is open (no
card moves) and after Now Playing closes (it does), a restart on Home, the switch off and then Back and
Alt+←, step 1's bug again, Home with Radio on and off (arrow keys down the sidebar in all four
combinations), the narrow rail, the Keyboard page and the sidebar in German.

## Phase 3: menus, picking and headings

1. `HorizontalCardStrip` wraps its cards in `CardCell`, given a kind and a scope. Without a kind a
   right-click does nothing, so Search's and an artist's rows stay as they are.
2. `ListFocus` in the strip gains the menu key, picking and Select all, as `EntityCardGrid` has them.
3. Four scopes in `card_selection.rs`, with one arm reading a row's cards. Two rows can't share one, an
   album and a song having the same id. `crates/tunebirch/tests/card_selection.rs` finds a scope only as a
   literal in a `scope:` binding, so the page's one mount picks among the four by its row. Home's leave
   clears the picks from here on, and joins that test's list of leaves. A row that loses a
   picked card forgets that pick, or favorites removed from the menu would leave picks nobody can see.
4. `EntityStripRow` gains the album's artist for Go to Artist. Song cards don't offer it on Most Played
   either.
5. Most played shows its play counts. No hearts on the cards: the menu has the favorite entry, and it
   knows the song's state.
6. `SectionLink` as the heading, over a `HeadingPill` it shares with `CollapsibleSectionHeader`.
   Recently Played, Favorites and Albums are opened on the tab the table names, without the filter they
   were left with. Albums also closes an open album first, or its page would show in place of the grid,
   and so would one the launch keeps for the tab's first enter.
7. Docs: `ui-patterns.md`'s catalogue gains `SectionLink` and `HeadingPill`.

Check by hand: each menu entry on an album and on a song, Select all and Ctrl+click in one row then
another, Esc, Menu and Shift+F10 on a card, Tab and Enter on a heading, each heading with that page last
left on another tab, Recently added's with an album open in Albums, Back from each, Search's and an
artist's rows unchanged, Orca on a heading and a card.

## Phase 4: hiding rows, and the measurements

1. `HomeFlags.home_rows_off` and four switches under Home's own, shown only while it is on, as Undo's
   are (`undo-section.slint`). Both keep their off keys through `A/services/settings/keys_off.rs`
   (new). A hidden row's query doesn't run.
2. With every row hidden or empty, the page says so, with the button to Settings. "Nothing played yet"
   shows only while Most played is on and empty: with that row hidden, an empty page no longer proves
   that nothing was played.
3. Measured on the large library in a release build: the time from the click to the first row and to the
   last, cold and warm, and private memory and peak RSS with Home off, Home open, and after leaving it.
   Home off has to match today. Home open has to stay under the 20 MB `CLAUDE.md` allows a feature
   before `heaptrack`. The large library is the dev data folder's backup
   `tunebirch-v20261207000000.db`. It is measured on a copy, whose first launch puts back the covers
   the dev folder no longer has.
4. The rows off screen already load after the ones on it, so if the rows in view are slow, the numbers
   decide what to do about it. A cache is not the fix.
5. Docs: README's feature list.

Measured on 51,025 tracks, all four rows full, a 1200 by 760 window at scale 1, release builds of
`main` and of this branch, three runs each:

| | Private memory |
|---|---|
| `main` | 29.6 MiB |
| Home off | 29.5 MiB |
| Home on, before its first open | 29.7 MiB |
| Home open, first and second time | 38.0 and 39.2 MiB |
| Home left, 72 s later | 32.4 MiB |

- Peak RSS is level with Home off, 261.5 against 260.9 MiB at launch and 259.3 against 258.2 once
  settled, inside the spread of `main`'s own runs. Opening Home stays under that launch peak.
- The 2.7 MiB left after leaving is not Home's: Favorites on `main` leaves the same. Twelve openings
  leave 3.5 to 3.8 MiB, most of it from the first two.
- From the click, the first row is there after 25 ms and the last after 54 ms cold, 23 and 47 ms warm.
  With the 60 heaviest covers of a real library standing in for the generated ones, the slowest
  opening had all four rows at 75 ms. The page's own fade takes 400 ms, so nothing was changed.

Check by hand: each row hidden and shown, all four hidden, only Favorites shown with none due, nothing
played with Recently added hidden, Home off and on again, a restart, a key no build knows edited into
`settings.json`, Settings search finding the rows' names with Home on and off, Tab and Space down the
switches.

## Phase 4.5: playing from Home, what its rows hold, and pins

What the running app showed on the dev library, in a 943 by 694 window:
- Hovering an album offers its selection box and nothing else, so playing one takes the menu or a
  second page.
- "Distant Echoes" is an album in one row and a song in another, with one cover and one title. A click
  opens the first and plays the second.
- Jump back in and Most played drew the same three covers, every song having one play.
- All 15 favorites "you haven't played lately" had never been played.
- Two rows fit, four whole covers each. A row takes 300 px of height for a 144 px cover, and scrolls
  sideways only by Shift+wheel or the thin scrollbar.

### What Home holds afterwards

| Row | Drawn as | Holds |
|---|---|---|
| Pins (new) | compact tiles, no heading | up to 8 albums, artists and playlists, in the order pinned |
| Jump back in | covers | as today |
| Recently added | covers | as today |
| Rediscover your library (new) | covers | 15 albums with no play in 180 days, or none at all, another 15 each day |
| Most played | song list | 16 songs with at least two plays |
| Favorites you haven't played lately | song list | 16 favorites played before but not in 30 days, longest ago first |

### Decisions

All but the last two are product choices. Say so if you want another.

- **Play sits in the middle of the cover**, where a station's card has it. Bottom right, as sonora has
  it, is where the Most Played tabs draw the count.
- **Search's and an artist's rows get the arrows too**, since they are the same strip. They get no play
  button and no menu.
- **A play count reads "3×" everywhere**, the Most Played tabs and stations included. "3 ▶" reads as a
  button.
- **Favorites never played leave their row**, which replaces the decision above. Imported favorites
  show there once each has been played and then left for 30 days.
- **Rediscover stands third.** A new library has no Jump back in, so there it lands right under
  Recently added. Later the two rows in view stay the ones you use. No page lists these albums, so its
  heading is plain.
- **The day's albums hold still.** Each album's place comes from a hash of its id and the local date, so
  one that gets played drops out and the rest keep their places, which a seeded shuffle wouldn't give.
- **A song's selection box shows on hover at the right, just before the count.** Over the 36 px cover it
  would take most of the clicks meant to play, and in the count's place it would hide the number being
  compared.
- **Song columns and pins have one width**, as the covers do. Shared out, the width jumped where a column
  dropped out while the sidebar or the queue eased. So a short list leaves room beside it, and the last
  column in view can be cut, as the last cover is.
- **Pinning is in the right-click menu** of an album, an artist or a playlist, one card at a time and
  only while Home is on. A ninth pin is refused with a toast. Pins have no switch: without one, the
  tiles are gone.
- **Pins are a table, not JSON.** SQLite hands a deleted id out again, so a kept id could come to name
  another album. A foreign key takes the pin with its row.
- **A pin follows a rename.** An album or artist renamed in its tags is a new row, the old one pruned,
  by a tag edit, a scan or the watcher alike. A trigger on `tracks` moves the pin when the last song
  leaves the old row. Tried on a copy of the dev database: an album's pin stays while a song is left,
  moves with the last one and survives the prune, and an artist's moves the same way. An artist still
  credited on any song keeps the pin, as a guest and on the retagged song too: asked of
  `tracks.artist_id` alone, retagging their one song of their own would move it. A song's credits are
  written ahead of its row for that. An artist who is only ever a guest, or credited
  only on albums, such as Various Artists, has no song to leave the row, so a rename loses its pin.
  Unknown Artist's pin never moves, since tagging its last song renames nobody.

### Structure

| File | Owns |
|---|---|
| `tunebirch-core/src/entities/home.rs` | `HomeRow::Rediscover`, and `HomePin`: an album, an artist or a playlist |
| `migrations/<date>_home_pins.sql` (new) | the table, one nullable key per kind with exactly one set, and the two triggers |
| `Q/home_pins.rs` (new) | pin, unpin and list. The limit is checked inside the write |
| `Q/album.rs`, `Q/track/ranking.rs` | the albums due, the two rows' new conditions, and whether anything was played |
| `Q/playlist_delete.rs`, `Q/playlist_restore.rs` | a deleted playlist's pin, kept for Undo |
| `A/library/home.rs` | the day's pick, the two-play minimum, how many each row holds, and why the page is empty |
| `V/home/pins.rs` (new) | the pins on screen, and what the menu asks to tell Pin from Unpin |
| `V/callbacks/cross_tab_nav.rs` | opening any of the four details from another page, through one function |
| `V/callbacks/track_detail.rs` | the return to the page a detail was opened from |
| `UI/components/grid/strip-header.slint` (new) | a strip's heading in its four kinds, a plain one set in line with links being the fourth, and the arrows |
| `UI/components/grid/card-play-button.slint` (new) | the play button over a cover |
| `UI/components/grid/strip-panel.slint` (new) | the panel under a heading, and the sideways scroller with its bar, which the covers and the songs share |
| `UI/components/grid/song-columns.slint`, `song-cell.slint` (new) | songs in columns of four, and one song |
| `UI/components/grid/pin-grid.slint`, `pin-tile.slint` (new) | the tiles, all one width and as many to a row as fit, and one tile |

Collapsed first:
- The heading moves out of `HorizontalCardStrip` into `strip-header.slint` before the song list needs
  one. The scroller can't move with it: Slint rejects `@children` in a conditional element, and a
  collapsed strip unmounts its cards. So it moves to a component of its own.
- The play button moves out of `station-card.slint`, which looks the same afterwards.
- Album, artist and genre each spell the return to where they were opened from, and the hand-off in
  `cross_tab_nav.rs`. Both become shared functions before playlists need them, the origin moving onto
  `DetailGlobal`.

Line cap: `playlist.rs` (659) and `settings.slint` (669) aren't touched, the toast's text going in
`HomeText`, which `app-window.slint` (655) exports on a line it has. `card-context-menu.slint` (361)
gains one entry. No other file this phase grows is over 600.

### Steps

Built in four parts, each with its own hand test: A is steps 1 to 7, B is 8 and 9 and C is 10 to 13 (all
built and checked in the app, with Orca and on a copy of a 0.29.0 database too), D is 14. On Windows the
keyboard, Narrator, 125% scale and reduced motion are checked as well: with animations off, the arrows of
A and B jump. Slint 1.19.1 reads that setting nowhere else (`windows_settings.rs` in
`i-slint-backend-winit`).

1. **Most played** asks for two plays. An empty row then no longer proves that nothing was played, so
   `why_empty` asks the database, and "Nothing played yet" shows only while Jump back in is on, the one
   row a first play fills.
2. **Favorites** drops the never played, and its text in Settings with them.
3. **Rediscover**: the query groups `tracks` by album and compares each group's `MAX(last_played)`. On
   51,025 tracks with 30,624 played that takes 6.5 ms. Asking `NOT EXISTS` per album takes 14.5 s, SQLite
   walking the last-played index for each one. The pick is made in `A/library/home.rs`, which takes the
   date as an argument.
4. A fifth `HomeRow` is caught by the compiler in Rust and by nothing in Slint, where each chain ends in
   the favorites: the scope and icon in `home-view.slint`, `HomeText.heading`, and the icon and text in
   `home-section.slint`. Each gets its arm, and the new scope one in `card_selection.rs`.
5. **Play button**: the strip's cards show it on hover, but only where the mount asks, which is Home's
   album rows. It plays as the menu's Play does, and hides while several cards are picked. A click
   anywhere else on the card still opens the album.
6. **Arrows** at the right of the heading, there only when the row overflows, the spent one greyed out.
   One press moves by the whole cards that fit, the last page ending flush. `ScrollView` has no
   `scroll-to`, so a marker is put at the page and brought in with
   `ensure-visible(ScrollBehavior.smooth)`, which respects reduced motion on Windows. The marker is a
   point, at the page's edge that is still outside. One as wide as the view stays put where rounding
   makes it wider (`choose_min_move`), which left an arrow dead after a wheel scroll. One with a height
   would move the page too, `ensure-visible` scrolling every scroller round it. Checked in the app: the
   page moves only while the row's cards are all below the window's edge, and then just to them. A press
   while the row is still moving counts from where it is going, or two quick ones fall short. The
   scroller is inside an `if`, out of the heading's reach: the strip publishes its offset, and the
   heading works out the page and asks for it. The arrows are no Tab stop, the arrow keys already
   walking the row.
7. **Play count**: `PlayCountBadge` draws "×" for its glyph. The font has it.
8. **Song list**: 48 px rows, four to a column, each column 280 px wide. A row has the small cover, title
   over artist, the count on Most played, and the title in the accent while the song plays. A click plays
   the row from that song, as now. Its covers come from `RowCovers`, warmed ahead of the row, so Home's
   own tier shrinks to its 45 album covers. At 943 px that is eight songs in view and most of four more.
9. Songs run down, then across, or the first ones wouldn't be the ones in view. `ListFocus` counts
   across, so it learns to turn the four arrow keys (`runs-down`). The song's menu and picking come from
   `CardCell`.
10. **Pins, stored**: the migration, `Q/home_pins.rs`, ordered by id. `AUTOINCREMENT` makes a new one
    always the highest, where SQLite would hand the last deleted id out again and Undo could find its
    place taken. `PlaylistSnapshot` keeps the pin, and Undo puts it back unless eight others stand there.
    Only pins on show count toward the eight: an artist left with no song but credited as a composer
    keeps a pin nobody can see or unpin. It shows again with their next song, as a ninth if need be.
11. **Pins, read**: at launch and on `library_changed`, whether or not Home is open, the menu needing
    them on every page. A playlist created, renamed, deleted or brought back moves no signal today, so
    `refresh_after_write` bumps a new one that pins follow, as pinning itself does. So does opening
    Home, a smart playlist's cover following its plays. With Home off nothing is read.
12. **Pins, drawn** above the first row: small cover, name, kind, and Play on hover. A click opens it.
    The menu is the card's own, a playlist's Rename and Delete included, without Select all: a pin can't
    be picked, an album and an artist sharing ids. With a pin on the page it is never "empty".
    Rename reads the name and description off the Playlists tab's loaded cards, so from Home it would
    open empty and then clear the description. The pin carries both. Edit Artwork needed that card too,
    and now asks the database wherever it is opened from.
13. **Back from a playlist** returns to Home. Only albums, artists and genres remember where they were
    opened from, so `PlaylistDetail` gains the same `origin-nav-index`, and `optional_pages.rs` clears
    it with theirs. So does deleting the open playlist, which closes its page without Back.
14. **Measured again** as in Phase 4, with five rows and eight pins: memory open and after leaving, and
    the time to the last row. The 20 MB limit stands.

Memory, on Phase 4's library and with `scripts/measure-footprint.py`, its prompts answered by clicks: 70 s
after each switch, then the median of 60 s, one app at a time. What each page adds to the Songs tab:

| | Private | RSS | GPU memory |
|---|---|---|---|
| Home open | 8.8 MiB | 9.7 MiB | 8 MiB |
| Home, every row scrolled through | 11.8 MiB | 14.8 MiB | 31 MiB |
| The same at scale 1.5, with 256 px covers | 18.3 MiB | 25.4 MiB | 38 MiB |
| Home left | 6.2 MiB | 9.3 MiB | 7 MiB |
| `main`'s Albums grid open | 5.4 MiB | 9.7 MiB | 5 MiB |
| `main`'s Albums grid, scrolled | 7.7 MiB | 14.0 MiB | 11 MiB |
| `main`'s Albums grid left | 2.8 MiB | 9.3 MiB | 5 MiB |

- Home off costs nothing measurable, and neither does Home on until it is opened, its launch peak below
  aside: 29.6 and 29.5 MiB private against 29.8 on `main`, GPU memory level.
- At scale 1.5 the RSS passes 20 MB, so `heaptrack` was taken. Of the 13.4 MB Home holds there 10.3 are
  covers, and of 8.6 at scale 1, 5.5. The Albums grid holds 6.6 MB, 5.8 of it covers. No leak showed.
  Accepted, covers costing the grids the same way.
- Left, Home holds 1.5 MB against the Albums grid's 2.1, so most of the 6.2 MiB is freed memory the
  allocator keeps. It builds up no faster than Favorites does: from the 12th opening to the 100th Home
  adds 1.3 to 1.6 MiB, and Favorites 1.0 to 1.6.
- Music playing with Home open takes 0.40% of a core, and 0.37% with Favorites open on `main`.
- Peak RSS at launch is about 11 MiB higher with Home on in 8 of 12 launches, and level in the rest. All
  of it is database file mapped for the pins, private memory being level, and it is gone once settled.
- From the click, the first row is there after 27 ms and the last after 57 ms cold, 23 and 48 ms warm.
  The slowest opening took 83 ms, and 72 ms with the heaviest covers, inside the page's 400 ms fade.
- Reading the pins takes under 1 ms, 4 to 5 ms with a smart playlist whose cover follows its rules, and
  about 45 ms if those rules match nothing, the whole library being searched. It is off the event loop.

Tests this breaks, fixed here: `card_selection.rs` (the scopes), `context_click.rs` (who may ask for a
menu), `stray_release.rs` (who picks), `my_library_tests.rs` (who writes an origin) and
`translations.rs`. `entity_card_overlay.rs` and `scrollbars.rs` start checking the new mounts.

Docs: Home's line in README, the catalogue in `ui-patterns.md`, and all 15 catalogs for the new texts.

### Prior art

- **nori** `crates/desktop-ui/ui/app.slint:5163-5167`: an arrow moves by the cards that fit, held at the
  ends. Taken. `:5074-5080`: songs in columns, three to each. Taken, with four.
  `crates/core/src/home.rs:303-308`: a draw seeded with the local day. The day is taken, the shuffle
  isn't.
- **sonora** `crates/ui/src/card.rs:695-738`: Play on a card stops the click from opening it. Taken. Not
  taken: it turns into Pause while that album plays. `crates/state/src/pins.rs:98-126`: Undo gives a
  deleted playlist its pin back. Taken.
- **rox** `crates/rox/src/panels/navigation/pins.rs:184-226`: a pin by name stays behind, faded, once its
  album is renamed. Not taken. `crates/rox-library/src/listens.rs:624`: a top list needs two plays. Taken.

### Check by hand

- **Rows:** a new library, one play and then two of the same song, a favorite never played, Rediscover
  the same after a restart and different the next day, an album from it played, each row hidden, nothing
  played with only Jump back in on, songs with no album.
- **Cards and lists:** Play on an album while another plays and with cards picked, a click on the cover
  beside the button, which opens the album. Arrows in all rows of Home, Search and an artist, at both
  ends, with a collapsed artist row, with reduced motion on Windows, and while the row is half scrolled
  out of the page. The count on the Most Played tabs and stations. Arrow keys, Shift+arrows, Menu and
  Select all in a song list, and Orca on one.
- **Pins:** each kind pinned from its grid and from Home, a ninth, one unpinned, Back from each, an album
  and an artist renamed in Edit Tags and by another program, a playlist renamed, deleted and brought
  back, a folder removed, Home off and on, a restart, and an update from the released version. Rename
  and Edit Artwork on a pinned playlist with a description, before the Playlists tab was ever open. A
  playlist opened from Home and deleted there, then another opened from its grid: Back goes to the grid.

## Phase 5: Tests

## Out of scope

- From the issue: online suggestions, rows about a period (#205), reordering the rows, a start page
  setting, radio stations.
- Jump back in showing the playlist or album you picked. The database keeps no trace of what a play was
  started from, so it is a "maybe" in #205.
- Reordering pins, and pinning songs, genres or stations, or from an open album, artist or playlist.
- The play button on the Albums tab's cards. After Phase 4.5 it is a few lines there, if you want it.
- Dragging a card off Home to the queue or a playlist. The menu does both.
- The menu on Search's and an artist's rows. After Phase 3 it is one line each, if you want it.
- Songs without an album in Jump back in. They are in Recently Played.
- A favorite's own date. The database holds only the flag.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and all 15 catalogs finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
