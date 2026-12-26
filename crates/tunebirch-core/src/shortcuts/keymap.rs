//! Which action each shortcut runs.

use super::action::ShortcutAction;
use super::press::Press;
use super::sequence::Sequence;

pub struct Keymap {
    bindings: Vec<(Sequence, ShortcutAction)>,
}

impl Keymap {
    pub fn action_for(&self, sequence: Sequence) -> Option<ShortcutAction> {
        self.bindings.iter().find(|(bound, _)| *bound == sequence).map(|(_, action)| *action)
    }

    /// Whether some shortcut takes `press` first and a second one after it.
    pub fn opens_a_pair(&self, press: Press) -> bool {
        self.bindings.iter().any(|(bound, _)| bound.is_opened_by(press))
    }
}

impl Default for Keymap {
    fn default() -> Self {
        let bindings = ShortcutAction::ALL
            .into_iter()
            .flat_map(|action| {
                action.default_shortcuts().into_iter().map(move |shortcut| (shortcut, action))
            })
            .collect();
        Self { bindings }
    }
}
