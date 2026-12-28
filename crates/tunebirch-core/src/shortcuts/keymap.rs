//! Which action each shortcut runs: the defaults, under the user's changes.

use std::collections::BTreeMap;

use super::action::ShortcutAction;
use super::press::Press;
use super::sequence::Sequence;

/// Every shortcut of each action the user changed. One with none has an empty list.
pub type Changes = BTreeMap<ShortcutAction, Vec<Sequence>>;

/// A key that runs `action` alone and opens a pair too, so `action` waits for the second press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelayedKey {
    pub press: Press,
    pub action: ShortcutAction,
}

/// A shortcut belongs to one action at most, a change taking it from any default.
#[derive(Clone)]
pub struct Keymap {
    changes: Changes,
    /// What `changes` comes to, rebuilt by every edit.
    bindings: Vec<(Sequence, ShortcutAction)>,
}

impl Keymap {
    /// A shortcut `changes` lists twice stays with the first action that has it.
    pub fn new(mut changes: Changes) -> Self {
        let mut taken: Vec<Sequence> = Vec::new();
        for shortcuts in changes.values_mut() {
            shortcuts.retain(|shortcut| {
                let is_free = !taken.contains(shortcut);
                if is_free {
                    taken.push(*shortcut);
                }
                is_free
            });
        }
        Self { bindings: bind(&changes), changes }
    }

    pub fn changes(&self) -> &Changes {
        &self.changes
    }

    pub fn action_for(&self, shortcut: Sequence) -> Option<ShortcutAction> {
        self.bindings.iter().find(|(bound, _)| *bound == shortcut).map(|(_, action)| *action)
    }

    pub fn shortcuts_of(&self, action: ShortcutAction) -> Vec<Sequence> {
        self.bindings
            .iter()
            .filter(|(_, owner)| *owner == action)
            .map(|(shortcut, _)| *shortcut)
            .collect()
    }

    /// Whether some shortcut takes `press` first and a second one after it.
    pub fn opens_a_pair(&self, press: Press) -> bool {
        self.bindings.iter().any(|(bound, _)| bound.is_opened_by(press))
    }

    /// The first key of `action`'s that has to wait, whether it is the action's alone or opens a
    /// pair of its.
    pub fn delayed_key(&self, action: ShortcutAction) -> Option<DelayedKey> {
        self.shortcuts_of(action).into_iter().map(Sequence::first).find_map(|press| {
            let alone = self.action_for(press.into())?;
            self.opens_a_pair(press).then_some(DelayedKey { press, action: alone })
        })
    }

    pub fn is_changed(&self, action: ShortcutAction) -> bool {
        !same_shortcuts(&self.shortcuts_of(action), &action.default_shortcuts())
    }

    /// Gives `action` the shortcut, taking it from whichever action has it.
    pub fn assign(&mut self, action: ShortcutAction, shortcut: Sequence) {
        if self.action_for(shortcut) == Some(action) {
            return;
        }
        self.remove(shortcut);
        let mut shortcuts = self.shortcuts_of(action);
        shortcuts.push(shortcut);
        self.change(action, shortcuts);
    }

    pub fn remove(&mut self, shortcut: Sequence) {
        let Some(owner) = self.action_for(shortcut) else { return };
        let mut shortcuts = self.shortcuts_of(owner);
        shortcuts.retain(|held| *held != shortcut);
        self.change(owner, shortcuts);
    }

    /// Gives `action` its default shortcuts back, from whichever actions have them.
    pub fn reset(&mut self, action: ShortcutAction) {
        for shortcut in action.default_shortcuts() {
            self.remove(shortcut);
        }
        self.changes.remove(&action);
        self.bindings = bind(&self.changes);
    }

    pub fn reset_all(&mut self) {
        *self = Self::default();
    }

    /// An action back on its defaults is no change, so it follows them if a later version moves them.
    fn change(&mut self, action: ShortcutAction, shortcuts: Vec<Sequence>) {
        if same_shortcuts(&shortcuts, &action.default_shortcuts()) {
            self.changes.remove(&action);
        } else {
            self.changes.insert(action, shortcuts);
        }
        self.bindings = bind(&self.changes);
    }
}

impl Default for Keymap {
    fn default() -> Self {
        Self::new(Changes::new())
    }
}

fn bind(changes: &Changes) -> Vec<(Sequence, ShortcutAction)> {
    let changed: Vec<(Sequence, ShortcutAction)> = changes
        .iter()
        .flat_map(|(action, shortcuts)| shortcuts.iter().map(|shortcut| (*shortcut, *action)))
        .collect();
    let defaults: Vec<(Sequence, ShortcutAction)> = ShortcutAction::ALL
        .into_iter()
        .filter(|action| !changes.contains_key(action))
        .flat_map(|action| {
            action.default_shortcuts().into_iter().map(move |shortcut| (shortcut, action))
        })
        .filter(|(shortcut, _)| !changed.iter().any(|(taken, _)| taken == shortcut))
        .collect();
    [changed, defaults].concat()
}

fn same_shortcuts(held: &[Sequence], defaults: &[Sequence]) -> bool {
    held.len() == defaults.len() && held.iter().all(|shortcut| defaults.contains(shortcut))
}

#[cfg(test)]
#[path = "tests/keymap_tests.rs"]
mod tests;
