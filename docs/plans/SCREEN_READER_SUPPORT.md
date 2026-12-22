# Plan: screen reader support (#36)

Status: Phases 1 and 2 are done, their Windows checks passed through UI Automation and Narrator.
Phase 3 is next. Each phase is ticked here in its own change. Windows checks use Narrator, which
ships with Windows; NVDA isn't checked.

- [x] Phase 1: buttons and icons
- [x] Phase 2: switches, choices, sliders and fields
- [ ] Phase 3: track lists, the queue, card grids, the sidebar and tabs
- [ ] Phase 4: regions, pictures, menus and dialogs
- [ ] Phase 5: announcements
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
  "Crossfade duration, slider, 2.5".
- An icon-only button's name is its tooltip's words. One without a tooltip gets a name and still
  no tooltip.
- A toggle in the bar is a button that says whether it's pressed: "Shuffle, toggle button,
  pressed".
- A track row reads "Hey Jude, The Beatles", and the screen reader adds "12 of 4,302". The playing
  row says it's playing, a picked row that it's selected.
- A card reads its title, and its place in the grid.
- The sidebar, the page, the queue panel and the player bar are landmarks to jump between. The
  page's is named for the page.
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
  closes by itself, a dropdown or a flyout, with `accessible-action-expand` bound.
- **Whatever a click does, the screen reader can do.** Every activatable control binds
  `accessible-action-default` to the callback its click runs, and every slider increment,
  decrement and set-value to its commit path. Slint offers the action only when one is bound
  (`accesskit.rs:929-932`).
- **A slider speaks a bare number in its setting's unit.** Slint's bridge parses the value as a
  number and AT-SPI carries nothing else, so the unit stays in the readout beside it, a text of its
  own. The number is written with a point whatever the locale, or the bridge can't parse it, and a
  step is whole for the same reason. While a screen reader is on the seek slider its value holds
  until a seek, a restart or a new track moves it, Orca speaking every change. A step arrives as a
  number worked out from that held value and stopped at the bounds, so the slider applies it to the
  live position instead. Asking for exactly 0:00 while the held value is within a step of it counts
  as a step back. A UI Automation client focuses the slider again before each value it sets, so the
  held value outlasts that too.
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
  and the notifications too. The checkboxes, dropdowns and sliders take it as well, as Phase 3's
  list items and tabs and Phase 4's menu entries will; a switch joins with the Slint that fixes
  slint#15340. Slint leaves the focus on a destroyed item and drops it from one a clip other than
  a scroller's hides, so a control that unmounts or is clipped away while focused (a pressed Clear,
  the docked queue's Close, a row scrolled away) leaves the keys nowhere until focus moves again.
  One whose top-left corner a clip cuts off, where `ScreenReaderFocus` sits, can't take the request
  at all, which walks on to the next control.
- **A row's position is `accessible-item-index` and `accessible-item-count`, never a string.** The
  screen reader says "12 of 4,302" in its own language (`accesskit_atspi_common/node.rs:395-402`).
- **A track is spoken one way.** `TrackSpeech` holds `label(title, artist)` and `details(album,
  length, playing)`. Rows, queue rows, the bar and the announcer call it.
- **A card's place is computed where the grid chunks it.** `EntityCardGrid` sets each card's index
  from row and column, and its count from the model: whole rows times the columns, plus the last
  row's cards. No Rust, and every grid, built or paged, gets it.
- **Regions:** the sidebar is `navigation`, the content panel `main` (named with the page's sidebar
  name), the queue panel `complementary` ("Queue"), the player bar and the miniplayer `region`
  ("Player"), the title bar `window-title-bar`.
- **Menu entries are buttons.** A ticked entry is checkable, a flyout's opener expandable. Slint
  has no menu roles (slint#14989).
- **A dialog's card is a `region` named for its title, and the title is a polite live region**, so
  opening announces it. Keeping the screen reader inside isn't possible here (Out of scope).
- **What happens on its own is spoken by one `LiveAnnouncer`**, mounted once beside
  `NotificationStack`, after both branches, so the main window and the miniplayer share it. It is a
  1 px `Text` with transparent ink and `accessible-live-region: polite`. Slint has no call that
  announces a string, and an AT-SPI announcement fires when a live node's name changes
  (`accesskit_atspi_common/node.rs:619-634`). A zero-size or hidden node won't do: a hidden one is
  dropped on Linux (`accesskit_consumer/filters.rs:18-24`).
  - It speaks the track whenever `TrackSpeech.label` changes while `Player.vm-is-playing`. So a
    restored queue at startup, pause and resume stay silent, and a station's next song is spoken.
  - It speaks a scan ending only for a scan that was asked for and finished. A short `Timer`
    clears its text afterwards, so the same words can be spoken twice.
  - Notices keep their own live title, and their message joins it.
- **A scan's origin is a type.** `ScanProgressTick` gains `origin: ScanOrigin { Requested,
  Reconcile }`, so the boot reconcile never speaks and a Settings rescan or a folder add does.
- **Lyrics are readable on request and never announced; the visualizer stays silent.** A sung line
  spoken would talk over the music, and the visualizer's `Path`s have no role already.
- **A picture that decorates is silent; a cover that stands alone is named for its album.** A
  cover inside a card or row stays silent, the card or row carrying the name.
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
| `globals/player.slint`, `tunebirch-views/src/ui/shell/bridge.rs` | what the seek slider says while held, and which moves are spoken |
| `components/now-playing/volume-trigger.slint` | the volume button's name |
| `components/{single-line,multiline,labeled}-input.slint`, `now-playing/timing-editor/inline-field.slint` | a field's name and placeholder |
| `globals/track-speech.slint` (new) | how a track is spoken |
| `components/track-list/{track-list,track-list-row,track-list-cell,track-title}.slint` | the list's count, a row as a list item |
| `views/queue-panel/{queue-row,queue-panel}.slint` | the queue as a list, the panel as a landmark |
| `components/grid/{entity-card-grid,entity-card,horizontal-card-strip}.slint` | a card's place and count, a card as a list item |
| `components/track-list/track-list-header.slint`, `components/{sort-pill-row,sort-menu-popup}.slint` | which field sorts, and which way |
| `components/tab-bar.slint` | tab list and tabs |
| `layout/sidebar.slint`, `components/nav-row.slint` | the navigation landmark and its entries |
| `app-window.slint` | `ShortcutScope` round the overlays too, so a control focused in one passes its keys there; the content panel as `main`; the announcer's mount |
| `layout/now-playing-bar.slint`, `views/mini-player.slint`, `components/custom-titlebar.slint` | player regions, title bar |
| `components/artwork-image.slint`, `now-playing/now-playing-cover.slint`, the backdrop stacks | pictures |
| `components/context-menu.slint`, `track-list/track-context-menu.slint`, `rating-menu-row.slint`, `star-rating.slint`, `now-playing/{overflow-row,flyout-option,flyout-stepper,sleep-timer-flyout}.slint` | menu entries, the rating |
| `components/dialog/{modal-card,dialog-header,notification-card}.slint` | the dialog region and title, the notice's message |
| `components/live-announcer.slint` (new) | the one live region for what happens on its own |
| `globals/library-settings.slint` | `scans-finished`, the count the announcer watches |
| `tunebirch-app/src/state/scan.rs`, `library/scan/{run,mod,reconcile}.rs` | `ScanOrigin`, set where each run starts |
| `tunebirch-views/src/ui/settings/library_settings.rs` | a requested scan's finish counted |

Lines now (`wc -l`): `app-window.slint` 755, which grows by the `main` role, its label and the
announcer's mount, about 5. The next largest are `output-section.slint` 475, `scan/mod.rs` 438,
`queue-panel.slint` 404 and `track-list-row.slint` 393. Nothing else comes near 800.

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

**Hand checks on Linux** (KDE Plasma, `cargo mcp`, and Orca):
- Through the MCP server, `query_element_descendants` with `matchElementAccessibleRole: Button`
  across the main window, the miniplayer and Settings: no button has an empty label. No element is
  labelled with a ligature (`favorite`, `chevron_right`, `close`).
- `invoke_accessibility_action` `Default_` on Next advances the track; on Shuffle it flips, and
  `accessible_checked` follows.
- Orca's flat review over the bar: "Previous, button", "Shuffle, toggle button, not pressed".
  Nothing reads twice, and a compact pill reads its name once.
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

**Hand checks on Linux:**
- MCP: a sample switch per Settings category reads role `Switch` with its row's label, and
  `Default_` flips it and persists across a relaunch. `Increment` on Crossfade duration moves and
  persists it, and `Expand` opens a dropdown.
- Orca: "Gapless Playback, toggle button, pressed", "Crossfade duration, slider, 2.5", a chip
  group read as radio buttons with the picked one checked, a dropdown with its current value.
- The seek slider, focused by Orca for half a minute of playback, stays quiet, and speaks where an
  increment lands. A Right arrow there speaks the new position once, and so do Previous restarting
  the song, Repeat One starting it again and a seek from the desktop's media controls.
- Position set over AT-SPI to the value it reads plus 5, after that half minute, moves the song 5 s
  on from where it is.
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

1. **`globals/track-speech.slint`** (new): `label(title, artist)` and `details(album, length,
   playing)`, the joiners and "Playing" as `@tr` with `// Translators:` lines.
2. **`track-list.slint`**: the `ListView` takes `accessible-item-count: root.rows.length` and a
   name its host passes (the page's or tab's title).
3. **`track-list-row.slint`**: the root is a `list-item`.
   - `accessible-label` is `TrackSpeech.label`, or "Loading" while `pending`;
     `accessible-description` is `TrackSpeech.details`.
   - `accessible-item-index: row-index`, selectable, `accessible-item-selected:
     row-data.selected`, and a default action playing it as a double-click does.
   - The cell texts (`track-list-cell.slint`, `track-title.slint`) and the checkbox go silent. The
     hand-rolled heart becomes a checkable "Favorite" button.
   - The heart (`:346`) is mounted only under the pointer, so nothing is there to find without one.
     An unpainted element that is always mounted carries the role, name, state and action, and the
     drawn heart goes silent.
4. **`queue-row.slint`** and **`queue-panel.slint`**: the same, with the queue's index, its count,
   and playing as `row-index == Queue.current-index`. The remove button (`queue-row.slint:222`) is
   mounted only under the pointer too, and takes the heart's shape.
5. **Grids**:
   - `entity-card-grid.slint` sets each card's index (`row-idx * columns + col-idx`), and its
     list's count from the model, as under Decisions.
   - `entity-card.slint` is a `list-item`: named by its title, the raw property rather than the
     drawn one with its leading U+200E, described by its subtitle, with selection and a default
     action opening it. Its cover and title texts go silent.
   - `horizontal-card-strip.slint` likewise, indexed within the strip.
6. **Sidebar**: each `NavRow` is a `list-item` named from the nav map, so the collapsed rail keeps
   its names, the `show-label` text being under an `if`. It is selected on the current page, with
   a default action. The entries' column carries the count. `settings-nav.slint` mounts the same
   rows and gives them the same.
7. **`tab-bar.slint`**:
   - the bar is a `tab-list` with the count; each `TabBarCell` a `tab` with its label, index,
     selection and default action;
   - its two glyphs and two texts go silent;
   - the measuring ruler (`:234-241`) is `visible: false`, so it is marked hidden. The hand checks
     confirm no screen reader lists it.
8. **Every other list**, with the same three bindings (`list-item`, index, selected):
   `now-playing/up-next-list.slint`, the pickers (`dialog/selectable-picker.slint`,
   `dialog/pick-list.slint`, the covers in `dialog/playlist-mosaic-picker.slint`),
   `dialog/duplicate-row.slint`, `dialog/kept-out-body.slint`, the timing editor's
   `timing-row.slint`, Browse's folder rows (`views/browse/folder-row.slint`), and the search
   results, the top result included. A synced lyric line takes a default action that seeks to it;
   the click finds its line by position (`lyrics-panel.slint`), so this one needs a callback by row.
9. **The bar's track info** (`now-playing-bar.slint`): a button named through `TrackSpeech`, opening
   what its click opens.
10. **Sorting**: `track-list-header.slint`'s `HeaderCell`, `SortPillRow` and `SortMenuPopup` say
    which field sorts and which way. The direction is a new string, so the three land together.
11. **Translations**, as Phase 1.
12. **Docs**: `ui-patterns.md`'s Lists and Grids entries: a row is a `list-item` that speaks
    through `TrackSpeech`, a card's place comes from `EntityCardGrid`.

**Hand checks on Linux:**
- MCP:
  - Songs' list reports the library's track count;
  - a row reads "title, artist" with its absolute index after a scroll to the middle;
  - the playing row's description says Playing;
  - a picked row is `accessible_item_selected`;
  - an album card's index is `row * columns + column`, and the grid's count is the filtered total.
- Orca on Songs at 50k tracks: arrowing through rows reads "Hey Jude, The Beatles, 12 of 50,000".
  The collapsed sidebar reads its names, a tab bar reads "Albums, tab, 2 of 4, selected".
- AT-SPI: no row, card or tab answers "Unknown object" after moving between pages, lists nesting as
  the chip groups do (Out of scope).
- Memory, release builds of this branch and `main`, `/usr/bin/time -v`:
  - peak RSS with no screen reader running, which shouldn't move;
  - then, with Orca running, Songs scrolled end to end at 50k, which should stay flat.

**Hand checks on Windows 11** (Narrator, after the pull): a track row, a card, the
sidebar and a tab bar read as on Linux, positions included.

## Phase 4: regions, pictures, menus and dialogs

1. **Landmarks**:
   - `sidebar.slint`'s root is `navigation`;
   - `app-window.slint`'s content panel (`:506`) is `main`, named with the page's sidebar name;
   - `queue-panel.slint` is `complementary`, "Queue" (already a string);
   - `now-playing-bar.slint` and `mini-player.slint` are a `region`, "Player";
   - `custom-titlebar.slint` is `window-title-bar`.
2. **Pictures**:
   - `artwork-image.slint`'s images go silent, its host naming the card or row;
   - `now-playing-cover.slint` is an `image` named for the album;
   - silent: the backdrops (`hero-blur-backdrop.slint`, `aurora-backdrop.slint`),
     `mosaic-hero-tile.slint`, `playlist-mosaic-picker.slint`'s preview, the title bar's logo, and
     the glyph images in `setting-row.slint` and `dialog-header.slint`;
   - an `Image` left at Slint's default role is read as an unnamed image
     (`passes/lower_accessibility.rs:136-143`), so each of the tree's 20 `Image` elements, in 10
     files, gets one or the other. `SectionButton`'s is silent since Phase 1.
3. **Menus** (`context-menu.slint`, `track-context-menu.slint`, and the bar's under
   `components/now-playing/`):
   - `MenuItem` is a `button` named by its label (the `Text` silent), enabled, its default action
     acting then dismissing as its click does;
   - `FavoriteMenuItem` is checkable;
   - `MenuFlyout`'s opener is expandable and expanded while open, `accessible-action-expand`
     opening it;
   - the bar's `OverflowRow` and `FlyoutOption`, `FlyoutStepper`'s two buttons and the sleep timer's
     Start are buttons. An `OverflowRow` that switches something (Shuffle, Favorite, Equalizer) and
     a `FlyoutOption` are checkable;
   - `RatingMenuRow`'s `StarRating` is a `slider`, "Rating", 0 to 5, with set-value.
4. **Dialogs**:
   - `modal-card.slint`'s card is a `region` named with the title its host passes;
   - `dialog-header.slint`'s title `Text` is `accessible-live-region: polite`;
   - the welcome card shares both, adding no `changed` handler under `components/onboarding/`.
5. **`notification-card.slint`**: the message `Text` (`:293-298`) joins the title as a polite live
   region.
6. **Translations**, as Phase 1.
7. **Docs**: `ui-patterns.md`'s Overlays and Navigation entries: the landmark each container is,
   and a dialog announcing through `DialogHeader`.

**Hand checks on Linux:**
- Orca's landmark keys move sidebar, page, queue and player, and the page's landmark is named for
  it.
- A track's right-click menu reads its entries as buttons, Favorite with its state.
- Opening New Playlist, a confirm and the welcome card each announce the title. The same dialog
  opened twice announces it both times; if the second is silent, the header's title clears on
  close.
- A failure notice reads title and message.

**Hand checks on Windows 11** (Narrator): landmarks, a menu and a dialog, the issue's riskiest
pair. A flyout's opener reports expanded and opens on Expand.

## Phase 5: announcements

1. **`ScanOrigin`**:
   - in `tunebirch-app/src/state/scan.rs`, carried on `ScanProgressTick`;
   - `ScanRun::start` takes it (`run.rs`);
   - `scan_folder` starts `Requested` (`mod.rs:90`) and the reconcile `Reconcile`
     (`reconcile.rs:236`).
2. **`settings/library_settings.rs`**: the loop that paints the bar keeps the last tick. A `None`
   after a `Requested` tick in `Finishing` adds one to `LibrarySettings.scans-finished`, a new
   `in-out property <int>`; a cancelled scan adds nothing.
3. **`components/live-announcer.slint`** (new):
   - the 1 px transparent live `Text`;
   - mirrors of `TrackSpeech.label(Player.source-title, Player.source-subtitle)` and of
     `LibrarySettings.scans-finished`, a `changed` handler on each, since a global path takes none;
   - a one-shot `Timer` clearing the text.
4. **`app-window.slint`**: the mount, beside `NotificationStack` (`:719`), after both branches.
5. **Translations**: "Library scan finished", as Phase 1.
6. **Docs**:
   - `ui-patterns.md`: a new announcement goes through `LiveAnnouncer`, never a second live region;
   - `README.md`'s features gain screen reader support, its reach today and the two upstream gaps;
   - the `//!` of `state/scan.rs` gains the origin.

**Hand checks on Linux** (Orca):
- While playing, the next track is announced once, and a station's next song too.
- At startup with a restored queue, nothing is announced; pause and resume say nothing; the seek
  position says nothing.
- A Settings rescan and a folder add announce "Library scan finished". A cancel says nothing, and
  so does the boot reconcile, relaunched with a changed folder.
- The undo notice and a failure notice still announce, and don't cut off a track announcement.
- In the miniplayer, the next track is announced too.

**Hand checks on Windows 11** (Narrator): a track change and a finished scan.

## Phase 6: Tests

## Out of scope

- **Reaching everything from the keyboard**: #37. Until it lands, a screen reader drives the app
  through its own navigation and the default actions above.
- **Keeping the screen reader inside a dialog**: Slint 1.19.1 has no dialog role and no modal flag,
  and Slint never calls AccessKit's `set_modal`. It wants an upstream issue first.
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
