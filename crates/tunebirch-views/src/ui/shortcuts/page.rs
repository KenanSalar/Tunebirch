//! Settings' Keyboard page: a row per action, the shortcut being recorded, and each edit with its
//! save. An edit changes `AppState`'s keymap first, so the next press already runs by it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use slint::language::KeyEvent;
use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel, Weak};

use super::convert::{core_action, core_group, press_of, slint_action, slint_keys, slint_press};
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_core::shortcuts::action::{ShortcutAction, ShortcutGroup};
use tunebirch_core::shortcuts::keymap::Keymap;
use tunebirch_core::shortcuts::recorder::{Heard, Recorder};
use tunebirch_core::shortcuts::resolver::SEQUENCE_WAIT;
use tunebirch_core::shortcuts::sequence::Sequence;
use tunebirch_core::utils::needle::fold_needle;
use tunebirch_ui::{
    AppWindow, ShortcutEdit, ShortcutEditStage, ShortcutEntry, ShortcutText, Shortcuts,
};

struct Recording {
    action: ShortcutAction,
    recorder: Recorder,
}

/// A shortcut another action has, until the user says whether it moves.
#[derive(Clone, Copy)]
struct Clash {
    action: ShortcutAction,
    shortcut: Sequence,
}

pub(super) struct KeyboardPage {
    app: Weak<AppWindow>,
    state: AppState,
    /// Handed out whole, a page mounted again reading the same rows.
    groups: Vec<(ShortcutGroup, Rc<VecModel<ShortcutEntry>>)>,
    recording: RefCell<Option<Recording>>,
    clash: Cell<Option<Clash>>,
    /// How long a first press waits for a second.
    wait: Timer,
}

impl KeyboardPage {
    pub(super) fn new(app: Weak<AppWindow>, state: AppState) -> Self {
        let keymap = state.shortcuts.picked().clone();
        let mut groups: Vec<(ShortcutGroup, Rc<VecModel<ShortcutEntry>>)> = Vec::new();
        for action in ShortcutAction::ALL {
            let entry = entry(&keymap, action);
            match groups.iter().find(|(group, _)| *group == action.group()) {
                Some((_, entries)) => entries.push(entry),
                None => groups.push((action.group(), Rc::new(VecModel::from(vec![entry])))),
            }
        }
        Self {
            app,
            state,
            groups,
            recording: RefCell::default(),
            clash: Cell::default(),
            wait: Timer::default(),
        }
    }

    pub(super) fn wire(self: &Rc<Self>, shortcuts: &Shortcuts<'_>) {
        shortcuts.set_any_changed(any_changed(&self.state.shortcuts.picked()));

        let page = Rc::clone(self);
        shortcuts.on_entries(move |group| page.entries(core_group(group)));
        let page = Rc::clone(self);
        shortcuts.on_group_matches(move |group, query| page.matches(core_group(group), &query));

        let page = Rc::clone(self);
        shortcuts.on_record(move |action| {
            if let Some(action) = core_action(action) {
                page.record(action);
            }
        });
        let page = Rc::clone(self);
        shortcuts.on_remove(move |action, index| {
            if let Some(action) = core_action(action) {
                page.remove(action, index);
            }
        });
        let page = Rc::clone(self);
        shortcuts.on_reset(move |action| {
            if let Some(action) = core_action(action) {
                page.edit(|keymap| keymap.reset(action));
            }
        });
        let page = Rc::clone(self);
        shortcuts.on_reset_all(move || page.edit(Keymap::reset_all));
        let page = Rc::clone(self);
        shortcuts.on_move_here(move || {
            if let Some(Clash { action, shortcut }) = page.clash.get() {
                page.edit(|keymap| keymap.assign(action, shortcut));
            }
        });
        let page = Rc::clone(self);
        shortcuts.on_cancel_edit(move || page.close_edit());
    }

    fn entries(&self, group: ShortcutGroup) -> ModelRc<ShortcutEntry> {
        self.groups
            .iter()
            .find(|(known, _)| *known == group)
            .map_or_default(|(_, entries)| ModelRc::from(Rc::clone(entries)))
    }

    fn matches(&self, group: ShortcutGroup, query: &str) -> bool {
        let Some(ui) = self.app.upgrade() else { return false };
        let text = ui.global::<ShortcutText>();
        let needle = fold_needle(query);
        ShortcutAction::ALL
            .into_iter()
            .filter(|action| action.group() == group)
            .any(|action| needle.contains(&text.invoke_action_name(slint_action(action))))
    }

    pub(super) fn is_recording(&self) -> bool {
        self.recording.borrow().is_some()
    }

    fn record(&self, action: ShortcutAction) {
        self.close_edit();
        self.recording.replace(Some(Recording { action, recorder: Recorder::default() }));
        self.show(ShortcutEdit {
            stage: ShortcutEditStage::Listening,
            action: slint_action(action),
            ..ShortcutEdit::default()
        });
        // A search box holding the keyboard would show its cursor through the recording, and take
        // the keys after it.
        if let Some(ui) = self.app.upgrade() {
            let shortcuts = ui.global::<Shortcuts>();
            shortcuts.set_regrab_tick(shortcuts.get_regrab_tick().wrapping_add(1));
        }
    }

    /// Takes a press while a shortcut is recorded. A repeat is the first key still held.
    pub(super) fn hear(self: &Rc<Self>, event: &KeyEvent) {
        let Some(press) = press_of(event).filter(|_| !event.repeat) else { return };
        let Some((action, heard)) = self
            .recording
            .borrow_mut()
            .as_mut()
            .map(|recording| (recording.action, recording.recorder.hear(press)))
        else {
            return;
        };
        self.wait.stop();
        match heard {
            Heard::Cancelled => self.close_edit(),
            Heard::Refused(press) => {
                self.show_keys(ShortcutEditStage::Refused, action, press.into());
            }
            Heard::First(press) => {
                self.show_keys(ShortcutEditStage::Heard, action, press.into());
                self.start_waiting();
            }
            Heard::Complete(shortcut) => self.settle(action, shortcut),
        }
    }

    fn start_waiting(self: &Rc<Self>) {
        let page = Rc::downgrade(self);
        self.wait.start(TimerMode::SingleShot, SEQUENCE_WAIT, move || {
            if let Some(page) = page.upgrade() {
                page.finish_recording();
            }
        });
    }

    /// Ends a recording with what it has heard, answering whether there was one.
    pub(super) fn finish_recording(&self) -> bool {
        let Some(Recording { action, recorder }) = self.recording.take() else { return false };
        match recorder.finish() {
            Some(shortcut) => self.settle(action, shortcut),
            None => self.close_edit(),
        }
        true
    }

    /// Gives `action` what was recorded, or asks first where another action has it.
    fn settle(&self, action: ShortcutAction, shortcut: Sequence) {
        self.close_edit();
        let owner = self.state.shortcuts.picked().action_for(shortcut);
        match owner {
            Some(owner) if owner == action => {}
            Some(owner) => {
                self.clash.set(Some(Clash { action, shortcut }));
                self.show(ShortcutEdit {
                    stage: ShortcutEditStage::Taken,
                    action: slint_action(action),
                    keys: slint_keys(shortcut),
                    owner: slint_action(owner),
                });
            }
            None => self.edit(|keymap| keymap.assign(action, shortcut)),
        }
    }

    fn remove(&self, action: ShortcutAction, index: i32) {
        self.edit(|keymap| {
            let shortcuts = keymap.shortcuts_of(action);
            let shortcut = usize::try_from(index).ok().and_then(|index| shortcuts.get(index));
            if let Some(shortcut) = shortcut {
                keymap.remove(*shortcut);
            }
        });
    }

    fn edit(&self, edit: impl FnOnce(&mut Keymap)) {
        self.close_edit();
        edit(&mut self.state.shortcuts.picked());
        self.repaint();

        let shadow = Arc::clone(&self.state.shortcuts);
        self.state.persist_blocking("persist shortcuts", move |paths| {
            shadow.apply_latest(
                |keymap| keymap.changes().clone(),
                |changes| library::settings::set_shortcuts(paths, &changes),
            )
        });
    }

    fn repaint(&self) {
        let keymap = self.state.shortcuts.picked().clone();
        for (_, entries) in &self.groups {
            for (row, shown) in entries.iter().enumerate() {
                if let Some(action) = core_action(shown.action) {
                    entries.set_row_data(row, entry(&keymap, action));
                }
            }
        }
        if let Some(ui) = self.app.upgrade() {
            ui.global::<Shortcuts>().set_any_changed(any_changed(&keymap));
        }
    }

    /// Drops the recording or the clash, whichever is up.
    fn close_edit(&self) {
        self.wait.stop();
        self.recording.take();
        self.clash.set(None);
        self.show(ShortcutEdit::default());
    }

    fn show_keys(&self, stage: ShortcutEditStage, action: ShortcutAction, keys: Sequence) {
        self.show(ShortcutEdit {
            stage,
            action: slint_action(action),
            keys: slint_keys(keys),
            ..ShortcutEdit::default()
        });
    }

    fn show(&self, edit: ShortcutEdit) {
        if let Some(ui) = self.app.upgrade() {
            ui.global::<Shortcuts>().set_edit(edit);
        }
    }
}

fn entry(keymap: &Keymap, action: ShortcutAction) -> ShortcutEntry {
    let shortcuts: Vec<_> = keymap.shortcuts_of(action).into_iter().map(slint_keys).collect();
    let delayed = keymap.delayed_key(action);
    ShortcutEntry {
        action: slint_action(action),
        shortcuts: ModelRc::new(VecModel::from(shortcuts)),
        changed: keymap.is_changed(action),
        has_delayed: delayed.is_some(),
        delayed_key: delayed.map_or_default(|delayed| slint_press(delayed.press)),
        delayed_action: delayed.map_or_default(|delayed| slint_action(delayed.action)),
    }
}

fn any_changed(keymap: &Keymap) -> bool {
    ShortcutAction::ALL.into_iter().any(|action| keymap.is_changed(action))
}
