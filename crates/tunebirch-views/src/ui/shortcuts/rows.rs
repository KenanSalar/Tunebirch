//! Every action with the keys it has now, in a model per group that an edit updates in place.

use std::rc::Rc;

use slint::{Model, ModelExt, ModelRc, VecModel};

use super::convert::{core_action, slint_action, slint_keys, slint_press};
use tunebirch_core::shortcuts::action::{ShortcutAction, ShortcutGroup};
use tunebirch_core::shortcuts::keymap::Keymap;
use tunebirch_ui::ShortcutEntry;

pub(super) struct ShortcutRows {
    /// Each group's model is handed out whole, a page mounted again reading the same rows.
    groups: Vec<(ShortcutGroup, Rc<VecModel<ShortcutEntry>>)>,
}

impl ShortcutRows {
    pub(super) fn new(keymap: &Keymap) -> Self {
        let mut groups: Vec<(ShortcutGroup, Rc<VecModel<ShortcutEntry>>)> = Vec::new();
        for action in ShortcutAction::ALL {
            let entry = entry(keymap, action);
            match groups.iter().find(|(group, _)| *group == action.group()) {
                Some((_, entries)) => entries.push(entry),
                None => groups.push((action.group(), Rc::new(VecModel::from(vec![entry])))),
            }
        }
        Self { groups }
    }

    pub(super) fn in_group(&self, group: ShortcutGroup) -> ModelRc<ShortcutEntry> {
        self.model(group).map_or_default(|entries| ModelRc::from(Rc::clone(entries)))
    }

    /// Tracks the row, so a binding that asks is evaluated again once the action's keys change.
    pub(super) fn of(&self, action: ShortcutAction) -> Option<ShortcutEntry> {
        let entries = self.model(action.group())?;
        let row = entries.iter().position(|entry| entry.action == slint_action(action))?;
        entries.row_data_tracked(row)
    }

    pub(super) fn update(&self, keymap: &Keymap) {
        for (_, entries) in &self.groups {
            for (row, shown) in entries.iter().enumerate() {
                if let Some(action) = core_action(shown.action) {
                    entries.set_row_data(row, entry(keymap, action));
                }
            }
        }
    }

    fn model(&self, group: ShortcutGroup) -> Option<&Rc<VecModel<ShortcutEntry>>> {
        self.groups.iter().find(|(known, _)| *known == group).map(|(_, entries)| entries)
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

#[cfg(test)]
#[path = "tests/rows_tests.rs"]
mod tests;
