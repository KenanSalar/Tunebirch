# Plan: Start at Login with the window open

Status: in progress. Each phase is ticked here in its own change.

- [x] Phase 1: the login entry records how it starts
- [ ] Phase 2: the Start at Login picker
- [ ] Phase 3: a Startup step on the welcome card
- [ ] Phase 4: Tests

## What changes for the user

Today Settings ▸ Window ▸ Start at Login is a switch. On, Tunebirch starts at login hidden in the
tray; the window opens only when no tray icon is active. Someone who keeps the tray icon on can't
have the window open at login.

After this lands the switch is a picker of three chips, `Off` / `In the Tray` / `Window Open`:
- **Off:** nothing starts at login (the default, as today).
- **In the Tray:** today's on: hidden in the tray, or with the window open where no tray is active.
- **Window Open:** starts at login with the window drawn, whether or not a tray icon is up.
- The description reads "Start Tunebirch when you log in, hidden in the system tray or with its
  window open." With no tray icon active it reads "Start Tunebirch when you log in. With no system
  tray icon active, its window opens either way."
- The welcome card gains a fourth and last step, **Startup**, holding the same chips beside Resume
  on Startup and, while a tray icon is up, Close to Tray. The header reads "Four quick steps…".
  Installs that have already seen the card aren't shown it again.

What keeps working:
- An entry switched on under 0.27.0 reads `In the Tray` with nothing to do; the first boot adds
  the Linux entry's mark (below) and leaves it otherwise as it was.
- `tunebirch --hidden` by hand, and a plain launch showing the window.
- An entry switched off in Task Manager, Windows Settings or the desktop's autostart settings
  reads `Off`, re-read on focus.
- A launcher the desktop's own autostart settings copied in reads `Off` and boot leaves it
  byte-identical.
- A dev build's own entry (`<app id>.Devel.desktop`, `Tunebirch (development)`).
- The MSI's uninstall and `uninstall-linux.sh` remove the entry: its name doesn't change.

## Decisions

- **The entry is still the whole setting**, now including how it opens: no entry (or one switched
  off) is `Off`, an entry whose command carries `--hidden` is `In the Tray`, one without is
  `Window Open`. Nothing goes into `settings.json`, so turning it off and on loses nothing a
  setting would have kept, and another tool's change shows on focus as today.
- **The mode is `launch::StartMode`**, the type a launch already parses `--hidden` into: the
  login entry reads and writes `Option<StartMode>`, `None` being `Off`. No new enum.
- **Linux tells its own entry by a mark.** A `Window Open` entry carries no `--hidden`, which is
  today's only way to tell Tunebirch's entry from the launcher a desktop copies in under the same
  file name. Every entry Tunebirch writes gains an `X-Tunebirch-Login=true` key in
  `[Desktop Entry]` (spelled once, from the brand macro). An entry is Tunebirch's when it carries
  the mark, or carries `--hidden` without it, the shape 0.27.0 wrote and boot's refresh then marks.
- **Off removes only Tunebirch's own entry on Linux.** The desktop's copy reads `Off`, and a click
  on the already selected `Off` chip still emits, so `disable` deletes the file only when it is
  Tunebirch's. Windows needs no such test: the Run value's name is Tunebirch's own.
- **Picking another mode rewrites the entry in place**, through `enable`, which already clears a
  disable mark (`Hidden=true`, the `StartupApproved` twin).
- **Boot's refresh keeps the mode** it reads while repointing a moved binary.
- **A downgrade to 0.27.0** reads a `Window Open` entry as off and leaves it in place, so it keeps
  starting at login with the window while its switch reads off.

## Structure

Paths below are under `crates/`, and `…` stands for `src/services/platform/` in
`tunebirch-platform`.

| File | Owns |
|---|---|
| `tunebirch-platform/…/launch.rs` | `HIDDEN_FLAG`, now private, and `StartMode`, which gains the one parse of a command line's mode (argv, an `Exec=` value, a Run value) and `command_line`, appending the mode's flag to a quoted program |
| `tunebirch-platform/…/desktop_entry.rs` | `for_login(exe, StartMode)`, and the mark's one spelling |
| `tunebirch-platform/…/login_entry/mod.rs` | `read() -> AppResult<Option<StartMode>>`, `enable(StartMode)`, `disable()`, `refresh()` |
| `tunebirch-platform/…/login_entry/xdg.rs` | Whose entry it is (the mark, or an unmarked `--hidden`), its mode, a delete limited to its own |
| `tunebirch-platform/…/login_entry/run_key.rs` | The Run value's mode on read, the mode's flag on write |
| `tunebirch-platform/…/login_entry/unsupported.rs` | The new signatures |
| `tunebirch-views/src/ui/appearance/login_start.rs` | The picker: chip index to and from `Option<StartMode>`, the read-back landing the index |
| `tunebirch-ui/ui/settings.slint` | `start-at-login-idx` and `start-at-login-changed(int)` in place of the bool pair |
| `tunebirch-ui/ui/views/settings/window-chrome-section.slint` | The row, now a `SettingRowStacked` holding `StartAtLoginChips` |
| `tunebirch-ui/ui/components/settings/startup-controls.slint` | `StartupText`, the words of the three startup rows that Settings and the welcome card both print, and `StartAtLoginChips` |
| `tunebirch-ui/ui/components/onboarding/startup-panel.slint` | The welcome card's Startup step |
| `tunebirch-ui/ui/components/onboarding/onboarding-feature-row.slint` | `OnboardingFeatureRow` and its stacked twin, sharing the glyph and copy columns |

Lines now (`wc -l`): `launch.rs` 76, `desktop_entry.rs` 68, `login_entry/mod.rs` 52, `xdg.rs` 108,
`run_key.rs` 75, `unsupported.rs` 28, `login_start.rs` 112, `settings.slint` 669,
`window-chrome-section.slint` 336, `startup-controls.slint` 30, `startup-panel.slint` 47,
`onboarding-feature-row.slint` 100, `onboarding-overlay.slint` 160. Nothing comes near 800.

Duplication collapsed first, in Phase 1:
- **A command line's mode is parsed in two places**, `Launch::from_args` and `xdg::starts_hidden`,
  and Windows would make a third. `StartMode` gets the one parse, and all three call it.
- **`<exe> --hidden` is rendered in two places**, `desktop_entry::for_login` and
  `run_key::rewrite`, each interpolating `HIDDEN_FLAG`. Both go through `StartMode::command_line`.

## Prior art

- **sonora**, `crates/state/src/autostart.rs`.
  - Taken: an `X-Sonora-Autostart=true` key marks the desktop entry as its own (`:18`), and only an
    entry carrying it is ever removed (`:151`, `:177-184`), since other tools write autostart files
    too.
  - Not taken: its `launch_at_login` setting is the truth (`settings.rs:500-502`), so a Task Manager
    disable leaves its switch on. It has one mode, no hidden start.
- **fooyin**, `src/gui/settings/generalpage.cpp:146-153`, and **Strawberry**,
  `src/core/mainwindow.cpp:1065-1104`.
  - Both offer a startup behaviour picker (fooyin: Normal, Start maximised, Start hidden to tray,
    Remember; Strawberry: Show, Show maximized, Show minimized, Hide, Remember).
  - Taken: the choice is a picker with first-class entries, not a switch naming one of them.
  - Not taken: it governs every start, so a launch from the menu can open with no window. Here the
    mode belongs to the login entry alone and a plain launch still shows the window.

## Phase 1: the login entry records how it starts

The switch keeps its look: on writes `In the Tray`, and any entry that reads `Some(_)` shows on.

1. **`launch.rs`.** `StartMode` gains a parse over any command line's arguments, which
   `Launch::from_args` calls, and `command_line(program)`, which appends ` --hidden` for `Hidden`
   and returns `program` as it is for `Shown`, so the flag is written in one place.
2. **`desktop_entry::for_login(exe, start)`** renders `Exec=` with the mode's flag, `TryExec=` as
   today, and the mark.
3. **`xdg.rs`.**
   - `read()`: present, Tunebirch's, and not `Hidden=true` gives `Some(mode)` from `Exec=` in
     `[Desktop Entry]`; anything else `None`.
   - `disable()` deletes the file only when it is Tunebirch's.
   - `rewrite(exe, start)` as today, through `atomic_file::write_if_changed`.
4. **`run_key.rs`** (blind from Linux). `read()` takes the mode from the whole Run value, as `xdg`
   reads the whole `Exec=`; `rewrite(exe, start)` writes `"<exe>"` plus the mode's flag, skipping an
   identical value as today.
5. **`login_entry/mod.rs`.** `read`, `enable(start)` and `disable`; `refresh()` rewrites with the
   mode it read. The `//!` header stops saying the entry starts hidden.
6. **`login_start.rs`** adapts to the new calls, the switch writing `StartMode::Hidden`.
7. **Docs.** Only the anchors this phase makes wrong: the `//!` headers of `login_entry/mod.rs`,
   `xdg.rs` and `desktop_entry.rs`, and `for_login`'s doc.
8. **Tests the phase breaks** are fixed in it: `xdg_tests.rs` and `desktop_entry_tests.rs` call
   the changed signatures.

**Hand checks on Linux** (KDE Plasma, dev build under `cargo mcp`, so the `.Devel` entry):
- A dev entry in 0.27.0's shape (`--hidden`, no mark): the switch reads on, and boot adds the mark
  and changes nothing else.
- A launcher copied in by KDE's Autostart settings: the switch reads off and the file is
  byte-identical after boot; switching on replaces it with the marked hidden entry.
- Switch off: the entry is deleted. With the copied launcher in place and the switch off, it stays.
- A hand-written marked entry without `--hidden` reads on.

Its Windows hand checks run with Phase 2's.

## Phase 2: the Start at Login picker

1. **`settings.slint`.** `start-at-login: bool` and `start-at-login-changed(bool)` become
   `start-at-login-idx: int` and `start-at-login-changed(int)`, the comment naming the chip order
   (0 Off, 1 In the Tray, 2 Window Open) and that Rust maps it.
2. **`window-chrome-section.slint`.**
   - The row becomes a `SettingRowStacked` with a `ChipGroup`, `manual: true`, its
     `selected-index` bound to `Settings.start-at-login-idx`, so a failed write leaves the chips
     where the read-back put them.
   - The label stays declared once; the description swaps on `Settings.tray-active` as today, with
     the two strings under "What changes for the user". `row-visible`, `has-matches`, the
     `any-above-*` chain and the divider are unchanged.
   - The chips are `@tr("Off")`, `@tr("In the Tray")`, `@tr("Window Open")`, one per line, with a
     `// Translators:` line above `Window Open` saying it is how Tunebirch starts at login.
   - The icon stays `login`, already subset.
3. **`login_start.rs`.** The callback maps the index to `Some(mode)` (enable) or `None` (disable);
   the read-back lands the index. Index and mode map in one pair of functions, as
   `window_settings::{idx_for, style_for}` do for caption styles.
4. **Translations.** `scripts/update-translations.py`, then every catalog finished: no empty
   `msgstr`, no `#, fuzzy`.
5. **Docs.**
   - README's System integration bullet (`README.md:218`): the three choices, the tray fallback,
     and `--hidden` by hand.
   - `desktop-shell.md`'s Start at Login bullet: how a login start opens is the entry's too, never
     a `settings.json` field.

**Hand checks on Linux:**
- Each chip writes the expected entry (`Exec=` with or without `--hidden`, the mark, `TryExec=`)
  and reads back; `Off` deletes it.
- `In the Tray` to `Window Open` rewrites in place; with `Hidden=true` added by hand first, the
  pick clears it.
- Turned off elsewhere (Remove in KDE's Autostart settings), the picker reads `Off` on focus.
- A login, simulated as for 0.27.0 (`systemd-xdg-autostart-generator` into a scratch folder, then
  the unit's command under `systemd-run --user`): `Window Open` draws the window with the tray up;
  `In the Tray` doesn't; with the tray icon off both draw it.
- The description swaps with the tray icon off, and Settings search finds the row by either form.
- A moved AppImage with `Window Open`: `Exec=` and `TryExec=` follow and the mode stays.
- A German or other catalog shows the chips and description translated.

The Linux checks have passed; Phase 2 is ticked once the Windows 11 set and its gates do.

**Hand checks on Windows 11** (Phase 1's included; its `run_key.rs` edit was written blind from
Linux, so the gates run there first):
- `Window Open` writes `"<exe>"`, `In the Tray` writes `"<exe>" --hidden`, `Off` deletes both
  values; Task Manager and Settings ▸ Apps ▸ Startup still list it as "Tunebirch".
- A relaunch from the same path leaves the Run value alone, in either mode.
- Switched off in Settings ▸ Apps ▸ Startup, the picker reads `Off` on focus; picking a mode
  clears the mark.
- A login, simulated by starting the Run value's command: `Window Open` draws the window with the
  tray up.

## Phase 3: a Startup step on the welcome card

Duplication collapsed first: the chips and the conditional descriptions of Start at Login and
Close to Tray would be a second copy in the card, so they move into `startup-controls.slint`.

1. **`startup-controls.slint`.** `StartupText` holds the label and description of Start at Login,
   Resume on Startup and Close to Tray, the msgids unchanged; `StartAtLoginChips` the three chips,
   their `// Translators:` line moved byte for byte.
2. **Settings.** `window-chrome-section.slint` and `playback-section.slint` read the rows' words
   from `StartupText` and mount `StartAtLoginChips`, looking as before.
3. **`onboarding-feature-row.slint`.** The glyph and copy columns become unexported components,
   shared by `OnboardingFeatureRow` and its stacked twin for a control that sits under the copy.
4. **`startup-panel.slint`.** Step 4: Start at Login (where supported), Resume on Startup, and
   Close to Tray (while a tray icon is up), each control firing its Settings row's callback. The
   summary drops the tray clause with no tray icon active.
5. **Overlay and global.** `step-count` 4, a fourth state and branch, the step dots on
   `step-count`, the header saying four. `ONBOARDING_VERSION` stays, so only a first launch or
   Settings ▸ About shows the step.
6. **Tests the phase breaks.** `onboarding_tests.rs` counts four panels, and its dots half goes, the
   dots now reading `step-count`.
7. **Translations** and **Docs**: the header, title and two summaries in every catalog; README's
   first-run card bullet and the Start at Login bullet.

**Hand checks on Linux:**
- Settings ▸ About ▸ Welcome Guide: four dots, the header says four, and Next reaches Startup,
  where Done closes.
- Each chip writes the entry and reads back, matching Settings ▸ Window, and an entry switched off
  in KDE's Autostart settings moves the card's chips on focus.
- Resume on Startup and Close to Tray move with their Settings switches, both ways.
- With the tray icon off: no Close to Tray row, the short summary, and the no-tray description.
- The card eases to the step's height; a German catalog shows the new copy.
- Settings ▸ Window and ▸ Playback look unchanged, and search finds all three rows.

The Linux checks have passed. Its Windows check runs with Phase 2's, and the phase is ticked once it
does: the step shows with the tray up, and the chips write the Run value as Settings does.

## Phase 4: Tests

## Out of scope

- **macOS:** no macOS build ships. Its login item can come with one.
- **A start mode for every launch** (fooyin's and Strawberry's startup behaviour): a plain launch
  keeps showing the window.
- **Reading the desktop's copied launcher as `Window Open`:** it isn't Tunebirch's to report,
  repoint or delete.
- **Flatpak and Snap**, which would go through the desktop's background portal.

## Gates, every phase

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, so a test the phase breaks is fixed in that phase
- The comment audit in `code-style.md`
- The `run_key.rs` edit runs the same gates on the Windows machine
