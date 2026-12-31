# Plan: two more ways to shuffle, and an overflow menu that stays open (#206)

Status: approved, Phase 1 built and hand-tested on Linux, except touch, Orca and holding the button with
a real mouse on Wayland. B's keys were simulated, on Wayland and XWayland. Phase 2 built, measured, and
tested on Wayland by simulated clicks, its levels and fades read off a recording. Phase 3 built and
tested on Wayland by simulated clicks and keys, in every language and with Orca, except touch and the
Signal Path row, which needs exclusive output. On Windows 11 the held key, both menus and what Narrator
says were checked by simulated keys and clicks, except touch and, again, the Signal Path row. In
Narrator's scan mode `S` doesn't reach the app. macOS is not checked. Each phase waits for its own go and
is ticked here in its own change. The files and lines below hold at `43b6612d`. They were read, the
database reads were timed, and the artist order was tried in a throwaway program.

- [x] Phase 1: the shuffle menu and Spread out artists
  - [x] A: the new order and the menu on the button (steps 1 to 7)
  - [x] B: holding the key (steps 8 and 9)
- [x] Phase 2: Albums
- [x] Phase 3: the overflow menu
- [ ] Phase 4: Tests

All of it ships in one PR, which you open once every phase has landed on `feat/shuffle-modes`. Phase 1
is useful without the rest.

## Context: what changes for the user

Today Shuffle is on or off. On, every song has the same chance to come next, so an artist who holds
much of a list often plays twice in a row, and an album is never played through. In the player bar's
overflow menu, every pick closes the menu, so Repeat off to Repeat one means opening it twice.

After Phase 1:
- **Right-clicking or holding the shuffle button** opens a menu: Off, Any order, Spread out artists.
  Holding `S`, or whichever key is set, opens the same menu.
- A click or a short press turns shuffle on and off as today, in the mode picked last.
- **Spread out artists** keeps one artist's songs apart wherever the list allows.

After Phase 2, **Albums** is in the menu too. It plays whole albums, in random order.

After Phase 3:
- The overflow menu stays open while you change speed, sleep timer, shuffle, Repeat, Favorite or Pin on
  Top.
- With Shuffle moved in there, its row opens the choices beside the menu.

What keeps working: Any order stays the default, turning shuffle off restores the list's own order,
Repeat, moving queue rows while shuffled, and the media keys. Two things differ even if you never open
the menu: `S` acts when you let go of it, and shuffle can be turned on with an empty queue.

## Does it fit, and is the issue correct?

It fits. It needs no network, no migration and no new dependency, and Any order costs what it costs
today. Strawberry and fooyin do both have album shuffle. Most of the issue holds up; these points need
correcting or adding:

| Issue says | What the source says |
|---|---|
| (missing) | **The queue holds track ids and nothing else** (`queue/mod.rs:32`), so it knows no artist and no album. The new modes need a library read each time they shuffle, where today's switch is instant. Two quick presses must not overtake each other |
| Holding `S` "leaves shuffle as it was" | `S` toggles on the press (`dispatch.rs:107`), and nothing in the app hears a key being let go (`winit_filter.rs:301`). A short press has to act on the release instead |
| "Right-clicking or holding the shuffle button" | Holding exists (`IconButton.hold-delay`). Right-clicking doesn't: `HoldTouchArea` reports the left button only |
| The mode "is remembered after a restart" | The mode will be. Shuffle itself comes back off whenever a queue is restored (`library/queue.rs:394`), as today, the list's own order not being saved |
| "ReplayGain's automatic mode uses album levels" | It refuses album levels whenever shuffle is on (`replaygain.rs:146`), so it has to learn the difference |
| "Crossfade's skip between same-album tracks applies" | It already ignores shuffle, but it compares the album's name **and the song's artist** (`crossfade.rs:89`). An album with guests, or a compilation, fades between its own songs: 4,415 of the 46,039 song changes inside albums in the test library |
| Turning Albums on "plays the rest of that album first" | Every shuffle puts the playing song in the first row (`queue/mod.rs:449`). An album's earlier songs then need a place (Decisions) |
| The Shuffle buttons on pages "start a random album" | They play a random song, then turn shuffle on in a second step (`callbacks/mod.rs:112`). The album has to be known before the first note |
| What the overflow menu keeps open | The list leaves out Signal Path, which opens Settings, and Equalizer and ReplayGain, which open dialogs. Those have to close it |
| (missing) | **Staying open uncovers four faults that closing hides.** After a preset, the speed stepper keeps its old number (`speed-flyout.slint:20`). The sleep row is read out as it was when the menu opened (`overflow-menu.slint:104`). A label that changes length moves the menu (`overflow-menu.slint:111`). And a row is lit for as long as its choices are open (`overflow-menu.slint:170`), so it stays lit after picking Off |
| (missing) | **Picking a mode with an empty queue would do nothing**, an empty queue refusing to shuffle (`queue/mod.rs:455`) |
| (missing) | **Files opened from outside the library have no album or artist entry.** An album opened from Downloads would be mixed up under Albums. They are matched by their tags instead |
| (missing) | **Songs without an artist tag all share one "Unknown Artist"** (221 in the test library) and would be kept apart as if one person sang them |
| (missing) | **Undoing a replaced queue shuffles by itself** (`queue/removal.rs:265`), so it needs the mode too. The held queue also has to remember the mode it was shuffled in: one put back after a switch would sit in the old order under the new mode's tick |

What the read costs, on the test library, through Python's SQLite rather than the app:

| Songs in the queue | Their artists | Their albums, in order |
|---|---|---|
| 50 | 0.1 ms | 0.1 ms |
| 1,000 | 0.9 ms | 1.7 ms |
| 51,012 | 37 ms | 50 ms, then 41 ms |

Putting all of them in order took about 3 ms for artists and 13 ms for albums in the throwaway program.
So nothing is stored or cached: the read happens when you shuffle, and what it read is dropped after.

What Spread out artists does, averaged over 2,000 runs (10 for the library):

| List | Same artist twice in a row, any order | Spread out |
|---|---|---|
| Two artists, 25 songs each | 24.0 | 0 |
| One artist with 30 of 50 songs | 17.4 | 9.0, the fewest possible |
| Three artists with 180 of 294 songs | 36.6 | 0 |
| The test library, 50,791 songs with an artist | 44.6 | 0 |

It was also run on 154,463 random short lists where keeping every artist apart was possible. It
managed it on all of them.

## What each mode does

| Mode | Order | Turned on while a song plays | Shuffle button on a page |
|---|---|---|---|
| Any order | every song has the same chance | the song plays on, the rest is shuffled behind it | starts on a random song |
| Spread out artists | each artist's songs spread over the whole list, none twice in a row where avoidable | the same | the same |
| Albums | random albums, each in its album page's order | the rest of its album, then the other albums | starts a random album at its first song |

A list plays only what is in it: three songs of an album in a playlist play together, not the album.

## Decisions

The first thirteen are product choices. Say so if you want another.

- **Every credited artist counts.** A song by A with B stays apart from A's songs and from B's. On a
  compilation each song's own artists count, not the album's "Various Artists". A song without an
  artist tag is kept apart from nothing. "None twice in a row where avoidable" is certain for songs by
  one artist; guests are kept apart wherever a place is left.
- **On an album's own page, Shuffle with Albums picked plays that album from the first song.** Shuffling
  its songs would light Albums over a random order. There is no Play button on that page, so it isn't a
  wasted one either.
- **Turned on in the middle of an album, its earlier songs stay before the playing one.** Previous
  reaches them, and Repeat all plays them on the next round. Behind the album or at the end of the
  queue, the album would be split.
- **An album is what its page shows**, order included. Two artists' "Greatest Hits" stay two albums, and
  a compilation stays one. A song with no album counts as one of its own.
- **An album queued twice plays through twice**, one copy after the other. By track number alone, each
  song would play twice in a row.
- **Switching modes shuffles the whole queue again around the playing song**, as off and on does today.
  Picking the ticked mode again changes nothing.
- **Shuffle can be turned on with an empty queue**, by the menu and by a click. The next list you play
  comes shuffled, as it already does after clearing a shuffled queue.
- **The button's own menu closes on a pick**, as the visualizer's does. Only the overflow menu stays.
- **Holding takes half a second**, for the button and the key, as holding Previous and Next does.
- **The button looks the same in every mode**, lit or not. The tooltip names the mode.
- **In the overflow menu, Favorite and Pin on Top keep one label and light up**, as Repeat and Queue do.
  A row that turns into "Unfavorite" under the pointer changes the menu's width while it is open. The
  Shuffle row shows no mode name for the same reason; it is lit, and its choices have the tick.
  Favorite is a string of its own there: five catalogs word the tooltip's as "Add to favorites".
- **A row whose choices are open keeps its hover fill, and is lit only while what it stands for is on.**
  Speed has no on and off, so its row is only filled.
- **The menu gives way in a narrow window.** Holding room for the longest sleep time makes it wider for
  good, and with the shuffle choices beside it some languages no longer fit the narrowest full window. A
  label too long then ends in "…"; wider windows show it whole.
- **Shuffle commands wait their turn.** Each holds one async lock from its read to its change, so a
  second press sees what the first one did. A play takes it too, or the mode could change between its
  read and its start.
- **The key's release comes from the winit filter, not from Slint.** Once the menu is open, Slint sends
  keys to the menu and the shortcut code would never hear it.
- **The artist order is written here, not taken from nori.** Nori's gives the same guarantee, but what
  is left of a dominant artist piles up at the end of the list.

## Structure

`E/` is `crates/tunebirch-engine/src/player/engine/`, `P/` is
`crates/tunebirch-playback/src/player/playback/`, `Q/` is `crates/tunebirch-store/src/database/queries/`,
`A/` is `crates/tunebirch-app/src/`, `V/` is `crates/tunebirch-views/src/ui/`, `UI/` is
`crates/tunebirch-ui/ui/`.

| File | Owns |
|---|---|
| `tunebirch-core/src/player/status.rs` | `ShuffleMode` and its stored keys, beside `RepeatMode` |
| `E/queue/shuffle/mod.rs` (new) | turning the queue's shuffle on and off, moved out of `queue/mod.rs`, and where the playing row lands |
| `E/queue/shuffle/spread.rs`, `albums.rs` (new) | one order each, from ids and what was read about them |
| `Q/track/shuffle_groups.rs` (new) | the artists of a set of songs, and their albums in album page order |
| `A/library/shuffle.rs` (new) | every shuffle command: the lock, the read, the change, the save. The page buttons' start too |
| `A/services/settings/playback.rs` | `QueueFlags.shuffle_mode` |
| `P/replaygain.rs`, `P/crossfade.rs` | what Albums means for levels, and what one album is |
| `UI/components/now-playing/shuffle-button.slint` (new) | the bar's button and its menu |
| `UI/components/now-playing/shuffle-flyout.slint` (new) | the choices, for that menu and the overflow menu |
| `UI/components/hold-touch-area.slint`, `icon-button.slint` | passing a right-click on |
| `UI/globals/player.slint` | the mode's words, the tooltip, the hold, and the request to open the menu |
| `V/shortcuts/hold.rs` (new) | a key that does one thing pressed and another held |

A fourth mode is a `ShuffleMode`, a file with its order, and a row.

Collapsed first, in the phase that needs it:
- Play a random song, then turn shuffle on, becomes one step in `library/shuffle.rs`. The six places
  that start a page's shuffle go through it (Phase 1).
- `begin_shuffle` goes. Only its own two tests call it (Phase 1).
- "Shuffle: on" and "Shuffle: off" are written in both the bar and the miniplayer. Both read
  `Player.shuffle-label`, as they do for Repeat (Phase 1).
- The album page's order in `Q/track/keyset.rs` is shared with the album read, so the two can't
  disagree (Phase 2).
- The overflow menu's two open flags become one value that says which flyout is open, and its trigger's
  opening becomes a function the key calls too (Phase 3).

Line cap (700): `library/playback.rs` (609) gains about 15 lines. `app-window.slint` (655) and
`settings.slint` (669) aren't touched. No other file this plan grows is over 600.

## Prior art

Ideas only: Strawberry and fooyin are GPL, nori and rox AGPL.
- **rox** `crates/rox-core/src/settings.rs:385-387`: on or off and the mode are saved apart, so a key or
  the desktop brings the last mode back. Taken, with an Off entry its menu lacks.
- **nori** `crates/library/src/mixes.rs:222-329`: an artist is forced early once waiting would put two
  of their songs in a row. The guarantee is taken, the code isn't (Decisions). Not taken either: only
  its page buttons spread artists, its shuffle button doesn't (`crates/player/src/playlist.rs:732-747`).
- **fooyin** `src/core/internalcoresettings.cpp:160-163`: albums play by disc and track number. Taken.
  Not taken: songs without an album fuse into one, by artist and date.
- **Strawberry** `src/core/song.cpp:2328-2330`: a song without an album is its own. Taken. Not taken:
  every compilation counts as one artist's, so two with one name merge; adding songs shuffles all
  albums again (`src/playlist/playlist.cpp:1577`); and the desktop's shuffle always picks its first mode
  (`src/mpris2/mpris2.cpp:430`).
- Spotify's published method spreads each artist evenly over the list. Taken as the starting order. By
  itself it doesn't promise that no artist plays twice in a row.

## Phase 1: the shuffle menu and Spread out artists

Built in two parts, each with its own hand test: A is steps 1 to 7, B is 8 and 9.

1. `ShuffleMode` with Any order and Spread out artists. The queue holds it beside `shuffle_enabled`,
   `settings.json` keeps it with a default for existing installs, and a restart reads it back.
2. The shuffle code moves from `queue/mod.rs` to `queue/shuffle/`, unchanged for Any order. A mode comes
   in together with what was read for it. A song nothing was read for, queued in the meantime, counts as
   having no artist.
3. The artist order: each artist's songs are laid evenly over the list from a random start, with a
   little jitter. A walk over that holds back a song that shares an artist with the one before it and
   puts it in at the next place that fits. What is still held at the end goes into random gaps where it
   fits, and only then anywhere.
4. `shuffle_groups.rs` reads the artists. "Unknown Artist" is left out, and a file from outside the
   library takes its tag.
5. `library/shuffle.rs`: off, on in the last mode, a picked mode, and the toggle. The commands move out
   of `library/queue.rs` and become async. The save is awaited under the lock, so two can't land in the
   wrong order.
6. A play with shuffle on, a page's Shuffle button and the undo of a replaced, cleared or emptied queue
   all go through it. An empty queue turns on too.
7. The menu. **Tried first: opening it while the button is held.** Slint's source says the release still
   goes to the button and doesn't close the menu (`i-slint-core/input.rs`, `handle_mouse_grab`), but
   nothing in Tunebirch opens a popup during a press yet. Then the button with its menu above it, the
   right-click through `ContextClick`, the tooltip ("Shuffle: any order (hold or right-click to
   choose)"), and the miniplayer's tooltip without the hint. A screen reader hears the mode too, as it
   does Repeat's.
8. The held key. A press of a key set for Shuffle waits: let go within half a second it toggles, held
   longer it opens the menu. Another key pressed meanwhile counts as letting go. A click or a lost
   window focus drops it. The miniplayer, an open dialog and the welcome card have no menu, so there the
   key acts as today. A key that is also the first of two waits for the second as today, then opens the
   menu if it is still down. With Shuffle in the overflow menu, the key only toggles until Phase 3.
   `PopupFocus` drops the repeats of a key held since before its popup opened, or an arrow set for
   Shuffle would run through the menu. A key that never went through the winit filter, as the MCP
   server's don't, has no release to wait for and toggles at once.
9. The key opens the menu through a counter in `Player` that the button watches, as the volume keys
   reach their readout.
10. Tests this breaks, fixed here: `library/tests/queue_tests.rs` (the commands move and turn async, and
    two tests hold that an empty queue refuses), the engine's `queue_tests.rs` (`begin_shuffle`),
    `replaced_tests.rs` and `transport_tests.rs` (the undo takes the mode), `playback_tests.rs`.
11. Docs: README's queue, hold and miniplayer lines and the `S` row; `ShuffleButton` in
    `ui-patterns.md`'s catalogue.

Check by hand:
- **Orders:** a playlist mostly by two artists, one mostly by one artist, the whole library, one song,
  songs with guests, songs without tags. Off again restores the list. Switching modes mid-song.
- **Every way in:** the page buttons, a card's menu, a double-click with shuffle on, files opened from
  outside, undo after a replaced queue, undo after Clear or removing every row with the mode changed in
  between, media keys and the desktop's controls, an empty queue first.
- **The button:** click, hold, hold and drag off, right-click, right-click with the menu open, touch.
- **The key:** tap, hold, tap twice fast, another key set, two keys in a row, typing "s" in Search, with
  a dialog open, in the miniplayer, switching windows while holding. On macOS, whether holding a letter
  gets through at all.
- **The rest:** a restart, the shortest window that isn't the miniplayer, German, Orca and Narrator.

## Phase 2: Albums

1. `ShuffleMode::Albums` and its row in the menu.
2. `shuffle_groups.rs` reads the albums, their songs in the album page's order. A file from outside the
   library is grouped by its album and album artist tags, or by album and folder without an album
   artist: the song's own artist would split an album at each guest.
3. The album order: albums at random, the playing one first and whole, the playing row wherever its song
   sits in it. With the playing song taken out of the queue, the row that took its place counts.
4. A page's Shuffle picks a random album, each with the same chance, and starts at its first song.
5. ReplayGain: only a shuffle that mixes songs rules out album levels. Albums is judged by its
   neighbours, as an unshuffled queue is. A play is shuffled before the songs around its start are
   fetched: they were the list's neighbours, not the album's, so the first song would have played at its
   track level and the second at the album's.
6. Crossfade: two songs with an album entry are on one album when it is the same entry. Names are
   compared only where one has none. This also stops the fade inside compilations without shuffle, for
   anyone who has crossfade on.
7. Measured on the test library in a release build: a double-click in Songs until it plays, in each
   mode, and memory before and after. Albums may take up to 100 ms longer than Any order, and memory has
   to come back.
8. Tests this breaks, fixed here: `replaygain_tests.rs`, for a renamed field. The songs in
   `crossfade_tests.rs` have no album entry, so they are still compared by name, and
   `transport_tests.rs` shuffles in Any order.
9. Docs: README's queue and crossfade lines, and the doc comments on `pair_for` and `same_album`.

Measured in a release build, a double-click in Songs over the test library's 51,023 songs, 8 runs each.
The times include the simulated double-click, so only the differences count:

| Mode | Until it plays | Memory after a play |
|---|---|---|
| Any order | 408 ms | 45 to 52 MiB |
| Spread out artists | 438 ms | 46 to 53 MiB |
| Albums | 460 ms | 49 to 52 MiB |

- Memory is the process's own (`RssAnon`): 41 MiB before the first play, 44 MiB once idle for 100 s after
  the last, with the library still queued. At its peak a play in Albums takes about 5 MiB more than one
  in Any order.
- An album from outside the library still fades between its songs where a guest is credited: with no
  album entry, crossfade goes by the song's artist (step 6).

Check by hand: the whole library on Albums; an album with two discs; a compilation; on and off in the
middle of an album; Previous from its middle; Repeat all over the end; a playlist with parts of albums;
Shuffle on an album, an artist with one album, and a genre; an album opened from Downloads; Play Next in
the middle of an album; an album queued twice; ReplayGain on Automatic and crossfade on, from the first
song of an album through it and across to the next.

## Phase 3: the overflow menu

1. **The four faults first**, each seen with the menu kept open: the stepper follows a picked preset;
   the sleep row's words are taken again when a timer is picked; the menu keeps its width, Speed and
   Sleep timer holding room for their longest value; an open row is filled rather than lit.
2. Shuffle's row opens the choices beside the menu, as Speed does.
3. Picking a speed, a sleep timer or a mode, and clicking Repeat, Favorite or Pin on Top, leaves the menu
   up. Queue, Signal Path, Equalizer and ReplayGain still close it. So do Escape, a click outside and
   switching windows.
4. Holding the key opens the menu with the choices showing and the keyboard in them. Popups start the
   keyboard on their first entry today, so `PopupFocus` learns to start in the flyout. In a short window
   the menu opens scrolled to Shuffle's row, or nothing would say what the choices belong to.
5. Tests this breaks, fixed here: none known. No test reads this menu's structure.
6. Docs: README's `S` row, now without the exception; `PopupFocus` and Shuffle's row in
   `ui-patterns.md`.

Check by hand: Repeat off to one in one visit; Shuffle and Repeat both moved in; every row clicked twice;
step the speed, then pick a preset; pick a timer and let Orca read the row; arrows into and out of each
flyout; holding the key with the menu already open; a station playing; the shortest window, where the
menu scrolls; every button moved in; German, and Greek in the narrowest full window; Pin on Top, which
may take the focus and close the menu.

## Phase 4: Tests

## Out of scope

- From the issue: a Shuffle entry in Settings, weighting by rating or play count, and holding back
  recently played songs.
- Songs added while shuffled keep the place you give them. They aren't spread or grouped, as today.
- A new order each time Repeat all starts over. It plays the same order again, as today.
- Picking a mode from the desktop's media controls. They only know on and off.
- A shortcut for each mode. The hold covers them all.
- Opening the menu with `Menu` or `Shift+F10` on the focused button, as rows do. After Phase 1 it is a
  few lines, if you want it.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and every catalog finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
