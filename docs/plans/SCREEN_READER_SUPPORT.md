# Plan: screen reader support (#36)

Status: Phases 1 to 4 are done, their checks passed on Linux and Windows. Phase 5 is built and its
checks passed on both, except two on Linux that open a file dialog. Phase 6 is next, once those
pass. Each phase is ticked here in its own change. Windows checks use UI Automation and Narrator,
which ships with Windows; NVDA isn't checked.

- [x] Phase 1: buttons and icons
- [x] Phase 2: switches, choices, sliders and fields
- [x] Phase 3: track lists, the queue, card grids, the sidebar and tabs
- [x] Phase 4: regions, pictures, menus and dialogs
- [x] Phase 5: announcements
- [ ] Phase 6: Tests

## What changes for the user

Today a screen reader (Orca, NVDA, Narrator) finds Tunebirch's window but little in it. A text
reads as text. A button with only an icon reads as its ligature name ("chevron_right",
"favorite"), and none of them says it's a button. A switch doesn't say if it's on, a slider not
where it sits, and a track list says "list" but not which row is picked or playing. Only a notice's
title is announced when it appears.

After this lands:
- Every button, switch, chip, slider, dropdown, tab, menu entry, card and row is read by name and
  kind: "Next, button", "Gapless Playback, switch, on" (on Linux "toggle button, pressed"),
  "Crossfade duration, slider, 2.5" on Linux (Narrator says a percentage).
- An icon-only button's name is its tooltip's words. One without a tooltip gets a name and still
  no tooltip.
- A toggle in the bar is a button that says whether it's pressed: "Shuffle, toggle button,
  pressed".
- A track row reads "Hey Jude, The Beatles", and the screen reader adds "12 of 4,302". The playing
  row says it's playing, a picked row that it's selected.
- A card reads its title, and its place in the grid.
- The sidebar, the page, the queue panel and the player bar are named areas, said as the screen
  reader moves into one. The page's is named for the page.
- A menu entry acts and closes its menu, and says On, Off or its value. The rating is a slider from
  0 to 5.
- A dialog's title is announced as it opens, and its card is a region named for it.
- The next track is announced while music plays, and so is a scan you started finishing. Pause,
  resume and the seek position say nothing.
- A screen reader can press any of these through its own commands (NVDA's object navigation,
  Orca's flat review), so the app is usable from the screen reader before #37 lands.

What keeps working:
- Nothing looks or behaves differently without a screen reader: no new tooltip, no layout change.
- Every notice is still announced, the undo notice included, now with its message.
- Scrolling and memory without a screen reader. Slint builds the accessibility tree only once a
  screen reader asks for it (`i-slint-backend-winit-1.19.1/accesskit.rs:111-119`); until then a
  row created costs one coalesced timer per event-loop turn (`accesskit.rs:208-222`).
- With a screen reader running, a long list still describes only its instantiated rows. A
  rebuild materializes a `ListView`'s visible range only (`generator/rust.rs:1594-1599`).
- Settings search matches as before: the controls reuse each row's label and description, which
  stay declared once.

## Decisions

- **The role lives in the shared component, the name at the mount.** The component binds its own
  state (checked, value, enabled, selected) and default action. A mount overrides
  `accessible-label` directly, the root's binding being a default. Slint's own widgets are built
  this way (`widgets/fluent/button.slint:33-42`).
- **Icon glyphs are silent, and so is a text inside a control that names itself.**
  `accessible-role: none` on `MaterialIcon`'s `Text` covers all 69 mounts. A pill's, tab's or menu
  entry's own `Text` goes silent too, or it reads twice (`fluent/button.slint:90,99` does the
  same). The role must be a constant (`passes/lower_accessibility.rs:32-36`), so it sits in the
  component.
- **An icon-only button's name is its tooltip text.** `IconButton` and `PillButton` default
  `accessible-label` to `tooltip-text`, one string per action. A tooltip that states a state
  ("Repeat: off", "Shuffle: on", "60%") gives way to a stable name plus `accessible-checked` or a
  value.
- **A toggle in the bar is a checkable button; a Settings toggle is a switch.** The bar's look like
  buttons, as Slint's checkable `Button` does. A `ToggleSwitch` is a switch. Slint 1.19.1 leaves
  Switch out of the screen reader's Focus action (`accesskit.rs:823-839`, slint#15340, fixed after
  1.19.1); keyboard focus is #37's anyway. On Linux the two sound alike: AccessKit hands a switch
  to Orca as a toggle button (`accesskit_atspi_common/node.rs:115`), so it reads "pressed" or "not
  pressed" there and "on" or "off" only on Windows.
- **What one click opens and the next closes is a toggle too**: the queue button, a collapsible
  section's header, the timing editor's words. AccessKit's Linux layer
  (`accesskit_atspi_common` 0.21.1) has no mapping for `accessible-expanded`, so Orca says nothing.
  On Windows it takes the plain press away (`accesskit_consumer/node.rs:674-689`), and Slint drops
  the collapse request sent instead (`accesskit.rs`, `handle_request`). It stays right for what
  closes by itself, a dropdown, with `accessible-action-expand` bound.
- **Whatever a click does, the screen reader can do.** Every activatable control binds
  `accessible-action-default` to the callback its click runs, and every slider increment,
  decrement and set-value to its commit path. Slint offers the action only when one is bound
  (`accesskit.rs:929-932`).
- **A slider speaks a bare number in its setting's unit.** Slint's bridge parses the value as a
  number and AT-SPI carries nothing else, so the unit stays in the readout beside it, a text of its
  own. Narrator says the number as a percentage of the slider's range. The number is written
  with a point whatever the locale, or the bridge can't parse it, and a step is whole for the same
  reason. While a screen reader is on the seek slider its value holds until a seek, a restart or a
  new track moves it, Orca speaking every change. A step arrives as a number worked out from that
  held value and stopped at the bounds, so the slider applies it to the live position instead. Asking
  for exactly 0:00 while the held value is within a step of it counts as a step back. A UI Automation
  client focuses the slider again before each value it sets, so the held value outlasts that too.
- **A dropdown's value is its trigger's text**, a selected `list-item`, AT-SPI carrying no text for
  a combo box and Orca reading its one selected child. So its options are radio buttons, checked
  and never selected. Narrator reads the value once on landing, and the selected item after it when
  a pick changes it. AccessKit drops a UI Automation Select on the option already picked, so the
  list stays open there until Escape.
- **A control a screen reader can focus holds that focus itself.** Slint offers focus by role
  (`accesskit.rs:824-839`), and a request on an element that doesn't take focus walks on, through
  its children first, to the next item that does (`move_focus`, `i-slint-core/window.rs`): from the
  sidebar, My Library's filter. Narrator sends one at each move while it syncs its cursor with the
  focus. So the element carrying the role takes a zero-size `ScreenReaderFocus` as its first child,
  off Tab's walk, its keys bubbling on to `ShortcutScope`, which holds the dialog, the welcome card
  and the notifications too. The checkboxes, dropdowns, sliders, list items and tabs take it as
  well, and so do the menu entries; a switch joins with the Slint that fixes slint#15340. Slint
  leaves the focus on a destroyed item and drops it from one a clip other than a scroller's hides,
  so a control that unmounts or is clipped away while focused (a pressed Clear, the docked queue's
  Close, a row scrolled away) leaves the keys nowhere until focus moves again. One whose top-left
  corner a clip cuts off, where `ScreenReaderFocus` sits, can't take the request at all, which walks
  on to the next control.
- **A row's position is `accessible-item-index` and `accessible-item-count`, never a string.** The
  screen reader says "12 of 4,302" in its own language (`accesskit_atspi_common/node.rs:395-402`).
  Orca says it only with its "speak position in set" option on, which starts off, and its "List with
  9 items" counts the rows on screen, AccessKit giving the list itself no count.
- **A track is spoken one way.** `TrackSpeech` holds `label(title, artist)`, which rows, the bar and
  the announcer call, and `row-label(title, artist, playing)` for the rows that can be playing.
  "Playing" is in the name because Narrator reads a list item's description only on Insert+0, at
  every verbosity level; the album and length stay there. A missing artist is left
  out rather than read as unknown. `SpokenText.joined` under it holds the one joining string, which
  cards and lyrics use too. What is playing goes through `Player.spoken-source`, the drawn
  `source-*` strings carrying direction marks and "Unknown artist".
- **A button inside a row is read with it**: Orca adds "In Favorites, toggle button, not pressed" to
  each track row and "Remove from Queue, button" to each queue row. Beside the row instead, the
  button would double the stops down a list.
- **A heart is named "In Favorites"**, and so are that fact about a duplicate copy and the smart
  playlist editor's field. Greek, Spanish, Italian, Brazilian Portuguese and Turkish translate the
  heart's tooltip, "Favorite", as "Add to favorites", which is wrong for a state.
- **A card works out its own place.** Seven grids each hold a `ListView` and share only
  `EntityCard`, so the card takes its row, its column and the columns of a full row, and
  `GridPlaces.card-count` gives the list's count: whole rows times the columns, plus the last row's
  cards. No Rust, and every grid, built or paged, gets it. Reading the first and last row moves no
  fetch.
- **A row is selectable only while it is selected.** Orca says "not selected" on every selectable
  list item that isn't (`speech_generator.py:1873`), so a flat `true` would add it to each row of a
  library. On Windows it would also cost each row its plain press
  (`accesskit_consumer/node.rs:674-689`). A selected item still answers Narrator: AccessKit drops a
  Select on it (`accesskit_windows/node.rs`, `set_selected`), but Narrator asks to remove it from
  the selection instead, which arrives as the plain press. So a picked row plays, a picked card is
  unpicked and the current tab clears its filter. The current sidebar and Settings entries aren't
  selected while a press on them still does something, closing Now Playing or ending a search, for
  a client that only sends Select. Tabs stay selectable, Orca saying nothing there.
- **A row whose click ticks it is a checkbox**: the two playlist pickers, their Select all, the
  mosaic picker's covers and the duplicate finder's copies. It is Phase 2's rule, and it presses
  both ways on Windows.
- **The duplicate finder's rows give no place**, its list counting headers and copies alike. The Top
  Result is a button, being one card and no list.
- **Regions:** the sidebar is `navigation` ("Navigation"), the content panel `main` (named with the
  page's sidebar name, or "Now Playing" while that is open), the queue panel `complementary`
  ("Queue"), the player bar and the miniplayer `region` ("Player"), the title bar
  `window-title-bar`. Each needs its name, Orca calling all of them a landmark. The queue's role sits
  inside the panel's clip, so a closed one isn't listed, and the miniplayer's and the title bar's on
  a child, their roots being `if` branches' roots.
- **Menu entries are buttons.** A ticked entry is a toggle, and so is a flyout's opener, checked
  while its flyout is open, `accessible-expanded` being no use here (above). One worded as its next
  action ("Remove from Favorites") is a plain button, and so are the Equalizer, ReplayGain and
  quality rows, which open something else, their On, Off or rate being the description. Slint has no
  menu roles (slint#14989).
- **A menu entry closes its own menu after it acts.** A screen reader's press is no mouse event, so
  it reaches no popup's close policy, which the pill menus, a text field's menu and a station's
  history had left it to.
- **What a menu says while a control in it is focused is what a press changed.** Orca speaks every
  change of the focused control's description. So the sleep timer's row says the time left when the
  menu opened, and a stepper's buttons are described by the value they step. Narrator ignores such a
  change, so on Windows the value between the buttons is a live region once one is pressed.
- **A dialog's card is a `region` named for its title, and the title is a polite live region**, so
  opening announces it. Keeping the screen reader inside isn't possible here (Out of scope).
- **What happens on its own is spoken by one `LiveAnnouncer`**, mounted once beside
  `NotificationStack`, after both branches, so the main window and the miniplayer share it. It is a
  1 px `Rectangle` with a text role, so it draws nothing. Slint has no call that announces a string,
  and an AT-SPI announcement fires when a live node's name changes
  (`accesskit_atspi_common/node.rs:619-634`) or a named one appears (`adapter.rs`' `add_node`).
  - It speaks `Player.spoken-source` whenever the source changes while `Player.vm-is-playing`: a
    track by its id, a station by its address and song. So a restored queue at startup, pause, resume
    and a retag of the playing track stay silent, and the next of two tracks with one name is spoken.
  - Resuming a station reconnects it, which clears its song and sets it again. So a station with only
    its name says nothing, and its song isn't said again if it was the last one spoken. Another
    station playing that song is spoken.
  - A track still waiting to be said is dropped once it is off the deck, as when a station starts.
  - It speaks a scan ending only for a scan that was asked for and finished. A track starting within
    the same wait is said with it, in one announcement.
  - It waits half a second first. Orca drops an announcement that comes within 0.1 s of another, and
    a track often starts as a notice goes up: the undo notice when an album replaces a built queue,
    the failure notice when a file won't play. Several presses of Next speak only the last track.
  - It empties its words before the next ones and a few seconds after, so the same words can be
    spoken twice and no stale ones are found. It is hidden while empty: Orca stops on a nameless
    element at the end of the window, and hears an emptied region as an announcement.
  - On Windows it leaves out what the focused control just said, Narrator reading that again when its
    name changes: the bar's track button, or the track or queue row that starts playing. Each writes
    the words to `TrackSpeech.said-by-focus` as its name changes, so one that is gone, or whose words
    stay the same, silences nothing. The words are dropped after the wait even when nothing is
    announced, as when Next is pressed while paused, and while an earlier announcement is still up.
  - A notice keeps its own live title, which says the message too, two live texts in one card losing
    the second the same way.
- **A scan says it finished; the progress ticks can't.** `library::scan::start`, the one way in for
  a scan that was asked for, bumps `AppState.requested_scan_finished` on `ScanOutcome::Completed`.
  Reading it off a last tick in `Finishing` would miss an empty folder, which never publishes one,
  announce a scan whose last write failed, and lose a tick the `watch` channel overwrote. The
  reconcile has its own path, so it stays silent.
- **Lyrics are readable on request and never announced; the visualizer stays silent.** A sung line
  spoken would talk over the music, and the visualizer's `Path`s have no role already.
- **A picture that decorates is silent; a cover that stands alone is named for its album**, or for
  what is playing where there is no album. A cover inside a card or row stays silent, the card or row
  carrying the name.
- **Every word is an `@tr` in `.slint`**: a string Rust fills renders untranslated. A format joining
  title and artist takes positional `{0}`/`{1}` and a `// Translators:` line.

## Structure

Paths are under `crates/tunebirch-ui/ui/` unless they start with a crate.

| File | Owns |
|---|---|
| `components/material-icon.slint`, `components/tooltip.slint` | the glyph and the tooltip's pill, silent |
| `components/icon-button.slint` | button role, name from `tooltip-text`, enabled, default action, for it and its subclasses (`MiniIconButton`, `AccentGlyphButton`, `AccentDiscButton`, `CardFavoriteButton`, `RemoveRowButton`) |
| `components/action-pill.slint` | `PillButton`: name from its text or its tooltip, its `Text` silent |
| `components/{caption-buttons,macos-traffic-light,search-bar,quality-chip,collapsible-section-header}.slint`, `components/settings/section-button.slint`, `components/now-playing/play-button.slint`, `components/now-playing/timing-editor/timing-editor.slint`, `views/browse/breadcrumb-bar.slint`, `views/search/{recent-searches,songs-section}.slint`, `layout/sidebar.slint` | the buttons outside `IconButton` |
| `components/screen-reader-focus.slint` (new) | where a screen reader's focus request lands, the first child of every control it can focus |
| `components/settings/toggle-switch.slint` | switch |
| `components/settings/{chip-group,choice-list,color-dot-grid}.slint` | radio group and radio buttons |
| `components/dialog/toolbar-chip.slint`, `views/radio/{facet-chip,suggestion-pill}.slint` | the `FilledChip`s that are buttons |
| `components/settings/dropdown.slint` | combobox, its options |
| `components/spoken-slider.slint` (new) | a slider's role, value, range, step, actions and focus target, under every slider |
| `components/settings/{setting,preamp,eq-band}-slider.slint`, `components/now-playing/seek-row.slint` | each slider's unit, and the mapping to the track it draws |
| `components/now-playing/volume-slider.slint` (new) | "Volume", its once-per-step emit and its commit, for both volume popups |
| `components/rating-slider.slint` (new) | "Rating", 0 to 5, round the stars in a menu and on Now Playing |
| `globals/player.slint`, `tunebirch-views/src/ui/shell/bridge.rs` | what the seek slider says while held, and which moves are spoken; Repeat's name and the player area's |
| `components/now-playing/volume-trigger.slint` | the volume button's name |
| `components/{single-line,multiline,labeled}-input.slint`, `now-playing/timing-editor/inline-field.slint` | a field's name and placeholder |
| `globals/{spoken-text,track-speech}.slint` (new) | how two parts are joined, how a track is spoken, and what a focused control just said |
| `components/hover-button.slint` (new) | the stand-in for a button drawn only under the pointer |
| `components/track-list/{track-list,track-list-row,track-list-cell,track-title}.slint` | the list's name and count, a row as a list item |
| `views/queue-panel/{queue-row,queue-panel}.slint` | the queue as a list, the panel as a landmark |
| `components/grid/entity-card.slint` | a card as a list item, and its place |
| `components/grid-geometry.slint`, the seven grids, `components/grid/horizontal-card-strip.slint` | the count (`GridPlaces`), the list's name |
| `globals/sort-direction.slint` (new) | a sort's arrow and its words |
| `components/track-list/track-list-header.slint`, `components/{sort-pill-row,sort-menu-popup}.slint` | which field sorts, and which way |
| `components/tab-bar.slint` | tab list and tabs |
| `layout/sidebar.slint`, `components/nav-row.slint`, `views/settings/settings-nav.slint` | the navigation landmark and its entries, Settings' categories |
| `components/now-playing/lyrics-panel.slint`, `tunebirch-views/src/ui/now_playing/lyrics/follow.rs` | a lyric line as a list item, the seek by row |
| `app-window.slint` | `ShortcutScope` round the overlays too, so a control focused in one passes its keys there; the content panel as `main`; the announcer's mount |
| `layout/now-playing-bar.slint`, `views/mini-player.slint`, `components/custom-titlebar.slint` | player regions, title bar |
| `components/artwork-image.slint`, `now-playing/now-playing-cover.slint`, the backdrop stacks | pictures |
| `components/{context-menu,rating-menu-row}.slint`, `components/now-playing/{overflow-row,flyout-option,flyout-stepper,sleep-timer-flyout}.slint` | menu entries, each one's role and press |
| `components/now-playing/{overflow-menu,lyrics-menu}.slint` | which entries toggle, and their names |
| `components/{pill-overflow-menu,text-edit-menu,station-facts}.slint`, the two `tab-pills.slint` | entries closing their own menu |
| `components/dialog/{modal-card,dialog-header,notification-card}.slint` | the dialog region and title, the notice's message |
| `components/live-announcer.slint` (new) | the one live region for what happens on its own, and when it speaks |
| `globals/library-settings.slint` | `scan-finished-tick`, which the announcer watches |
| `tunebirch-app/src/state/mod.rs`, `library/scan/mod.rs` | `requested_scan_finished`, bumped by `start` |
| `tunebirch/src/boot/ui_setup/{subscribers,install}.rs` | the signal carried to the tick |

Lines now (`wc -l`): `app-window.slint` 762, the announcer's mount included. The next largest are
`output-section.slint` 475, `scan/mod.rs` 442, `track-list-row.slint` 439 and `queue-panel.slint`
412. Nothing else comes near 800.

Duplication collapsed first:
- **The ligature reading**, silenced once in `MaterialIcon` rather than at 69 mounts.
- **A button's name and its tooltip**, one string: the name defaults to the tooltip, so a reworded
  tooltip renames the button too.
- **The focus target**, one `ScreenReaderFocus` rather than a bare `FocusScope` restated in every
  control.
- **A track's spoken form**, composed once in `TrackSpeech` before any row reads it (Phase 3), so
  the track rows, queue rows and the announcer can't drift apart.
- **A Settings control's name**: the row's label and description pair, already declared once
  (`ui-patterns.md`), names its control. Nothing is re-spelled.
- **A slider's arithmetic**: `SettingSlider` maps its setting's unit to the track once, rather than
  each section with a slider doing it.
- **The volume's emit and commit**, once in `VolumeSlider` rather than in each volume popup.
- **Repeat's name with its mode**, `Player.repeat-label` for the bar, the miniplayer and the overflow
  menu.

## Prior art

- **Slint's own widgets**, `i-slint-compiler-1.19.1/widgets/`.
  - Taken: role on the root and a role-less touch area inside (`fluent/button.slint:33-42`), inner
    `Text`/`Image` at `accessible-role: none` (`:90,99`), the switch's checked and default action
    (`fluent/switch.slint:34-44`), the slider's value, range, step and actions
    (`fluent/slider.slint:16-36`), the tab's index and selection (`fluent/tabwidget.slint:48-56,
    113-115`), and the list item (`fluent/components.slint:49-53`).
- **sonora**, gpui over AccessKit, GPL-3.0: read for design only.
  - Taken: an icon-only button takes its tooltip as its name (`crates/ui/src/button.rs:814-822`);
    rows carry their position and the set's size (`AGENTS.md:100-105`); a toast is the live
    status (`crates/ui/tests/a11y_tree.rs:320-334`).
  - Not taken: the `debug_assert!` on a nameless button. Slint has no runtime hook, so a walk over
    the tree is the equivalent, left for Tests.
- **nori**, the one Slint music player here.
  - Taken: a row as a `list-item` with `accessible-item-selected` (`crates/desktop-ui/ui/app.slint:2875-2876`).
  - Not taken: the row and the button inside it both named with the title, which reads twice
    (`:5904-5910`); no item index or count; the seek bar without a role (`:1876`).
- **Strawberry** sets `accessibleName` to a stylesheet hook, so the player buttons read
  "MenuPopupToolButton" (`src/core/mainwindow.ui:121`, `data/style/strawberry.css:38-63`). A name is
  for the screen reader only. **fooyin** has no accessibility code.

## Phase 1: buttons and icons

1. **`material-icon.slint`** and **`tooltip.slint`**: `accessible-role: none` on the `Text`. A
   tooltip is drawn inside its button, so on hover the name would read twice.
2. **`icon-button.slint`**: `accessible-role: button`, `accessible-label: root.tooltip-text`,
   `accessible-enabled: root.button-enabled`, and `accessible-action-default` running the click.
   The five subclasses inherit it.
3. **`action-pill.slint`**, `PillButton`: the same, its name the text or else the tooltip, its
   description the tooltip where both show. The label `Text` goes silent: compact, it stays mounted
   at alpha 0 (`:103-120`), which leaves it exposed, alpha being no hiding.
4. **The buttons outside `IconButton`**:
   - `SectionButton`, the caption buttons and the macOS traffic lights, `PlayButton` (Play or Pause,
     without the hold its tooltip adds), and `SearchBar`'s clear button;
   - the sidebar's collapse button, the quality chip (its tooltip's verdict as the description),
     Browse's breadcrumb pills, the timing editor's footer buttons;
   - Search's recent terms, each with its remove, "Clear all" and "Show all songs";
   - `CollapsibleSectionHeader`, checkable, checked while its section is open.
5. **Mounts**:
   - Every icon-only mount without a tooltip takes a name. The inventory: `notification-card.slint:322`,
     `playlist-grid.slint:111,124,135`, `library-tab-band.slint:246`, `browse-view.slint:63,72`,
     `queue-panel.slint:256`, `queue-row.slint:222`, `station-card.slint:104,116,129,142`,
     `now-playing-view.slint:85,108`, the three `CardFavoriteButton` and four `RemoveRowButton`
     mounts.
   - Every toggle (shuffle, repeat, favorite, pin, the queue button and the like) takes a stable
     name, `accessible-checkable: true` and `accessible-checked`. Repeat's name carries its mode.
6. **`screen-reader-focus.slint`** (new): `ScreenReaderFocus`, mounted first in each of the 16
   elements carrying the button role, as Decisions says; `app-window.slint` mounts the dialog, the
   welcome card and the notifications inside `ShortcutScope`.
7. **Translations**: `scripts/update-translations.py`, then every catalog finished: no empty
   `msgstr`, no `#, fuzzy`.
8. **Docs**:
   - `ui-patterns.md` gains the contract: the role in the component, the name at the mount, glyphs
     and a named control's own text silent, the tooltip as an icon-only button's name, whatever a
     click does bound to the default action, the focus held by `ScreenReaderFocus`, and
     `ShortcutScope` the only `FocusScope` that handles keys.
   - `slint-pitfalls.md` gains an Accessibility section:
     - the role is a constant;
     - `accessible-role: none` hides an element but not its children (`i-slint-core/accessibility.rs:80-124`);
     - a clip, `visible: false` among them, marks a subtree hidden rather than removing it;
     - alpha or `opacity` 0 stays exposed;
     - a `Text` takes its role and label by itself (`passes/lower_accessibility.rs:66-77`);
     - `accessible-expanded` is silent on Linux and can't be collapsed from Windows;
     - a screen reader can focus a role, not an element.

**Hand checks on Linux** (KDE Plasma, `cargo mcp`, and Orca), passed:
- Through the MCP server, `query_element_descendants` with `matchElementAccessibleRole: Button`
  across the main window, the miniplayer and Settings: no button has an empty label. No element is
  labelled with a ligature (`favorite`, `chevron_right`, `close`).
- `invoke_accessibility_action` `Default_` on Next advances the track; on Shuffle it flips, and
  `accessible_checked` follows.
- Orca on a button in the bar: "Previous, button", "Shuffle, toggle button, not pressed". Its flat
  review over the bar reads each control once, and a compact pill its name once.
- A German catalog: the names come out in German.

**Hand checks on Windows 11** (Narrator, after the pull), before Phase 2 starts:
- The bar, the miniplayer and the title bar: each button is read once, by its name, and none as a
  ligature. A toggle says whether it's on, and the screen reader's own press flips it.
- Narrator moving over the bar's, the title bar's and the sidebar's buttons, with My Library's
  filter mounted, leaves the keyboard where it was. Through UI Automation, the `SetFocus` it sends
  puts the focus on that button, and a shortcut key after it still reaches `ShortcutScope`.

## Phase 2: switches, choices, sliders and fields

1. **`toggle-switch.slint`**: `switch`, checkable, `checked`, enabled, and a default action that
   toggles through the path a click takes, `manual` included.
2. **Chips**: `ChipGroup`, `ChoiceList` and `ColorDotGrid` become radio groups. Each chip, row or
   dot is a `radio-button`, named by its text (its `Text` silent), checked when selected, with a
   default action. The role goes on `ChipGroup`'s own `Chip` and not on `FilledChip`, whose other
   hosts (`ToolbarChip`, `FacetChip`, Radio's `SuggestionPill`) are buttons and take that role here.
3. **`dropdown.slint`**: `combobox`, its value the current label, expandable, expanded while the
   popup is open, `accessible-action-expand` opening it. The trigger's text is a selected
   `list-item`, and each option a radio button, checked when it is the current one.
4. **Sliders**: all through `SpokenSlider`, `accessible-value` a number in the setting's unit, with a
   range and step, and increment, decrement and set-value through the commit a drag release makes:
   - `SettingSlider`, `PreampSlider`, the crossfeed strength, the EQ bands (named for their
     frequency);
   - the seek slider, "Position", its value the elapsed whole seconds;
   - the volume popup's bar and the miniplayer's, "Volume", its value the percentage;
   - the `IconButton` inside `VolumeTrigger`: "Volume", its description the percentage, or "Muted".
5. **Settings mounts**: every control under a `SettingRow` or `SettingRowStacked`, and under the
   welcome card's rows, takes `accessible-label` and `accessible-description` from the row's
   declared pair, through `parent`. A control outside a row, in the EQ or correction dialogs, takes
   its own. A row that binds `disabled` (12 mounts, Find lyrics' done in Phase 1) hands the same
   condition to its control's `enabled`, the row's overlay stopping the pointer and not a screen
   reader's press; the three chip rows among them unmount their chips instead.
6. **Fields**:
   - `SingleLineInput` and `MultilineInput` take a `spoken-label` and hand it, with `placeholder`,
     to their `TextInput`, and the faked hint `Text` goes silent;
   - `LabeledInput` hands its caption to the input as its name;
   - the timing editor's `InlineField` is named for the line or time it edits, a button until it
     is opened;
   - `SearchBar` is named "Search";
   - the fields and dropdowns with no caption of their own (a smart playlist's rules and limit, a
     parametric band, a credit, the lyrics box, a pasted profile) are named where they sit.
7. **`Checkbox`** is drawn only. A host where it stands alone (`column-toggle-popup.slint`,
   `overflow-menu-section.slint`, `duplicate-row.slint`) is a `checkbox` named for its line. In a
   track row or card it mirrors the row's selection, so it is silent there and the row says
   selected (Phase 3).
8. **Translations**, as Phase 1.
9. **Docs**: `ui-patterns.md`, that a row's declared pair also names its control, a slider goes
   through `SpokenSlider` and a field through `spoken-label`; `slint-pitfalls.md`'s Accessibility,
   what a slider's value and a combo box's have to be.

**Hand checks on Linux**, passed:
- MCP: a sample switch per Settings category reads role `Switch` with its row's label, and
  `Default_` flips it and persists across a relaunch. `Increment` on Crossfade duration moves and
  persists it, and `Expand` opens a dropdown.
- Orca: "Gapless Playback, toggle button, pressed", "Crossfade duration, slider, 2.5", a chip
  group read as radio buttons with the picked one checked, a dropdown with its current value.
- The seek slider, focused by Orca for half a minute of playback, stays quiet, and speaks where an
  increment lands. A Right arrow there speaks the new position once, and so do Previous restarting
  the song, Repeat One starting it again and a seek from the desktop's media controls.
- Position set over AT-SPI to the value it reads plus 5, after that half minute, moves the song 5 s
  on from where it is, and so it does when the slider is focused again just before. A step back
  that stops at 0, from a spoken 3 or in a track that started with the focus there, goes 5 s back
  from where the song is, and a step on at the end plays the next track.
- The volume button's description is "Muted" while muted.
- A switch in an unavailable row reads as unavailable, and `Default_` doesn't flip it.
- A German catalog: the names and readouts translated, and Crossfade duration still says its number
  and moves, its AT-SPI minimum increment 1.
- By eye, unchanged: the sliders on the Settings cards and in the equalizer dialog, both volume
  popups, the seek bar.

**Hand checks on Windows 11** (Narrator): a switch says on or off, a slider moves and says
its value, a dropdown opens and reads its value once, and a chip group says which chip is picked. A
step on Position after half a minute of playback moves on from where the song is, and Crossfade
duration steps in German. A step back on Position, half a minute into a track that started while it
had the focus, goes back 5 s rather than to the start: its value reads 0 there, and a step back
stopped at that minimum would arrive as 0.

## Phase 3: track lists, the queue, card grids, the sidebar and tabs

1. **The shared pieces** (new): `globals/spoken-text.slint`, `globals/track-speech.slint`,
   `globals/sort-direction.slint` and `components/hover-button.slint`, with `// Translators:` lines.
2. **`track-list.slint`**: the `ListView` takes its count from the model and its name from
   `spoken-label`, "Songs" unless a detail passes its album, artist, genre or playlist.
3. **`track-list-row.slint`**: the root is a `list-item`.
   - `accessible-label` is `TrackSpeech.row-label`, or "Loading…" while `pending`;
     `accessible-description` is the album and length.
   - Its index, its selection, and a default action playing it as a double-click does.
   - The cell texts (`track-list-cell.slint`, `track-title.slint`) go silent. The drawn heart is
     mounted only under the pointer, so a `HoverButton` carries "In Favorites", its state and its
     press. It is hidden through `visible`, an `if` having let Orca hang (`slint-pitfalls.md`).
   - A file with no database row has the id "nothing playing" has, so `playing` tests for it.
4. **`queue-row.slint`** and **`queue-panel.slint`**: the same, with the queue's index, its count,
   and playing as `row-index == Queue.current-index`. A `HoverButton` carries "Remove from Queue".
5. **Grids**:
   - `entity-card.slint` is a `list-item`: named by its title, the raw property rather than the
     drawn one with its leading U+200E, described by its subtitles and its play count. Its press
     picks while a selection is live and opens otherwise, as its click does.
   - `artwork-image.slint`'s images are silent, the card or row carrying the name.
   - each grid passes the card its row, column and columns, and gives its list a name and a count.
   - `horizontal-card-strip.slint` is a list named by its heading, indexed within the strip.
6. **Sidebar**: each `NavRow` is a `list-item` named by its label, which stays bound while the
   collapsed rail unmounts its text. The entries' column is the list, and each entry is given its
   place, its nav index not being its order. `settings-nav.slint` mounts the same rows; the button
   its rail has for Search is a toggle and overrides the role.
7. **`tab-bar.slint`**: the bar is a `tab-list` with the count, each `TabBarCell` a `tab`, its two
   texts silent. The measuring ruler is hidden, so its cells aren't read.
8. **Every other list**:
   - list items: `now-playing/up-next-list.slint`, `dialog/pick-list.slint`,
     `dialog/kept-out-body.slint` (no press, having no click), `dialog/duplicate-row.slint`'s
     headers, the timing editor's `timing-row.slint`, `views/browse/folder-row.slint`;
   - checkboxes: `dialog/selectable-picker.slint`'s rows and Select all, the copies in
     `dialog/duplicate-row.slint`, unavailable where one can't be picked, and the covers in
     `dialog/playlist-mosaic-picker.slint`, named "Cover 1" and on, a candidate being only a path;
   - lyric lines: list items described by their romanization and translation. A synced one seeks
     through `Lyrics.seek-to-row`, the click finding its line by position.
   - The dialogs' lists carry a count and no name, Phase 4's region naming the card.
   - `meta-chip.slint` has no role of its own, a mount being unable to take one off, so a chip
     standing alone (a hero's, the station's live label) takes `text` at its mount.
9. **The bar's track info** (`now-playing-bar.slint`): a button named by `Player.spoken-source`,
   checked while Now Playing is open.
10. **Sorting**: `track-list-header.slint`'s `HeaderCell`, `SortPillRow` and `SortMenuPopup` are
    described by `SortDirection.spoken`.
11. **Translations**, as Phase 1.
12. **Docs**: `ui-patterns.md`, the contract of a row, a card and a button under the pointer;
    `slint-pitfalls.md`'s Accessibility, what `accessible-item-selectable` costs.

**Hand checks on Linux**, passed:
- MCP:
  - Songs' list reports the library's track count;
  - a row reads "title, artist" with its absolute index after a scroll to the middle;
  - the playing row's name ends with "Playing";
  - a picked row is `accessible_item_selected`, and only a picked one is selectable;
  - an album card's index is `row * columns + column`, and the grid's count is the filtered total, a
    short last row included;
  - `Default_` plays a row, opens a card, picks a tab and seeks from a synced lyric line;
  - "In Favorites" and "Remove from Queue" work with the pointer elsewhere.
- Orca on Songs at 50k tracks, its "speak position in set" option on: arrowing through rows reads
  "Hey Jude, The Beatles, 12 of 50,000", with no "not selected". The collapsed sidebar reads its
  names, a tab bar reads "Albums, tab, 2 of 4", and a sorted header which way it sorts.
- Orca: a duplicate copy is a checkbox reading its file name and what its row draws,
  and moving through the finder doesn't hang. A favorite's heart reads "In Favorites, toggle button,
  pressed". The current sidebar entry isn't selected while Now Playing is open, nor the current
  Settings category during a search. The playing row says "Playing" with its name. A finder row's
  chips and a hovered queue row's remove button aren't read as extra elements, while a hero's chips
  and a station's live label still are read.
- Orca: Favorites' three lists read their rows and counts, and taking a song out says so. A file
  kept out of the library reads its name, folder and date, and Bring Back and Copy All Paths act.
- AT-SPI: text that has faded out isn't listed, the page's count with an album or a station open and
  the export dialog's .zip hint with fewer than two playlists ticked.
- By eye, unchanged: a track row's heart, the queue's remove button, the sort arrows, the tab bar's
  compact flip, the collapsed sidebar, the duplicate finder's copies, and the chip groups in
  Settings ▸ Window.
- AT-SPI: no row, card or tab answers "Unknown object" after moving between pages, lists nesting as
  the chip groups do (Out of scope), and none ends up its own ancestor in libatspi, which hangs Orca.
- Memory, release builds of this branch and `main`, `/usr/bin/time -v`:
  - peak RSS with no screen reader running, which shouldn't move;
  - then, with Orca running, Songs scrolled end to end at 50k, which should stay flat.

**Hand checks on Windows 11** (Narrator), passed: a track row, a card, the
sidebar and a tab bar read as on Linux, positions included, and a row plays from Narrator's own
press, picked or not. That press on the current sidebar entry closes Now Playing, and on the current
Settings category it ends a search. The playing row says "Playing" with its name. Not checked: a
finder copy that can't be picked, the test library having none.

## Phase 4: regions, pictures, menus and dialogs

1. **Areas**:
   - `sidebar.slint`'s root is `navigation`, "Navigation";
   - `app-window.slint`'s content panel is `main`, named with the page's sidebar name, or "Now
     Playing";
   - `queue-panel.slint`'s `hover-catch` is `complementary`, "Queue";
   - `now-playing-bar.slint`'s root and `mini-player.slint`'s `stack` are a `region`, "Player";
   - `custom-titlebar.slint`'s inner layout is `window-title-bar`.
2. **Pictures**:
   - `now-playing-cover.slint` is an `image` named for the album, for what is playing without one,
     and "No artwork" without a cover;
   - silent: the backdrops (`hero-blur-backdrop.slint`, `aurora-backdrop.slint`),
     `mosaic-hero-tile.slint`, `playlist-mosaic-picker.slint`'s preview, the title bar's logo, and
     the glyph images in `setting-row.slint` and `dialog-header.slint`;
   - an `Image` left at Slint's default role is read as an unnamed image
     (`passes/lower_accessibility.rs:136-143`), so each of the 10 `Image` elements left at it, in 8
     files, gets one or the other.
3. **Menus** (`context-menu.slint` and the bar's under `components/now-playing/`):
   - `MenuItem` is a `button` named by its label (the `Text` silent), a toggle where it opens a
     flyout. `FavoriteMenuItem` inherits it unchanged;
   - `PillOverflowMenu` gains `dismiss()` for its host's entries, and `TextEditMenu` and
     `StationHistory` close their menu after acting;
   - `OverflowRow` is a button described by its trailing text. Speed, Sleep timer, Favorite, Repeat,
     Shuffle, Pin on Top, Queue and the lyrics menu's three switches are toggles;
   - `FlyoutOption` is a toggle, and the sleep timer's Start a button;
   - `FlyoutStepper`'s two buttons are "Decrease" and "Increase", or "Earlier" and "Later" for the
     lyrics' timing. A press steps once and releases, which is what saves the value. The value
     between them is readable, and a live region on Windows;
   - `RatingSlider` goes round the stars in `RatingMenuRow`, named by the row's own label, and on Now
     Playing. `StarRating` takes no role, track rows mounting it too.
4. **Dialogs**:
   - `modal-card.slint`'s card is a `region` named with the title its host passes;
   - `dialog-header.slint`'s title `Text` is `accessible-live-region: polite`;
   - the welcome card shares both, adding no `changed` handler under `components/onboarding/`. It is
     up before a screen reader connects at launch, so a `Timer` holds its spoken title back.
5. **`notification-card.slint`**: the title, the card's one live region, says the message too, and
   the message `Text` is silent.
6. **Translations**, as Phase 1.
7. **Docs**: `ui-patterns.md`, the area each container is, a menu entry closing its own menu,
   `RatingSlider`, and a dialog announcing through `DialogHeader`; `slint-pitfalls.md`'s
   Accessibility, what a press never reaches and what a changing description costs.

**Hand checks on Linux** (Orca), passed:
- Moving from the sidebar to the page, the queue and the bar names each area, the page's for its
  page. A closed queue isn't listed.
- A track's right-click menu reads its entries as buttons. Copy says pressed once its flyout is open,
  and Go to Album acts and closes the menu.
- Import on the Radio pills, Copy in a text field and Copy on a station's history each act and close
  their menu when pressed from Orca. With the mouse they behave as before.
- In the overflow menu, Shuffle and Repeat say their state, Sleep timer doesn't count down aloud,
  Increase in the Speed flyout speaks the new speed, and the rating can be set.
- Opening New Playlist, a confirm and the welcome card each announce the title. The same dialog
  opened twice announces it both times.
- A failure notice reads title and message.
- AT-SPI: nothing answers "Unknown object" and nothing ends up its own ancestor after closing a
  dialog, closing the queue over an album grid, and right-clicking a second row with a menu open.
- By eye, unchanged: the stars in the menus and on Now Playing.
- A stepper's Increase says the new value once, with the value between the buttons readable.

**Hand checks on Windows 11** (UI Automation and Narrator), passed:
- The sidebar, the page, Now Playing, the queue, the bar and the miniplayer are each a named area. A
  closed queue isn't listed.
- Copy in a track's menu says on and off with its flyout, and Go to Album acts and closes the menu.
- Import on both pages, Copy, Cut and Paste in a text field, and Copy Artist and Copy Title on a
  station's history act and close their menu. Import and Shuffle do so with the mouse too.
- In the overflow menu, Shuffle and Repeat say their state and Sleep timer doesn't count down aloud.
- The steppers for speed, the sleep timer and the lyrics' timing say each new value once.
- The rating can be set from the overflow menu and on Now Playing. Narrator says it as a percentage.
- New Playlist opened twice, a confirm and the welcome card at first launch, Narrator already
  running, each announce the title.
- A failure notice and an undo notice are each read once, in full.
- The Now Playing cover is named, "No artwork" without one.
- Not checked: Narrator stopping on the title bar, which is an unnamed pane, and a history row's
  plain Copy.

## Phase 5: announcements

1. **`AppState.requested_scan_finished`**, a `Signal` that `library::scan::start` bumps when its scan
   completes. `install_scan_finished_subscriber` (`boot/ui_setup/subscribers.rs`) moves
   `LibrarySettings.scan-finished-tick` on it.
2. **`components/live-announcer.slint`** (new):
   - the 1 px live region, hidden while it has nothing to say;
   - `source`, the track's id or the station's address and song, empty for a station with only its
     name, and a mirror of `LibrarySettings.scan-finished-tick`, a `changed` handler on each, since a
     global path takes none;
   - one pending text for each, joined by `SpokenText.joined` when the wait is over;
   - one `Timer`, for the wait and for emptying the words.
3. **`app-window.slint`**: the mount, right after `NotificationStack`, after both branches.
4. **Translations**: "Library scan finished", as Phase 1.
5. **Docs**:
   - `ui-patterns.md`: what happens on its own and raises no card goes through `LiveAnnouncer`;
   - `slint-pitfalls.md`: the wait beside a notice, and the region that is hidden while empty;
   - `README.md`'s features gain screen reader support, its reach today and the two upstream gaps.

**Hand checks on Linux** (Orca), passed:
- While playing, the next track is announced once, and a station's next song too, in the miniplayer
  as well.
- Next pressed three times quickly announces only the last track.
- An album played over a built queue announces the undo notice, then the track. A file that won't
  play announces its failure, then the next track.
- At startup with a restored queue, nothing is announced; pause and resume say nothing, a station's
  resume on the same song included; the seek position says nothing.
- A Settings rescan and the welcome card's folder announce "Library scan finished", an empty folder
  too, and a second rescan right after says it again. A cancel says nothing, and so does the boot
  reconcile, relaunched with a changed folder.
- Orca finds no nameless element at the end of the window.
- With Orca's focus on the bar's track button, the next track is said once. Playing the row that has
  the focus says it twice, Orca re-reading the row whose name changed before the announcement. Left
  as it is.
- Saving a new title for the playing track says only the save's own notice, and the bar shows it.
- Of two tracks in a row with the same title and artist, the second is announced.
- An empty folder rescanned and Next pressed at once says both, in one announcement.
- Switching to another station that plays the same song announces it.
- Next pressed and a station started within half a second doesn't say the skipped track.

**Still to run on Linux**, each opening a system file dialog: a folder added in Settings ▸ Add
Folder announces "Library scan finished", and Import on the Radio pills, pressed from Orca, shows
its dialog.

**Hand checks on Windows 11** (UI Automation and Narrator), passed:
- The next track is said once while playing, after Next and when a track ends by itself. Three quick
  Nexts say only the last, and the second of two tracks with the same words is said.
- A Settings rescan says "Library scan finished", again on a second one and on an empty folder. A
  cancelled scan says nothing. An empty folder rescanned and Next at once are one announcement.
- An album played over a built queue says "Queue replaced" and then the track, and a file that won't
  play its failure and then the next track, each in full.
- Nothing is said on pause, on resume, or at startup with a restored queue.
- With the focus on the bar's track button, or on the track or queue row about to play, the next
  track is said once, by that control. It is still announced where the words stay the same, and after
  the focused control went away, by a page left or the miniplayer. A failure notice arriving with the
  button focused is said in full, after the track.
- Paused, with the focus on the bar's track button, Next goes to B. With the focus moved away, Next
  goes to C, and after Play, going back to B announces it, also while an earlier announcement is
  still up. Checked by the announcements sent, without Narrator.
- Narrator's cursor goes from the last button out of the window. While an announcement is up it stops
  on its words.
- Not checked: a station's songs, the welcome card's folder, a retag of the playing track, and the
  boot reconcile with a changed folder.

## Phase 6: Tests

## Out of scope

- **Reaching everything from the keyboard**: #37. Until it lands, a screen reader drives the app
  through its own navigation and the default actions above.
- **Keeping the screen reader inside a dialog**: Slint 1.19.1 has no dialog role and no modal flag,
  and Slint never calls AccessKit's `set_modal`. It wants an upstream issue first.
- **Keys that jump between the areas**: Orca finds landmarks only through AT-SPI's Collection
  interface, which AccessKit doesn't offer (`accesskit_atspi_common/node.rs`, `interfaces`), and its
  Windows adapter maps no landmark. Upstream `main` is the same on both.
- **Menu roles**: an entry reads as a button until slint#14989 lands.
- **Rows scrolled out of view**: Slint marks them hidden (slint#15532), so a screen reader walks
  only the rows on screen. The position still comes through.
- **Scrolling cost while a screen reader runs**: Slint rebuilds the tree as a list scrolls
  (slint#3867).
- **Focusing a Settings switch from the screen reader**: slint#15340, fixed after 1.19.1, arrives
  with the next Slint. Until then Orca flips one from its navigator without saying the new state,
  which it reads on the way back.
- **Chips a screen reader can't open on Linux**: going from Appearance to Window in Settings leaves
  the three Decoration Button Style chips listed and unreachable until the page is entered another
  way. `slint-pitfalls.md`'s Accessibility has the cause; it wants an upstream issue.
- **VoiceOver**: no macOS build ships.
- **Reduced motion, larger text, higher contrast**: Settings ▸ Accessibility holds undo only, and
  these wait for someone to ask.

## Gates, every phase

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --workspace -- -D warnings`, which compiles the `.slint`
  tree
- `cargo test --locked --workspace`, so `translations.rs` holds every catalog finished and a test
  the phase breaks is fixed in it
- The comment audit in `code-style.md`
- A construct in doubt (`accessible-role: none`, an overridden label) read in the generated
  `app-window.rs`, never the `.slint`
