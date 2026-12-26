//! `settings.json`'s `shortcuts`: every key of each action the user changed, under the action's
//! name. An action with none has an empty list.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use tunebirch_core::shortcuts::action::ShortcutAction;
use tunebirch_core::shortcuts::keymap::Changes;
use tunebirch_core::shortcuts::sequence::Sequence;

/// Kept as raw JSON, so what this build can't read, a newer build's or a slip of the hand, costs
/// the entries beside it nothing and stays in the file until a save rewrites its own entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StoredShortcuts(BTreeMap<String, Value>);

impl StoredShortcuts {
    /// What the file changes, less what it can't mean, which is logged.
    pub fn read(&self) -> Changes {
        self.0
            .iter()
            .filter_map(|(name, keys)| {
                let Some(action) = ShortcutAction::from_key(name) else {
                    log::warn!("settings: no action is named {name}, so its shortcuts are skipped");
                    return None;
                };
                let Some(keys) = keys.as_array() else {
                    log::warn!(
                        "settings: {name}'s shortcuts are no list, so it keeps its defaults"
                    );
                    return None;
                };
                for unreadable in keys.iter().filter(|key| shortcut(key).is_none()) {
                    log::warn!("settings: {unreadable} is no shortcut {name} can have, skipped");
                }
                Some((action, readable(keys)))
            })
            .collect()
    }

    /// Takes over `changes`, leaving alone every entry that already says the same.
    pub fn write(&mut self, changes: &Changes) {
        for action in ShortcutAction::ALL {
            let stored =
                self.0.get(action.key()).and_then(Value::as_array).map(|keys| readable(keys));
            match changes.get(&action) {
                wanted if wanted == stored.as_ref() => {}
                Some(shortcuts) => {
                    let keys = shortcuts.iter().map(|shortcut| Value::from(shortcut.to_string()));
                    self.0.insert(action.key().to_owned(), keys.collect());
                }
                None => {
                    self.0.remove(action.key());
                }
            }
        }
    }
}

fn readable(keys: &[Value]) -> Vec<Sequence> {
    keys.iter().filter_map(shortcut).collect()
}

fn shortcut(key: &Value) -> Option<Sequence> {
    key.as_str().and_then(Sequence::parse)
}
