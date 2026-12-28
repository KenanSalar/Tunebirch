# Plan: keyboard navigation and changeable shortcuts (#37)

Status: Phases 1 to 6 are built and checked in the running app on Linux and Windows, Phase 6's memory
on Linux only. Each phase waits for its own go and is ticked here in its own change. The files and
lines below hold at `bed086c8`, before Phase 1.

- [x] Phase 1: one table behind every shortcut
- [x] Phase 2: the Keyboard page
- [x] Phase 3: showing the keys
- [x] Phase 4: Tab, the ring, and every single control
- [x] Phase 5: menus and dialogs
- [x] Phase 6: lists and grids
- [ ] Phase 7: Tests

All of it ships in one PR, which you open once every phase has landed on `feat/keyboard-navigation`.
Phases 1 to 3 are the changeable shortcuts, Phases 4 to 6 reach everything.

## Context: what changes for the user

Today 34 actions have fixed keys, listed only in the README. Everything else needs a mouse: Tab stops
at text fields only, a menu can't be walked, a dialog with only buttons can't be confirmed, and
Ctrl+N leaves the name field unfocused. No letter shortcut works with Caps Lock on, or on a Russian,
Ukrainian or Greek layout, all three of which Tunebirch is translated for.

After Phases 1 to 3:
- Letter shortcuts work with Caps Lock on and on those layouts.
- Settings has a Keyboard page listing every action. Click +, press the keys, done. An action takes
  any number of shortcuts or none: a single key, a key with modifiers, or two presses like `C` `C`.
- Keys another action has are named, with an offer to move them. One action or all of them reset.
- `?` lists every shortcut, and a button's tooltip shows its keys.
- Ctrl+F opens Search, Alt+← and Alt+→ go back and forward (⌘[ and ⌘] on macOS).

After Phases 4 to 6:
- Tab goes through the sidebar, the page, the queue and the player bar, with a ring on what has the
  keyboard. Arrows move inside a group, Enter presses.
- Menus, dropdowns and dialogs open, move, confirm and close from the keyboard, and hand it back.
- Track lists and grids are walked, picked from and played with the arrows, Shift, Ctrl+A and Enter.

What keeps working: the README's keys until changed, typing in a field, Esc's order, Ctrl+Z over a
dialog, the queue's Ctrl+A and Delete after a click into it, the miniplayer, media keys, mouse side
buttons, and the mouse, which shows no ring.

## Is the issue correct?

Mostly. Its description of today holds up, and so does "each shortcut in Slint is one key with its
modifiers" (`i-slint-core-1.19.1/input.rs:898`). Six things need correcting or adding:

| Issue says | What the source says |
|---|---|
| Slint gives the character "and nothing about the key itself", which "rules out" shortcuts that stay in place | True of Slint, not of Tunebirch. `winit_filter.rs:104` already runs ahead of Slint, and winit's `KeyEvent` carries `physical_key` (`winit/src/event.rs:586`). It stays out of scope, but it isn't blocked on slint#11247 |
| Focusing a dialog's field as it opens "wants a way round" | `search-view.slint:30` has it: a 1 ms `Timer` instead of `init` |
| (missing) | **Caps Lock turns every letter shortcut off.** `shortcut-scope.slint:205` compares `ev.text == "m"`, and the text arrives as `M`. Phase 1 fixes it |
| (missing) | **A layout without Latin letters has no letter shortcuts.** Slint passes on the layout's own letter (`winitwindowadapter.rs:1553`), so on a Russian one nothing types `n`. Phase 1 falls back to the key's US letter, from the same `physical_key` |
| (missing) | **A focused row that scrolls away leaves every shortcut dead**: a `ListView` destroys it, and nothing is left to pass keys up from (`window.rs:1427-1472`). So a list holds the keyboard itself, never a row |
| (missing) | **Alt+← does nothing in a text field**, which takes it as a cursor move (`input.rs:1280`). Search focuses its field on opening, so Back would be stuck there |

The comment that `@keys()` is compile-time only is out of date: 1.19 has `Keys::from_parts`. It isn't
used here, for the reasons under Decisions.

## How far towards VS Code

Its model fits. Its expression language and its JSON editor don't.

| VS Code | Here |
|---|---|
| Actions with stable names, any number of keys each | Yes |
| Two-press sequences | Yes, two presses at most |
| Your changes stored apart from the defaults | Yes |
| Record keys, see conflicts, reset one or all | Yes |
| `when` expressions the user writes | No. A few fixed conditions in code, so one key has one action and a conflict is easy to explain |
| Keys by position (`[KeyC]`) | No. The issue rules it out; the stored format leaves room |
| Editing JSON as the main way in | No. It is readable in `settings.json`, and a bad entry is skipped |

## Decisions

The first three, the letters of another script and the held keys are product choices. Say so if you
want another.

- **The arrows belong to whatever shows the ring, and only the ones it uses.** A track list takes ↑
  and ↓, so ← and → still seek there. A button takes none. A mouse click hides the ring and gives them
  all back to the player, so mouse users see no change. No extra "from anywhere" keys: Ctrl and
  Shift with the arrows are taken, and anyone can add their own. The same goes for any key a list uses,
  like Home: while the list shows the ring, it wins over an action given that key.
- **Space stays Play/Pause in track lists and grids**; Enter plays or opens, and Pick, an action like
  any other, is Ctrl+Space. On macOS it is ⌃Space, Slint's Ctrl being ⌘ there and ⌘Space Spotlight's.
  The issue's "Enter or Space does what a click would" holds for buttons, tabs, chips and the sidebar.
  A player that can't be paused from its own list is worse than one missing key.
- **Tunebirch names the keys itself, translated.** Slint's are English only (`input.rs`, a TODO in
  `Keys`' `Display`). The font has no arrows and no ⌘ ⌥ ⇧ ⌃ (checked in all three faces), so those are
  drawn as icons.
- **One key, one action.** Select all and Remove act on whatever has the keyboard, so nothing needs
  the same key twice.
- **Matching runs in Rust, not through Slint's `KeyBinding`**, which holds one press and takes the
  event before anything can decline it (`items/input_items.rs:694`). `Keys::matches` is private.
- **How a press is compared**: letters ignore Caps Lock and count Shift. A digit or symbol drops
  Shift, the character already carrying it, so `?` works on every layout and `1` on a French one. A
  held key never counts as a sequence's second press, or holding `C` would type `C` `C`.
- **A letter of another script counts as the US letter on its key**, when recording and when matching:
  one past Latin Extended-B, on `KeyA` to `KeyZ`. That is a fallback, not keys by position, so German
  Y and Z and a French layout keep following what they type. With Option held on macOS the letter is
  winit's `key_without_modifiers`, or ⌥M would be stored as `Alt+µ`.
- **Of the actions, a held key repeats only seek, volume, Previous and Next**, where a held `L` flips
  the heart over and over today. Moving through a list repeats too. Enter and Space press once: Enter
  on "Delete playlist" opens a dialog on its main button, which the held key would then press, and that
  dialog is only raised where no undo follows (`globals/dialog.slint:319`).
- **Extra modifiers no longer match.** Alt+M mutes today by accident; only documented keys stay.
- **A key that starts a sequence may also work alone, after a one second wait**, and the page says
  so. A second press that fits nothing runs the first key's action, then its own.
- **Your keys win over new defaults.** Only changed actions are stored, each with its full list, and
  an empty list means none. A default already given to another action is dropped.
- **`settings.json` holds it**, like every preference. An older build drops keys it doesn't know when
  it saves, so a downgrade loses them, as with any newer setting.
- **Esc, Tab, Shift+Tab and Enter are fixed**, listed but not changeable. On Windows no action can have
  Alt+Space either, which opens the window menu there. In a text field bare keys type, and Ctrl+A, C,
  V, X, Z and the Ctrl arrows stay the field's. Alt shortcuts run there, except on macOS, where Option
  types characters.

## Structure

`UI/` is `crates/tunebirch-ui/ui/`, `V/` is `crates/tunebirch-views/src/ui/`.

| File | Owns |
|---|---|
| `tunebirch-core/src/shortcuts/action.rs` (new) | `ShortcutAction`, its group, its stored name, its default keys |
| `…/shortcuts/{press,sequence}.rs` (new) | a press and one or two of them: comparing, reading and writing `Ctrl+Shift+N`, `C C` |
| `…/shortcuts/keymap.rs` (new) | defaults with the user's changes over them; who owns a key; assign, move, reset |
| `…/shortcuts/resolver.rs` (new) | the wait for a second press |
| `…/shortcuts/recorder.rs` (new) | what a press means while a shortcut is recorded |
| `tunebirch-app/src/{services,library}/settings/shortcuts.rs` (new) | the map from an action's name to its keys in `settings.json`, unknown names and unreadable entries kept |
| `V/shortcuts/convert.rs` (new) | Slint's events, enums and structs to the core's types, and back |
| `V/shortcuts/{mod,dispatch,page}.rs` (new) | who gets a press, running what it comes to, the page's recording and edits |
| `V/shortcuts/rows.rs` (new) | every action with its keys now, for the page, the list and the tooltips |
| `V/shortcuts/letter.rs` (new) | the letter a winit key counts as: another script's, and macOS's under Option. `winit_filter.rs` notes it for the press that follows |
| `UI/globals/shortcuts.slint` (new) | the action enum, a key cap, the callbacks Rust answers |
| `UI/globals/shortcut-actions.slint` (new) | `run(action)`: what each does and when it stands down |
| `UI/globals/shortcut-text.slint` (new) | every action's, group's and key's words |
| `UI/layout/shortcut-scope.slint` | Esc, and passing the rest on. Its volume and seek timers stay |
| `UI/components/key-caps.slint` (new) | drawing a shortcut: page, list, tooltip |
| `UI/components/key-chip.slint` (new) | a shortcut in a pill, and an action's name beside its pills: page and list |
| `UI/views/settings/keyboard-section.slint`, `components/settings/{shortcut-row,key-recorder}.slint` (new) | the Keyboard page |
| `UI/components/dialog/shortcuts-body.slint` (new) | the `?` list |
| `UI/components/control-focus.slint` (renames `screen-reader-focus.slint`) | `FocusStop`, where the keyboard can sit, with `tab-stop`, off where the control takes only a screen reader's request; `ControlFocus`, that plus Enter and Space |
| `UI/components/list-focus.slint` (new) | the keyboard for a whole list: which item is current, what each key does, where Tab comes in, a Shift run |
| `UI/components/list-view.slint` (new) | the `ListView` every virtualized list is made of: a `ListFocus` inside it, the row a screen reader is led to, scrolling to it |
| `UI/components/grid/card-picks.slint` (new) | a grid's picks as its keyboard makes them |
| `UI/components/focus-ring.slint` (new) | drawing the ring, inside its host's edge since scrollers clip, in the accent or the host's own ink |
| `UI/components/group-focus.slint` (new) | one member of a set that is a single Tab stop: which member that is, and moving to another |
| `UI/components/menu-focus.slint` (new) | one entry of a menu with a flyout: whether it is in the menu or the flyout, and stepping into the flyout |
| `UI/components/popup-focus.slint` (renames `focus-loss-watcher.slint`) | a popup's: holding the keyboard while it is open, moving it between the entries, and closing it when the window loses focus |
| `UI/components/dialog/modal-card.slint` | a modal's: holding the keyboard while it is open, keeping Tab inside, and when it is placed |
| `UI/globals/keyboard-focus.slint` (new) | whether the ring shows, whether a control has the keyboard, who may take it from a Tab, the two private keys, the arrow arithmetic by columns |
| `V/keyboard_focus.rs` (new) | sending Tab, putting a lost keyboard back, and letting go of a control on a pointer press |
| `UI/components/focus-mirrors.slint` (new) | the watchers `app-window.slint` holds today: what a page, tab, detail, dialog or miniplayer change does to focus and the composite scroll |
| `UI/globals/dialog-confirm.slint` (new) | whether a dialog can be confirmed, confirming it, and which kinds stay open after |

The ring is apart from `ControlFocus` because `ControlFocus` has to be its host's first child, which
everything after it paints over, and a `z` would move it in the tree that Tab follows
(`i-slint-compiler-1.19.1/passes/z_order.rs`, `reorder_static_z`). So the ring is mounted last.

Collapsed first, in the phase that needs it:
- The 150-line `if` chain in `shortcut-scope.slint` becomes one table (Phase 1).
- A dialog's confirm is written five times: two fields and the button in `dialog.slint`, its condition
  inline at `:335-369`, then `scrobble-listenbrainz-body.slint:14` and `RadioForm.submit-if-ready`
  (`dialog-forms.slint:283`), which also lets a directory's station through without a URL. They become
  `DialogConfirm`, that rule included (Phase 5).
- Lists, grids, tabs, chips and the sidebar share `KeyboardFocus.landing` instead of each doing arrow
  maths.

Line cap (700): `app-window.slint` is at 644, Phase 4 having moved the watchers that regrab focus into
`components/focus-mirrors.slint`, mounted on the root as `SectionGates` is.
`settings.slint` (669) isn't touched, the shortcuts having a global of their own.
`globals/dialog.slint` (518) gains two kinds. No other file this plan grows is over 500.

## Prior art

Ideas only: the four apps here are GPL or AGPL.
- **sonora** `crates/input/src/shortcuts.rs`: only changes stored, and a user's key beats a new default
  (`:105-117`), which it had to add after release. Not taken: deleting unknown names on save.
- **Winc** `crates/winc-keymap/src/custom.rs`: a key that starts another's sequence counts as a clash
  (`:232`), and the move is shown before it happens. The US letter stands in for another script's
  (`src/lib.rs:176`), though only under a modifier. Not taken: its five second wait
  (`winc-app/src/app/input/keyboard.rs:35`).
- **rox** `crates/rox/src/settings/window/keymap_page.rs:170,207`: chips with an × and a +. Not taken:
  a new default beats a user's key when its action sits later in the table (`src/keymap.rs`).
- **gpui** 0.2.2, `rox/vendor/gpui/src/window.rs:4515-4541`: wait one second, then run the single key.
- **nori** `crates/desktop/src/keys.rs:118-126`: without modifiers, Shift is part of the character.
  `src/app.rs:2211` takes back a keyboard nothing holds. Not taken: it asks Slint's internals, where a
  private key asks through public API.
- **Slint's `StandardListView`** (`widgets/common/listview.slint`): one focus holder inside the list,
  an index, and `accessible-delegate-focus` so a screen reader follows it. The model for `ListFocus`
  (Phase 6).

## Phase 1: one table behind every shortcut

1. The core module with 38 actions: today's 34, plus Back, Forward, Search and Shortcut list. Back and
   Forward differ on macOS. Shortcut list has its key and opens nothing until Phase 3.
2. `ShortcutScope` keeps Esc and hands every other press to `Shortcuts.press`. Rust resolves it and
   calls `ShortcutActions.run`, whose answer says whether the key was used. The dialog, welcome card,
   queue, forced rail and miniplayer conditions move there unchanged. The four new actions stand down
   in the miniplayer, whose page is hidden.
3. The winit filter notes the key behind each press (`letter.rs`). The note counts only for the
   character it typed, since the scope sees a press twice and one from the MCP server leaves no note.
4. `capture-key-pressed` on the scope takes a sequence's second press, and Alt shortcuts, ahead of a
   focused field. Esc, a mouse press or the window losing focus ends a wait. No default is a sequence,
   so the wait gets its hand check in Phase 2.
5. Back and Forward reach `nav_history::step` through two new `Nav` callbacks, and it holds the
   `overlay_open` check for them and `nav_button`. That check gains the welcome card and the
   miniplayer, so the mouse's side buttons and the wheel stand down under them too. Search closes Now
   Playing and the floating queue, and refocuses its field when already open. Settings closes both too,
   or Ctrl+, changes a page nobody sees. The queue closes through `Queue.close-overlay`, as it now does
   for the player bar's links and `settings_page::open_on`.
6. Tests this breaks, fixed here: `onboarding.rs`, `card_selection.rs` and `queue_panel_tests.rs` match
   conditions that move. `nav_transition.rs` holds the moved code too: opening a page or closing Now
   Playing needs its `Nav.pending-enter-from` line just above.
7. A filter box left by a click on the page hands the keyboard to `ShortcutScope`
   (`Shortcuts.regrab-tick`). It went to nothing, which left every shortcut dead, Ctrl+F included.
8. Undo and Select all stand down in a focused field, which lets both through on a layout without Latin
   letters. `ShortcutScope` hands `ShortcutActions` the flag, a global reading it always `false`.
9. Docs: the README table gains the new keys; `ui-patterns.md`'s `ShortcutScope` contract.

Check by hand: every README row, each letter with Caps Lock on and on a Russian layout, `0` to `9`,
`L` held, Alt+← out of Search with its field focused, letters typed into Search, Ctrl+Z over a dialog
and in a field on a Russian layout, Ctrl+F and Ctrl+, over the floating queue, the queue's keys, the
miniplayer and Mouse-4 in it.

## Phase 2: the Keyboard page

The core module gains what this phase is the first to call: an action's group and stored name, reading
and writing `Ctrl+Shift+N` and `C C`, and the keymap's assign, move and reset.

Undo and the queue's Select all stand down in a focused field whatever key they are given, an Alt one
included.

1. Persistence through `Shadowed::apply_latest`, as crossfeed does, so a slower older write can't land
   last. A key that can't be read is logged and skipped, and stays in the file. For that an entry reads
   as its keys or else as raw JSON: typed strictly, one `"next": 5` resets the whole map
   (`atomic_file.rs:46`), and the next save erases it.
2. A 14th Settings category between Accessibility and About: `settings-page.slint`,
   `settings-view.slint`, `settings-router.slint`, a page file, `settings_page.rs` and the two lists in
   its tests. Its `keyboard` icon joins `scripts/icons.txt` with the arrow and macOS key icons, then
   `subset-icon-fonts.py` and `check-icons.py`.
3. A row per action: its shortcuts as caps with ×, a + to record, a reset shown only once changed.
   Settings search matches actions by asking Rust per group, Slint having no loop to do it with.
4. The recorder: Esc cancels, a modifier alone is ignored, Tab, Enter and Windows' Alt+Space are refused
   with a reason. The first press shows at once and is kept if no second follows within the wait.
   `Shortcuts.capture` hands Rust every press while it records, its capture running first
   (`window.rs:1427-1472`), or recording Alt+← would go Back. A press, mouse or touch, or a lost window
   focus ends it, keeping a key already shown, and the press goes no further, the row changing height
   under the pointer.
5. Under the row: "N already runs Next" with Move Here and Cancel, or that a key now waits because it
   starts a sequence. A move changes both rows and saves both, so taking the key off again doesn't
   hand it back. Reset takes an action's default keys back from whoever has them. Reset all asks first, in
   a dialog kind of its own.
6. Docs: README's settings text, `ui-patterns.md`'s catalogue.

Check by hand: a single key, a modified one, `C` `C`, three on one action, none, keys in use moved and
cancelled, Alt+← recorded, `N` alone with `N` `N` elsewhere, both resets, a restart, a bad key and a
number in place of the list edited into `settings.json`, a German layout (Y and Z), a French one
(digits) and a Russian one, the page in German.

## Phase 3: showing the keys

1. `DialogKind.shortcuts`, opened by `?`: read-only, scrolling, grouped as the page is, plus a group of
   fixed keys. Off in the miniplayer, as `Q` is. The README table gains `?`. Two columns, one in a
   narrow window. Tab's and Enter's words come true with Phases 4 and 5.
2. `Tooltip` draws the first shortcut after its text, given an action by its button. The spoken name
   stays the tooltip's words. Mounts: play, previous, next, shuffle, repeat, favorite and queue, the
   miniplayer's copies of them, New Playlist, maximize, and the rail's Search, Settings and Expand. New
   Playlist's and the rail's are drawn elsewhere from a text they publish, so the action travels with
   it. Mute has no button, so only the lists show it.
3. `undo-section.slint:28` spells "Ctrl+Z" in its text; it shows the current keys instead.

Check by hand: change Next, then its tooltip, `?` and the page all show the new key; hold-to-rewind
tooltips; a long translation.

## Phase 4: Tab, the ring, and every single control

1. What this rests on, read in Slint 1.19.1's source:
   - A key sent from inside the winit filter is safe, the backend taking the filter out before it runs
     (`winitwindowadapter.rs:1470`).
   - So is one sent from inside a key handler. A handler already running is skipped by that key
     (`callbacks.rs:34`), a Rust one included, so nothing may count on it hearing it.
   - Slint scrolls whatever takes the keyboard into view, by its own box (`window.rs:1647`). A
     `FocusScope` with no height of its own takes its host's, as in Slint's own `Button`.
   - A Tab with nothing focused starts at the open popup, or at the window (`focus_next_item`).
2. **A lost keyboard recovers by itself.** Before each press the filter sends a private key, U+F7FF,
   which Slint gives no meaning. `ShortcutScope` and `PopupFocus` accept it. A rejection means the
   holder is gone, and a Tab only those two take puts one of them back before the real key lands. With
   Shift held that Tab goes back to the last control instead, so the let-go key (4) follows it. With
   Ctrl, Alt or Meta held it moves nothing, and the window's `take-keyboard()` does it.
   `ShortcutScope` is no Tab stop itself. A Tab pressed while it holds the keyboard skips the sidebar
   and starts at the page.
3. `ControlFocus` on every single control, the dropdown and facet options and the switches included. A
   disabled control is skipped. Rows and cards keep a `FocusStop` that takes only a screen reader's
   request, until Phase 6.
4. The ring shows unless the last input was the pointer's. A press hides it and lets go of a control,
   never of a text field, through a second private key, U+F7FE. On a filled control the ring sits a
   little inside the fill. A control's tooltip shows with its ring, or a button with only an icon says
   nothing. Enter and Space ignore a held key's repeats.
5. `GroupFocus` for the sidebar, tab bars, Settings' categories, chips, choices, colour dots, sort pills,
   Radio's suggestions and a track list's column headers. A move doesn't pick; Enter or Space does. Each
   member holds the keyboard itself and only the current one is a Tab stop: an arrow names the next one
   and sends a Tab or Shift+Tab, so Slint scrolls to the member and a screen reader is on the control.
   Breadcrumbs are stops of their own, an arrow having no way past the ones the bar cuts off.
6. Sliders: the arrows along the slider step it, Home and End go to the ends. A held key previews and
   saves once let go, except on a rating, which has no preview and saves each star once.
7. `FocusMirrors` takes the 11 watchers that call `grab-focus()` out of `app-window.slint`. The seven for
   page, tab and detail changes stand down while a control has the keyboard, so Enter in the sidebar
   stays there. The miniplayer's doesn't, the swap destroying every control in the window.
8. Not Tab stops: the title bar's buttons, resize handles, scrollbars, buttons in a row, and those that
   only show on hover. The row's or card's menu has those actions.
9. `PopupFocus` wraps what is in a popup and holds the keyboard while it is open, leaving Esc to Slint,
   which closes the menu. `MenuSurface` is gone, its watcher being this one's.
10. Tab order fixed where a constant `z` had moved an element: Search's bar and the miniplayer's Shuffle.
    A button whose press removes it hands the keyboard to a neighbour first, where one can take it.
11. Fixed here: `screen_reader.rs`, `popup_dismiss.rs` and `hero_backdrop_tests.rs` name what moved.
    Docs: `ui-patterns.md`, `slint-pitfalls.md` and the README's shortcuts.

Check by hand: Tab and Shift+Tab across every page, a control below the fold scrolled fully into view,
no ring after a click, seek and volume arrows after a click, sliders, a disabled Settings row skipped,
the recent searches cleared from the keyboard then `N`, a tooltip on Tab, the ring over a hero and on an
accent button, a menu closed with Esc and one closed with the mouse, Orca on a button, a switch and a
slider, both title bar kinds, light and dark themes.

## Phase 5: menus and dialogs

1. What this rests on, read in Slint 1.19.1's source:
   - `focus()` on a disabled `FocusScope` walks on to the next item that takes a Tab, whatever is held
     (`move_focus`). So nothing but an arrow in a menu and Shift+Tab past a dialog's start sends a key.
   - `KeyboardFocus.aim` says who takes one on such a walk: every stop, text fields alone, what holds
     the keyboard while no control does, or what lost it to a dialog. A `TextInput` takes every Tab
     while it is enabled, so a field binds that to it.
   - A `changed` handler can run before the content its change mounts is built, so a dialog's keyboard
     is placed from a timer that has Slint build first.
2. `PopupFocus` puts the keyboard on the first entry, or a dropdown's current one, where the popup was
   opened from the keyboard. Opened with the mouse, the first arrow does. ↑ and ↓ move by sending Tab and
   Shift+Tab, which Slint keeps inside a popup. → opens a flyout, ← leaves it, except on a menu's rating,
   which steps with both. Speed and Sleep move after their menu in the tree, stepped forward into.
3. Radio's filter lists scroll at once to the option that gains the keyboard. Slint's own scroll is
   eased, so a held ↓ outran the rows a `ListView` had built. ↓ from the search box goes to the first
   match, past the box's ✕, which stays a Tab stop. ↑ stops at the box, and End is the list's last.
4. Closing a popup hands the keyboard back; Slint does that already (`close_popup_impl`).
5. `ModalCard` keeps Tab inside with a marker at each end, for dialogs and the welcome card alike, and
   holds the keyboard for what no control in it does, so a click on a dialog leaves it there. On opening,
   the first field gets it, else the main button, else the first control. The `?` list opens on the list,
   the equalizer on Done. Opened with the mouse, a dialog with no field gives no button the keyboard:
   Enter confirms, and a Space meant for the player does nothing.
6. Closing hands it back: openings are numbered, and the control or field that lost the keyboard to one
   takes it again. After a mouse close, or with that control gone, `ShortcutScope` has it.
7. Enter confirms through `DialogConfirm`, from any single-line field and from a dialog no control took
   it in. A field with its own Enter keeps it: the lyrics search, the equalizer's numbers, the lyrics
   timing editor's, multi-line text. `SingleLineInput` drops a held Enter's repeats before Slint's
   `accepted` sees them, and no field types an Enter or a Space held on from the button that opened it.
8. The last two `grab-focus()` calls for dialogs and the welcome card go; the queue's stays. A lost
   keyboard is put back by the same walk, so Shift no longer needs a case of its own.
9. The `?` list scrolls with ↑, ↓, Page Up, Page Down, Home and End, and so do the lyrics in Find Lyrics.
   Neither holds anything to focus, so Tab can't bring the rest into view. A screen reader misses the
   same rows, Slint hiding from it what a scroller has out of view.
10. Docs: `ui-patterns.md`, `slint-pitfalls.md` and the README's shortcuts. `screen_reader.rs` names
    `MenuFocus`.

Check by hand: every menu and dropdown, every dialog kind opened, tabbed round, confirmed and
cancelled, Ctrl+N then typing, Delete Playlist by Enter and with Enter held from the menu on, the
two-step duplicate and import dialogs, a dialog opened from a menu and closed, the `?` list scrolled in
a short window, Ctrl+N from Search and Esc back into it, a delete dialog opened with the mouse then
Space, Orca on a menu and a dialog.

## Phase 6: lists and grids

1. What this rests on, read in Slint 1.19.1's source:
   - `accessible-delegate-focus` looks for the row no further than the next element with a role
     (`accessibility.rs:80-154`), so the holder has to sit inside the `ListView`, which the compiler
     keeps to its one `for` (`object_tree.rs:1844`). It goes by the type's name and takes one of ours.
   - `ensure-row-visible` finds a row that isn't built, and `ensure-visible` moves every scroller round
     an element. Both, with `instant`, also end a scroll Slint is easing, which writing `content-y`
     doesn't.
2. `ListFocus`, one holder for the whole list, with the current item an index, so a sort or a fetch
   can't lose it. It sits in a `ListView` of our own, which every virtualized list is now made of, and in
   card strips, lyrics and a station's history. The picker dialogs' rows, mosaic covers and recent
   searches take `GroupFocus`, nothing destroying their members.
3. A row a screen reader focuses hands the keyboard to its list, at its own place, and the reader follows
   it through `accessible-item-index`, which the duplicates' headers and copies gain.
4. It scrolls to the current item before Slint would, its own scroller first and then the ones round it,
   so Browse, Artist Detail and Search need nothing of their own. Search's floating bar is `head-room`.
5. ↑ and ↓, Home, End, Page Up and Page Down move, and ← and → in a grid. Shift with them picks a run
   from the item it starts on, in place of earlier picks. Tab comes in at the item it left, or the first
   on screen. Enter does nothing on a row still loading, and opens the menu where a click does nothing.
6. Pick is the 39th action. It, Select all and Remove go to the list with the keyboard by a private key,
   ahead of the queue. Remove acts in a playlist, the queue and Up Next. The three are a group of their
   own on the Keyboard page, in place of the queue's.
7. Menu or Shift+F10 opens the current row's own menu at the row.
8. The timing editor's rows have no menu, so the picked one's controls are Tab stops, and a field gives
   the keyboard back as its typing ends.
9. Memory: measured against the commit before and against main on the large library, scrolling Songs,
   Albums, Artists and the queue. Private memory is level with both, the property each row gains included.
10. Docs: README, `ui-patterns.md` and `slint-pitfalls.md`. Tests that named what moved: `scrollbars.rs`,
    `playlists_tests.rs`, `queue_panel_tests.rs`, `card_selection.rs`, `screen_reader.rs`.

Check by hand: a few thousand rows walked with ↓ held, Home, End, Page Up and Down, Shift runs up and
down across the screen's edge, sort while on a row, Enter, the menu, Space pausing, Esc clearing picks,
each grid at two widths, the nested lists in Browse, an artist and Search, Tab into a list scrolled
halfway, and Orca saying the row, in a long duplicates list too.

## Phase 7: Tests

## Out of scope

- From the issue: background shortcuts, keys by position, holding a key as a modifier.
- Reordering, resizing and hold-to-scan from the keyboard: drags and holds, not clicks.
- Actions without a key today, like opening My Library. The table takes each as one entry.
- Typing a name to jump to it in a list: bare letters are shortcuts.
- A grid remembering its card after you come back from a detail page.
- Esc in the two-step dialogs closes them while the button says Back. It does so today.
- A text field's own Ctrl+A, C, V, X and Z on a layout without Latin letters: Slint matches the letter
  typed (`InternalKeyEvent::shortcut`), so the field ignores them.
- `Q` on a Greek layout: that key types `;`, no letter, so nothing says it stands for one. Phase 2 lets
  the queue take another key.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and all 15 catalogs finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`. Its key presses skip the winit filter, so Phase 1's letters
  and Phase 4's recovery need a real keyboard
