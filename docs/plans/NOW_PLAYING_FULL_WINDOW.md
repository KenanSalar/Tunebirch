# Plan: Now Playing fills the whole window (#208)

Status: approved, no phase started. Each phase waits for its own go and is ticked here in its own
change. The files and lines below hold at `f6808ec5`. They were read, not run: nothing was built, and
the sizes are worked out from the view's own formulas.

- [ ] Phase 1: The button and the whole-window layout
- [ ] Phase 2: The view uses the room
  - [ ] A: sizes (steps 1 to 2)
  - [ ] B: a sharper cover (steps 3 to 4)
- [ ] Phase 3: The backdrop runs under the titlebar and the player bar
- [ ] Phase 4: Tests

All of it ships in one PR, which you open once every phase has landed on `feat/now-playing-full-window`.
Phase 1 is useful without the rest.

## Context: what changes for the user

Today Now Playing opens inside the page area. The sidebar stays beside it, a rounded border runs round
it, and the player bar sits below. Nothing makes it larger but folding the sidebar to its rail.

After Phase 1:
- **A button beside Back** hides the sidebar and the border, and Now Playing spans the window from left
  to right. The same button, or `Esc`, brings today's layout back.
- **`Shift+F`** does the same, and opens Now Playing already filling the window from any page.
- **It is remembered**, across a restart too: `F` opens Now Playing in the layout it was last in.

After Phase 2, the cover, the lyrics or Up Next column and the titles grow with the window.

After Phase 3, the backdrop runs under Tunebirch's titlebar and the player bar, so the window is one
surface.

What keeps working: Now Playing as it is today (the default), the player bar and everything in it, `F`,
`F11`, the queue panel stepping aside and coming back, the mini-player, and radio stations.

## Does it fit, and is the issue correct?

It fits: no network, no migration, and it costs nothing while off. Most of the issue holds up. These
points need correcting or adding:

| Issue says | What the source says |
|---|---|
| "The player bar stays at the bottom, since Now Playing doesn't repeat its controls" | Correct, and it settles the controls. Play, previous, next and the seek bar exist only in the bar (`now-playing-view.slint:27`), so it stays mounted, and only its colours change in Phase 3. See "The controls" |
| "the backdrop runs from edge to edge" | Not with the bar and titlebar as they are: both paint an opaque fill (`now-playing-bar.slint:30`, `custom-titlebar.slint:16`), so the backdrop stops at each. Phase 3 |
| "cover, lyrics or Up Next, and visualizer use the whole window" | **Hiding the sidebar isn't enough.** Each has a maximum size (`now-playing-view.slint:29,43,56`), and a 1920 px window is already at or within 2 px of all three. Phase 2, sizes below |
| "The window's own buttons stay reachable" | Correct with no work: Tunebirch's titlebar is its own row above the page (`app-window.slint:376`), and the system's is outside our window |
| "`Esc` returns to today's Now Playing first" | Fits `ShortcutScope`'s order (`shortcut-scope.slint:128`). The issue doesn't say whether that also changes what is remembered. Decided below |
| "the mini-player the window collapses into" | Shrinking into it closes Now Playing (`mini-player-switch.slint:71`), so growing back shows the page underneath. True today, and it stays |
| "Edit timing should use the wider room" | It does by itself, being sized by what the side column leaves. Widening that column in Phase 2 would take the gain away again, so it doesn't widen while the editor is open |
| "A shortcut for it wants picking" | `Shift+F` is free and sits beside `F`. In a text field it still types an F |
| (missing) | **The keyboard can be left in the hidden sidebar.** A sidebar row keeps the keyboard when Now Playing opens (`focus-mirrors.slint:33`), so `Enter` would press a row nobody sees |
| (missing) | **No expand or shrink icon ships.** `scripts/icons.txt` has none, so both are added and the fonts cut again |

Sizes in logical pixels, with Tunebirch's titlebar and the sidebar at its default 180 px:

| Window | | Cover | Side column | Visualizer |
|---|---|---|---|---|
| 1280 × 720 | today | 241 | 384 | 513 |
| | sidebar gone | 282 | 420 | 624 |
| | Phase 2 | about 288, held by the height | 448 | 603 |
| 1920 × 1080 | today | 382 | 420 | 640 |
| | sidebar gone | **384** | **420** | **640** |
| | Phase 2 | 512 | 600 | 640 |
| 2560 × 1440 | today and sidebar gone | 384 | 420 | 640 |
| | Phase 2 | 512 | 600 | 640 |

So on a full HD window Phase 1 alone adds only empty space at the sides. Phase 2 is part of the
feature, not polish.

## The controls

Every one stays where it is, in the same bar, with its click, hold, right-click, tooltip and key.

| Control | In the whole window | Ink in Phase 3 |
|---|---|---|
| Previous, Next | As today, a hold rewinds or fast-forwards | `BarIconButton` |
| Play / Pause | As today, a hold stops | Takes its colours as inputs already |
| Seek bar, plain or waveform, and both times | As today, and longer, being the bar's only stretching part | Takes its colours as inputs already |
| Live pill and time (radio) | As today | Takes its colours as inputs already |
| Repeat, Favorite, Pin on Top | As today | `BarIconButton` |
| Shuffle, Volume, overflow menu | As today. Their popups open upward over the view | The button only, a popup keeping its own surface |
| Queue | Closes Now Playing and shows the queue beside the library, as today (`lifecycle.rs:42`) | `BarIconButton` |
| Quality chip | Opens Settings, closing Now Playing, as today | Gains ink inputs |
| Cover and title | Closes Now Playing, as today | Takes the eased inks |
| Media keys, tray, every playback shortcut | As today, none of them reads the layout | |

## Decisions

The first six are product choices. Say so if you want another.

- **One remembered layout, and `Esc` counts.** "The way it was last left" read literally: button,
  `Shift+F` and `Esc` all write it. So `Esc` `Esc` leaves today's layout for next time, while Back, `F`
  and the title cell leave it filling the window. `Shift+F` still opens it filled in one press.
- **It starts off**, so nobody's Now Playing changes on update.
- **Back closes Now Playing from either layout.** `Esc` and the button are the way to the smaller one.
- **The change is instant, not a slide.** Easing the width would lay out the whole view and wrap the
  lyrics again on every frame.
- **The visualizer keeps its 640 px.** A wider strip fits more bars, and the bass ones then move as one
  block (`now-playing-view.slint:54`).
- **The bar doesn't hide itself**, in any phase. You wanted to try that once the layout is in, and it
  becomes a phase of its own if you still do (Out of scope has what it needs).
- **One mount of `NowPlayingView`, resized.** A second one for the large layout would drop the lyrics
  scroll and a half-typed time in the timing editor on every switch.
- **The sidebar is hidden, not unmounted.** Its tooltip is drawn from outside by reading it
  (`app-window.slint:549`), so it can't sit behind an `if`. At zero width with `visible: false`, Slint
  also skips it for Tab and for screen readers.
- **The flag goes in `settings.json`**, written on the click, as the mini-player's backdrop switch is
  (`mini_player.rs:100`). A small struct of its own, `LayoutFlags` being at clippy's bool limit.
- **`open_in_full` and `close_fullscreen` as icons.** `fullscreen` would promise system full screen,
  which is out.

## Structure

`ui/` is `crates/tunebirch-ui/ui/`, `views/` is `crates/tunebirch-views/src/ui/`.

| File | Owns |
|---|---|
| `ui/globals/nav.slint` | The remembered flag `now-playing-full-window`, what is on screen as `full-window-shown` (open and flagged), the functions that move both, and the persist callback |
| `ui/app-window.slint` | The gutter and the frame going |
| `ui/layout/sidebar.slint` | Hiding itself, and handing the keyboard back |
| `ui/views/now-playing-view.slint` | The button, the larger sizes, how far the backdrop reaches |
| `ui/layout/shortcut-scope.slint`, `ui/globals/shortcut-actions.slint` | The `Esc` step and `Shift+F` |
| `crates/tunebirch-app/src/services/settings/interface.rs`, `library/window.rs` | `NowPlayingLayout` and its setter |
| `views/callbacks/now_playing.rs`, `crates/tunebirch/src/boot/ui_setup/hydrate.rs` | The persist handler and the seed at launch |
| `views/now_playing_artwork.rs`, `views/artwork_cache.rs` | The cover's decode size, per tier (Phase 2) |
| `ui/components/now-playing/surface-ink.slint` (new) | Every ink a player surface needs, on a theme ground or on the backdrop, eased once (Phase 3) |
| `ui/components/backdrop-icon-button.slint` (new) | An icon button that stands on either (Phase 3) |
| `ui/components/now-playing/bar-icon-button.slint` (new) | The bar's button: that one, bound to the layout and the bar's sizes (Phase 3) |

Collapsed first, in the phase that needs it:
- "Mark the enter edge, then flip `now-playing-open`" is spelled at four sites: Back, `Esc`, the title
  cell and `F`. It becomes `Nav.close-now-playing()` and `Nav.toggle-now-playing()` (Phase 1).
- The mini-player's ink block (`mini-player.slint:31-73`) moves to `surface-ink.slint`, and the colour
  half of `MiniIconButton` to `backdrop-icon-button.slint`. The bar and the mini-player share both
  (Phase 3).
- The `press-shrink`, `diameter` and `icon-size` lines every button in the bar repeats move to
  `BarIconButton` (Phase 3).

Line cap (700): `app-window.slint` (655) gains about 10 lines. No other file this plan grows is over 500.

## Prior art

Ideas only: sonora is GPL-3.0-or-later and rox AGPL-3.0-only. nori is AGPL-3.0-or-later, and nothing is
copied from it either.
- **nori** `crates/desktop-ui/ui/app.slint:15036`: `Esc` closes the large view before the side panel.
  The same order, taken.
- **nori** `app.slint:20233,20286`: draws a second set of transport controls in the view. Not taken: our
  bar stays, and every copy would have to repeat its holds.
- **sonora** `crates/views/src/chrome/title_bar.rs:561`: the titlebar stays when all else goes, for the
  window buttons and dragging. Taken.
- **sonora** `crates/views/src/shells/fullscreen.rs:487`: controls hide after a second. Not taken here.
- **rox** `crates/rox/src/workspace/layout.rs:173`: remembers the large layout across launches. Taken.

## Phase 1: The button and the whole-window layout

1. `nav.slint`: the flag, `full-window-shown`, `close-now-playing()`, `toggle-now-playing()`,
   `set-full-window(on)`, which also persists, and `toggle-full-window()`, which opens Now Playing
   filled when it is closed. The four sites above call the first two.
2. `sidebar.slint`: the fold's ease moves off `width` onto a property of its own, so the fold still
   eases while hiding is instant. Width 0 and `visible: false` while `full-window-shown`. If the sidebar
   holds the keyboard at that moment, it hands it back through a callback to `take-keyboard()`.
3. `app-window.slint`: no right gutter, `RoundedFrame` behind `if !Nav.full-window-shown`, and the
   rail's tooltip gated on it too, since a still pointer never reports leaving a hidden row. The content
   panel stays the same single element, which `file_drop.rs` requires.
4. The button, an `AccentDiscButton` after Back. Its tooltip names the click ("Fill Window", "Exit Full
   Window") and opens to the right, the header being cut off above and at the left. For a screen reader
   it is one toggle named "Fill Window".
5. Icons: two lines in `scripts/icons.txt`, `scripts/subset-icon-fonts.py`, then a clean
   `scripts/check-icons.py`.
6. `Esc`: a step ahead of the one that closes Now Playing, testing `full-window-shown` and not the flag
   alone, which would swallow `Esc` on every page.
7. `Shift+F`: a `ShortcutAction` after `NowPlaying` in `action.rs`, `convert.rs`, `shortcuts.slint`,
   `shortcut-text.slint` and `shortcut-actions.slint`. It stands down in the mini-player. Anyone who
   already gave `Shift+F` to something keeps theirs.
8. `NowPlayingLayout`, its setter, the handler through `persist_blocking`, and the seed in `hydrate.rs`.
9. `view_tag.rs`: a tag of its own for the whole window, so a log or memory sample tells the two apart.
10. Text: the tooltip's two strings and the shortcut's name, "Fill Window with Now Playing", through
    `scripts/update-translations.py` and all 15 catalogs. The name must not match a catalog's word for
    Maximize, which `translations.rs` checks.
11. Tests this breaks, fixed here: `nav_transition.rs` counts exactly the ten writes there are today, so
    it learns `Nav`'s own spelling and its floor drops to eight.
12. Docs: `README.md` (line 137 already calls today's layout "full-screen", a new row under `F`, the
    `Esc` row), and the comments in `app-window.slint`, `shortcut-scope.slint` and `view_tag.rs` that
    describe the frame, the `Esc` order and `+NP`.

Check by hand:
- **Switching:** while a song plays, with lyrics, with Up Next, on a station, with nothing playing, and
  with the timing editor open on a half-typed time.
- **Controls, in the whole window:** play, previous, next, each one's hold, seeking by click, by drag
  and by `←` `→`, with the waveform on and off, and every popup in the bar.
- **Ways out:** the button, `Esc` once and twice, Back, `F`, the title cell, the queue button, the
  quality chip, and Go to Album from the title's menu.
- **Remembered:** closed and reopened with `F`, and after a restart, in both layouts.
- **Keyboard:** Tab to a sidebar row, press `Shift+F`, then `Enter` and Tab.
- **Around it:** sidebar folded and not, the queue panel open beforehand, the window shrunk into the
  mini-player and back, both titlebars, maximized, a narrow window, and German.

## Phase 2: The view uses the room

### A: sizes

1. While `full-window-shown`, in one block at the top of `now-playing-view.slint`:

   | | Today | Whole window |
   |---|---|---|
   | Cover | 22 % of the width, at most 384 px | 28 %, at most 512 px |
   | Side column | 35 %, at most 420 px | 35 %, at most 600 px, or 420 px while the timing editor is open |
   | Title, artist, album | at most 20, 16 and 14 px | at most 28, 20 and 16 px |

   The cover still gives way first in a short window, and 512 px is the largest cover the store keeps.
2. Docs: `ASSUMED_WIDTH`'s comment in `views/now_playing/lyrics/mod.rs`, which calls its value the
   middle of the side column's range.

### B: a sharper cover

3. Now Playing's covers are decoded at 384 px (`util.rs:16`), so a 512 px one would be stretched.
   `ArtworkCache` takes the size from its tier, and Now Playing's asks for 512. Detail pages and mosaics
   keep 384.
   - **The mini-player is the risk.** It draws the same cover at 180 px at most, and Slint shrinks
     images without mipmaps, so its card could start to shimmer. If it does, the tier decodes 512 only
     while the window is filled.
   - **Aurora's colours are read off this cover**, so they can shift by a shade. Compared on a few
     albums before and after.
4. Measured in release builds of `main` and this branch, with Now Playing open and after skipping ten
   tracks. By arithmetic the eight cached covers take 2.6 MiB more and the two on the GPU 0.9 MiB. Over
   20 MB in total is a stop.

Tests this breaks, fixed here: `artwork_cache_tests.rs` (the constructor), and `cross_tier.rs` gains the
new size in its list. Docs: `COVER_SIZE`'s comment, which calls itself the largest cover painted.

Check by hand: the three window sizes in the table, a tall narrow window, a wide short one, a long title
in two scripts, lyrics following the song after a switch, the timing editor's width against today's, a
cover smaller than 512 px, a station logo, a 200 % display, and the mini-player's card.

## Phase 3: The backdrop runs under the titlebar and the player bar

1. **Collapse first, with nothing changing on screen:** `surface-ink.slint` and
   `backdrop-icon-button.slint` come out of the mini-player, which is checked before going on.
2. `now-playing-view.slint`: the backdrop reaches past the view by the titlebar above and the bar below.
   The titlebar's 32 px becomes `Theme.titlebar-h`, and is 0 under the system's. The content panel stops
   clipping while `full-window-shown`.
3. `now-playing-bar.slint`: on `full-window-shown` its fill clears and its inks become the backdrop's.
   - The fill, the seek bar's seam mask and the play glyph follow a float, not an eased brush: they must
     still change at once with KDE's unfocused tint.
   - A hairline marks the bar's top edge, or lyrics and Up Next rows would be cut in mid-air.
   - `ShuffleButton`, `QueueButton`, `OverflowMenu`, `VolumePopup` and `QualityChip` take the ink on
     their button only.
4. `custom-titlebar.slint`: its fill clears, and the name and window buttons take the backdrop's inks,
   in the Windows and KDE styles. macOS's lights keep their colours, and Close keeps its red.
5. Measured in release builds: CPU with the visualizer running and with lyrics following, both layouts
   against `main`.
6. Tests this breaks, fixed here: `caption_tests.rs` if the window buttons' default colours move.
   `palette_fade.rs` and `opacity_layers.rs` walk the new files, so each eased ink carries its gate.
7. Docs: `ui-patterns.md`'s catalogue gains the two shared components.

Check by hand: a light and a dark theme, each on aurora and on the blurred cover; a white cover, a black
one and none; every control in the bar at rest, hovered, lit, disabled and with the keyboard's ring; the
seek bar plain and as a waveform; the live pill; both titlebars and the three button styles; an unfocused
window on KDE; opening straight into the whole window on a light theme; and the mini-player with its
backdrop on and off.

## Phase 4: Tests

## Out of scope

- From the issue: system full screen, hiding the taskbar or panel.
- A player bar that hides itself. What it would need, going by sonora's fixes: it stays for a hover, a
  drag, an open menu, the keyboard's ring and a pause, and the first click only brings it back.
- Larger lyrics text. Rust measures every line at one fixed size, so it is a change of its own.
- Opening Now Playing at launch, or again after the mini-player. Neither happens today.
- New README screenshots, which are yours to take.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and every catalog finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
