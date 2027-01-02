---
paths:
  - crates/tunebirch-ui/ui/**/*.slint
  - crates/tunebirch-views/src/ui/**/*.rs
  - crates/tunebirch-core/src/shortcuts/**/*.rs
---

# UI patterns: what already exists

Reach for something here before building a second one. Each component's own header argues its
shape; this file is the catalogue plus the contracts no one file can hold. What *builds, looks
right, and is wrong* is `slint-pitfalls.md`.

## Catalogue

Paths are under `crates/tunebirch-ui/ui/components/` unless stated.

- **Overlays.** `Tooltip` (an in-tree pill) and `TooltipFrame` (its top-layer mount, for a host
  Slint paints before its occluder). `PopupFocus` wraps everything in a `PopupWindow`, and
  `PopupSurface` the body or each of its columns; `PopupFit` and `PopupColumn` place and scroll one
  whose rows can outgrow the window. `PopupDismissCatcher` goes over a popup's empty regions, never
  a bare `TouchArea`. `dialog/modal-card.slint` is the backdrop and card under
  every modal, the Dialog and the welcome card alike, and `dialog/dialog-header.slint` its title.
- **Menus.** `context-menu.slint` holds every right-click menu's parts (`ContextMenuPopup`,
  `MenuItem`, `FavoriteMenuItem`, `MenuFlyout`, `CopyField`, `ContextClick`,
  `ContextMenuMetrics`); `track-list/track-context-menu.slint` is the row menu; `RatingMenuRow` is
  the rating entry in it and in the bar's overflow menu. `now-playing/shuffle-button.slint`'s
  `ShuffleButton` is a button whose hold and right-click open its menu (`IconButton.right-clicked`).
- **Pills and chips.** `ActionPill` holding `PillButton`s and `PillDivider`s, `IconButton` outside
  a chip, `SortPillRow` for a row of sort pills, and `SortMenuPopup` for a sort sharing its row with
  other pills. A row handed `compact-t` closes its labels when short of room, so a new pill in one
  owes an icon. `MetaChip`/`MetaChipStrip` state a fact,
  `FilledChip` is the clickable pill, `QualityChip` the bar's verdict over `GradeDot`.
  `HoverButton` stands in, for a screen reader, for a button drawn only under the pointer.
- **Inputs.** `FieldFrame` under `LabeledInput`, `ControlledInput` and `MultilineInput`, and
  `NumberInput` for a number sent on Enter or focus loss, never per keystroke;
  `RemoveRowButton` closes an editor's row; `dialog/selectable-picker.slint` is the toolkit both
  picker dialogs wire up, `dialog/pick-list.slint`'s `PickList` a single pick behind a search box
  (Find Headphones, Find Lyrics), and `dialog/toolbar-chip.slint` an action over a dialog's list.
  `HoldTouchArea` for a press whose hold differs from its click, `ProgressTrace` for how far a hold
  or a countdown has got, traced round a circle or a pill, `SliderPointer` under every slider for
  its drag and `SpokenSlider` round it for a screen reader (`RatingSlider` round a `StarRating` that
  is always mounted), `EdgeResizeHandle` for a resizable edge. A slider with a look of its own
  draws it in `SliderTrack`'s `@children` with `plain-look` off, as `SeekRow` does with
  `SeekBarsStrip`.
- **Grids.** `EntityCard` inside `grid/card-cell.slint`'s `CardCell`, in a chunked `ListView` sized
  by `GridGeometry` and `GridColumnsSync`. `HorizontalCardStrip`, panel included, for a short
  set of cards, `EntityCardGrid` for a long one, and `SongColumns` for a short set of songs, a
  compact list in columns. `PinGrid` is Home's pins, compact tiles that wrap. A new row that scrolls
  sideways is a `StripPanel` holding a `StripHeader`, the heading with the arrows that page it, and a
  `StripScroller`. `CardPlayButton` plays a card from its cover, `CardFavoriteButton` is its heart,
  `grid/play-count-badge.slint` its count, on a cover or bare in a list, `GridEmptyState` the empty
  block for grids and lists alike.
- **Lists.** `list-view.slint`'s `ListView`, never std's; `TrackList` with `TrackListScrollbars`;
  `TrackTitle` for any row showing a track's title; `DragSource`, `ListDropTarget` and `DragGhost` for
  an in-window drag, and `DropLabel` for the header row naming what letting go of another list's drag
  does; `WindowRectReport` and `FileDropBanner` for a file dragged in from the OS
  (`window_chrome::file_drop` has the route);
  `SkeletonBar` and `SkeletonTile` for a row or card still loading, `SkeletonLines` for a list
  row's stacked text.
- **Heroes.** `TabSearchHeader` (the only `TabBar` mount), `MosaicTabHero` and `LibraryTabBand`,
  `MosaicHeroTile`, `HeroChipStrip`, and `HeroBackdropStack` (bands) / `NpBackdropStack` (Now
  Playing, miniplayer) over `HeroBlurBackdrop` and `AuroraBackdrop`.
- **Navigation.** `ViewTransition` around every page's mount, `SectionActiveGate` for a section's
  visibility, mounted in `SectionGates` in nav-index order. `SectionLink` is a heading that opens the
  page its section is taken from, `CollapsibleSectionHeader` one that folds it, both a `HeadingPill`.
- **Rounded edges.** `EdgeOutline` strokes inside a rounded clip; `RoundedFrame` rounds a panel
  without one, only over an opaque fill of exactly its `ground`; `TuckedFill` fills under a host's
  own rounded stroke.
- **Settings.** `SectionCard`, `SettingRow`, `SettingToggleRow` for a row whose control is a switch,
  `ChipGroup` for a short preset set and `ChoiceList` for a long one, `ColorDotGrid`,
  `SettingSlider`, `PreampSlider`, `JobProgress` for a background job's bar, status and one action
  (`ScanProgress` and `RgMeasureProgress` bind it), `HeardDeviceRow` heading a card whose settings
  each device keeps (`HeardDeviceText` for a dialog's own row), and per effect a
  `settings/*-controls.slint` plus a `*Text` global shared by its card and its dialog.
  `ParametricBands` is the equalizer's band list, card and dialog alike, and
  `Dialog.open-parametric-import` the one import of a parametric file, its destination the
  headphone correction or those bands. `ShortcutRow` is an action on the Keyboard page, with
  `KeyRecorder` while its keys are awaited.
- **Keyboard.** `ControlFocus` for a control Enter and Space press, `GroupFocus` for one of a set
  that is a single Tab stop, `MenuFocus` for an entry of a menu with a flyout, `ListFocus` for a whole
  list, `FocusStop` where the keyboard only rests (a slider with keys of its own) or is handed on (a
  row), and `FocusRing` for all of them. `PopupFocus` has the keyboard while a popup is open and moves
  it between the entries, `ModalCard` while a modal is. `KeyboardFocus` holds what has the keyboard,
  who may take it from a Tab, and the arrow arithmetic. `DialogScrollPane.scrolls-by-key` scrolls a
  body holding nothing to focus.
- **Shortcuts.** `KeyCaps` draws one wherever it is shown, `KeyChip` in a pill on a card inside a
  `KeyChipFlow` after its `ShortcutName`, and `ShortcutText` names every action and key, a sentence
  and a screen reader taking `shortcut-name`. `Shortcuts.entry` answers an action's keys.

## Contracts

- **A pill landing on a later-declared sibling is lifted with a `z`** at the level where the two are
  siblings, `z` keeping a layout's order. A lifted element holding a Tab stop reads its `z` from a
  property (`slint-pitfalls.md`'s Keyboard).
- **A multi-selection grows no pill; the right-click menu carries it**: the count, every batch
  action, "Select all" wherever the host has a set and "Clear selection" wherever it holds one,
  whether or not the clicked item is in it.
- **Escape and a section leave drop a selection**, an unseen set being indistinguishable from none.
- **A floating surface edges with `Theme.surface2`, never `Theme.border`**, and a control resting
  on a card fills with `Theme.card-control` / `card-control-hover`. Card-only controls default to
  the pair; `FilledChip` and `SliderTrack` take it from a card host, `SearchBar`, `EntityCard`
  and `SelectionPill` through `on-card`.
- **A control states its role, enabled state and press in its component**, and the mount adds what
  the component can't know: the name, and for an `IconButton` whether it toggles. An `IconButton` or
  a `PillButton` without text is named by its `tooltip-text`; one with no tooltip, or whose tooltip
  words a state (Repeat and Shuffle excepted, below) or a hold, takes an `accessible-label`. A `Text`
  or an `Image` inside a named control is `accessible-role: none`, as `MaterialIcon` and `Tooltip`
  already are.
- **A button that runs a `ShortcutAction` hands it to its tooltip**, as `tooltip-action`, or as an
  `action` beside the label it publishes for a `TooltipFrame`. A button that only looks like one
  hands none: the miniplayer's Full Player sits where Maximize does.
- **A control holds the keyboard itself**: its first child is a `ControlFocus`, a `GroupFocus`, a
  `MenuFocus` or a `FocusStop` (`control-focus.slint`, `screen_reader.rs`), its `pressed` running
  what the click does, and its last, in the element that draws its shape, a `FocusRing`
  (`focus_ring.rs`), which says when a host sets its `ink` and `inset`. A tooltip shows on the ring
  as on the hover.
- **What can't be seen or belongs to a row is no Tab stop**: `tab-stop: false` on a row, on its
  buttons, on one only a hover fades in, and on the title bar's. A control in a `SettingRow` that can
  be `disabled` tests that for its stop too.
- **A list has the keyboard for its rows** (`ListFocus`, inside every `ListView`): a mount gives it
  `item-count` and answers `entered`, and `picked`, `pick-all`, `clear-picks` and `removed` where its
  rows can be picked or taken out. A row takes `focused`, for its ring, `menu-asked`, for its menu, and
  `focus-asked`, off its own `FocusStop`. `GroupFocus` instead only where nothing destroys a member: a
  short set, all of it built, in a model that is spliced rather than replaced, the host calling
  `follow-place` where a splice moves a member.
- **A list always takes Enter**, or in a dialog it would confirm, so where a click on a row does
  nothing `entered` opens the row's menu. Space stays the player's, `takes-space` aside. The current
  item's `rows[i]` is read in the handler that acts, never in a binding: it can be off screen, and
  reading it moves a paged list's fetch window there.
- **A button whose press removes it moves the keyboard first where a neighbour can take it**:
  `IconButton.removes-itself` to the next stop, or the host by the neighbour's `take-keyboard()`. One
  that takes its surroundings along (Clear all, Back) leaves it to `keyboard_focus.rs`.
- **A text field is named through `spoken-label`**, on `SingleLineInput`, `MultilineInput` and what
  wraps them, `LabeledInput` passing its caption. So is a `TrackList`, an `EntityCardGrid` and a
  `StationGrid`, by its tab's title or its detail's name.
- **A row is a `list-item` on its own root and says everything in it**: a label, a description, its
  `accessible-item-index` and its press, every `Text` inside silent. The index is what
  `accessible-delegate-focus` finds the row by, so in a list mixing headers with rows both have one.
  Its list says the count, `ListView` through `item-count` and anything else by taking the role and
  `accessible-item-count`. A track is worded by `TrackSpeech`, any other pair by `SpokenText.joined`.
- **A row is selectable only while it is selected**, a tab always (`slint-pitfalls.md`'s
  Accessibility). A row whose click ticks it is a `checkbox` instead.
- **A card's place is `EntityCard`'s own**, off the `row-index`, `column-index` and `columns` every
  grid passes, and the grid's count is `GridPlaces.card-count`.
- **A button mounted only under the pointer owes an always-mounted `HoverButton`** carrying its name,
  state and press, hidden through `visible`, the drawn one then being built of parts with no role,
  never an `IconButton` (`slint-pitfalls.md`'s Accessibility).
- **Each part of the window is an area with a name**, Orca calling every kind a landmark: the sidebar
  `navigation`, the content panel `main` by its page, the queue panel `complementary`, the player bar
  and the miniplayer a `region`, a modal's card a `region` by its title. The title bar's
  `window-title-bar` has none.
- **A modal is announced by its `DialogHeader`'s title**, a live region, and a notice by its card's
  title, which says the message too. One live region each (`slint-pitfalls.md`'s Accessibility).
- **What happens on its own and raises no card is announced through `LiveAnnouncer`**, which spaces
  it from the notices, never through a live region of its own.
- **A menu entry is a button, and one that ends its menu closes it from its own handler**, acting
  first, whatever the popup's close policy (`slint-pitfalls.md`'s Accessibility). A ticked entry and
  one opening a flyout are toggles. One worded as its next action is a toggle only under an
  `accessible-label` that names the state.
- **A control named for what is playing takes `Player.spoken-source`**, never the drawn `source-*`
  strings, which carry direction marks and "Unknown artist".
- **Whatever a click does is bound to `accessible-action-default` too**, behind the same enabled
  test. A `SettingRow`'s `disabled` stops only the pointer, so the control in it tests that
  condition itself.
- **A toggle keeps one name and says its state through `accessible-checkable` and
  `accessible-checked`**, and so does what one click opens and the next closes, never
  `accessible-expanded` (`slint-pitfalls.md`'s Accessibility). Repeat and Shuffle have a mode to
  say as well, so `Player.repeat-label` and `Player.shuffle-label` are their names and they are
  checked while on, but for Shuffle's row in the overflow menu, which opens a flyout. A heart's name
  is "In Favorites", several catalogs translating "Favorite" as the action. A button drawn as its next
  action (Play and Pause, the sidebar's Expand and Collapse) is named for it and carries no state.
- **Sorting** goes through `next_sort`, `persist_view_sort` and `persisted_sort`, and a view whose
  natural order is a synthetic field (`"position"`) through `next_sort_with_natural`. Where the
  order *is* the page, `sortable: false` instead. A sorted control's arrow and its spoken
  description are `SortDirection`'s.
- **Anything painting on a hero reads `HeroBackdrop`, never `Theme.*`.**
- **`ActionPill` and `SearchBar` inside a hero keep `Theme.floating-chrome-bg`**, safe only because
  the backdrop is pinned; a translucent placeholder's fill has to be a hero token.
- **A row's play replaces the queue with the view's displayed ids, and there is no single-track
  path** and no Play All pill; Shuffle is the one pill, and appending is the menu's.
- **A row or card a `PagedRows` holds draws its skeleton while `pending` is set**, never its
  defaults, and only `PagedRow::placeholder` sets it, so a `VecModel` row never reads as loading.
- **Track-list insets belong to the list**: pages mount `TrackList` full width with no side padding.
- **A raise that crosses an `await` owes a `DialogClaim`, and a deferred raise is an opener too**,
  single caller or not: inline chrome bumps nothing. `dialog_openers.rs` walks only the kinds it
  lists, so a new dialog is on its own.
- **An answer for a dialog already up lands through `ui::dialog_landing`'s ticket**, which a close
  moves.
- **A dialog with two steps is one kind whose step its own global holds**, the Dialog unable to
  open a second over itself. The footer in `components/dialog/dialog.slint` reads the step for its
  labels, `DialogConfirm` gates each step and keeps the kind open, `accepted` starts the next one, and
  the step is reset before the next open (`ScrobbleUi.lastfm-step` by its opener,
  `DuplicatesUi.confirming` by `closed-teardown`).
- **A popup host with flyouts closes through one `dismiss()` function**, every path it can reach
  calling it: a function rather than a callback, since a Rust handler would replace its body.
- **Notifications** route through `ui::shell::notifications::run_action` by kind, and Undo through
  `ui::undo`. **A new removal offers its undo through `ui::undo` rather than asking first**,
  keeping a confirmation only where undo doesn't cover it.
- **A leave shrinks the grid tier to proxies** (`hand_back_covers`), and a prewarm is guarded ahead
  of its decode, on `section_active()` or `SectionState::grid_on_screen`.
- **`ShortcutScope` hears every key a control leaves**, and answers Escape alone. A control takes only
  the keys that work it, unmodified, so the rest stay shortcuts, and a list Shift with a move besides.
  An action for a list reaches the one with the keyboard through `KeyboardFocus.ask-list`. While the
  Keyboard page records, Rust takes every press first, Escape included. A new shortcut is a
  `ShortcutAction` in `tunebirch-core`'s `shortcuts/action.rs`, in its `ALL`, the same name in
  `globals/shortcuts.slint`, its words in `ShortcutText.action-name`, and an arm in `ShortcutActions`
  saying what it does and where it stands down. One that misses a part still builds
  (`shortcuts_tests.rs`), and so does a group left off the Keyboard page or the shortcut list. One
  whose key does something else held says where in `ShortcutActions.has-hold` and what in `run-held`
  (`shortcuts/hold.rs`).
- **A `changed` mirror in `FocusMirrors` on each view-mounting branch selector takes the keyboard
  back**, unless a control or an open modal has it; one unmounting a composite view also owes
  `CompositeScroll.reset()`.
- **A dialog is confirmed through `DialogConfirm`**, its button and Enter alike, so a new kind that
  isn't always ready, or that stays open across its request, says so there. A single-line field
  confirms by itself: one with an Enter of its own answers `accepted` at its mount.
- **`DialogOverlay.place-keyboard` decides where a dialog opens**, and no body focuses anything
  itself. A search box that can come after its dialog joins `search-box-shown` there.
- **A flyout is mounted after its menu, its entries `in-flyout`**, and its host closes it on
  `flyout-exited`: the keyboard steps forward into it from the row that opens it, or starts there
  where the host opens the popup with it up (`PopupFocus.starts-in-flyout`).
- **A new detail view** is a `view_id::*` const, a seed fn, and its id saved on open and close
  through `callbacks::track_detail::persist_open_id`, or `set_last_detail_id` where it is no
  `TrackDetail`.

## Where to reach

- **Grids.** The seven library grids are `paged_rows::grid::PagedGrid`s loaded only through
  `ui::card_grid`, each a `CardGrid` stating its query and the facts beside its cards; a grid over
  another card type implements `CardGrid`. A grid that builds its cards (Browse, Radio's three)
  chunks them through `ui::grid_rows::chunk_built_rows` into `model_diff::replace_rows`.
- **A list that can hold the library is `ui::paged_rows::PagedRows`, never a `VecModel` copy.** The
  library-sized Songs tabs and the four details are `track_rows::TrackRows`, loading through
  `PagedTrackList`. A grouped list is still one keyset, each header a negative id its fetch reads
  through a lead row, its groups drawn as cards (`ui::duplicates`, `duplicate-row.slint`).
- **A drag lifting a pick lifts every pick** (`picked-run()`), and every tier moves through
  `tunebirch_core::utils::block_move`.
- **Shared wiring.** The four details go through `callbacks::track_detail`, the four grid tabs
  through `callbacks::grid_tab`, the nine track lists' queue actions through `callbacks::track_list`
  and eight of them through `wire_row_selection`, Browse keeping its own; a new one implements the
  trait.
- **Filtering.** Every filter box narrows through `Needle`, never `to_lowercase().contains`. A list
  in memory matches through `ui/row_match.rs`, a library-sized one through the store's folded
  columns: `tracks.search_text`, packed from `SearchFields`, and each entity's `search_name`.
- **Covers.** No row carries a decoded cover: a row asks `RowCovers.request(path, generation)`, so
  a new `TrackList` needs no plumbing. Prewarm in display order, deduped through
  `grid_prewarm::unique_artwork_paths`.
- **Audio installers seed through `ui::settings_bind::read_or_default`**; `playback_settings`,
  `file_watching`, `updater_settings` and `diagnostics` keep `if let Ok(s)` so Slint's defaults
  survive a failed read.
- **A platform-gated control reads the owning module's `*_SUPPORTED` constant**
  (`library::playback`'s, `login_entry::SUPPORTED`), never a `cfg!(target_os)` of its own.
- **A `runtime.spawn` whose answer is awaited on the UI thread goes through
  `ui::landing::spawn_landing`**, never a `JoinHandle` awaited inside a `spawn_local` of its own.

## The three tabbed pages

Favorites (nav 2), Recently Played (nav 8) and My Library (nav 3) share one contract. Each page's
tests pin its own copy, so a fourth tabbed page owes the same tests. Home (nav 11) has no tabs and
none of this applies to it: it keeps no row off screen, so no flag to mark (`ui/home/mod.rs`).

- **`<Page>.tab-count` is the sole tab count**, which `clamp_tab` reads.
- **Load only the mounted tab**; a tick reaching the page under another tab marks that tab dirty.
- **Counts hold `UNFETCHED_COUNT` (`-1`) until fetched. Rewind if and only if you clear, and if you
  clear, mark dirty.**
- **A pick writes no count**: the entering tab paints what it holds and refreshes behind it. The
  pick clears the shared needle, so the tab being left is marked dirty.
- **A gated load consumes its dirty flag**, and a load that stores nothing re-arms it.
- **Section guards go after the slow part**, the leave not having happened before it; a grid's load
  asks its ticket instead. Every store `release_section_state` wipes goes under the gate.
- Shared helpers: `ui::tab_bar::{clamp_tab, UNFETCHED_COUNT}`, `ui::card_grid`, `ui::most_played`,
  `ui::paged_rows`, `ui::grid_prewarm`, `ui::mosaic_hero::{compose_off_thread, MosaicGuard}`.

## The Settings page

- **A row's label and description are declared once**, read by both the row and `row-visible`, or a
  reworded description stops matching its own row; a toggle whose sub-rows hang off it owes each
  sub-row's pair. Nothing enforces this.
- **The same pair names the row's control.** `SettingToggleRow` wires its switch to the row. A
  picker or a slider takes `accessible-label` and any `accessible-description` from the pair, at
  its mount or, as `EqPresetPicker` does, in its own component, plus `enabled: !parent.disabled`
  where it stays mounted while the row is `disabled`. A button keeps its own label. The welcome
  card's rows spell theirs too, switches included.
- **Geometry is `SettingsPage`'s and nothing in a card measures**: the view publishes `body-avail`,
  the global derives `card-w`, and controls wrap at their drawn width.
