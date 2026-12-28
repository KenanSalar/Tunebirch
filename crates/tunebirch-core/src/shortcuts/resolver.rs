//! Turns presses into actions, holding back one that may be the first of two.

use std::time::Duration;

use super::action::ShortcutAction;
use super::keymap::Keymap;
use super::press::Press;
use super::sequence::Sequence;

/// How long a press that opens a pair waits for its second before it counts alone.
pub const SEQUENCE_WAIT: Duration = Duration::from_secs(1);

/// What a press comes to with nothing waiting ahead of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolved {
    Unbound,
    Run(ShortcutAction),
    /// It opens a pair, and is held until the wait ends.
    Waiting,
}

/// What the press after a waiting one comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Followed {
    Completed(ShortcutAction),
    /// The two make no pair. The waiting one counts alone, with the action it has if any, and the
    /// new one is still to be resolved.
    Apart(Option<ShortcutAction>),
}

#[derive(Default)]
pub struct Resolver {
    waiting: Option<Press>,
}

impl Resolver {
    pub fn is_waiting(&self) -> bool {
        self.waiting.is_some()
    }

    pub fn press(&mut self, keymap: &Keymap, press: Press) -> Resolved {
        if keymap.opens_a_pair(press) {
            self.waiting = Some(press);
            return Resolved::Waiting;
        }
        keymap.action_for(press.into()).map_or(Resolved::Unbound, Resolved::Run)
    }

    /// Ends the wait with the press that came after it.
    pub fn follow(&mut self, keymap: &Keymap, press: Press) -> Followed {
        let Some(first) = self.waiting.take() else {
            return Followed::Apart(None);
        };
        keymap
            .action_for(Sequence::pair(first, press))
            .map_or_else(|| Followed::Apart(keymap.action_for(first.into())), Followed::Completed)
    }

    /// Ends the wait with no second press, answering what the first one runs alone.
    pub fn expire(&mut self, keymap: &Keymap) -> Option<ShortcutAction> {
        self.waiting.take().and_then(|first| keymap.action_for(first.into()))
    }

    /// Ends the wait and forgets the press.
    pub fn cancel(&mut self) {
        self.waiting = None;
    }
}

#[cfg(test)]
#[path = "tests/resolver_tests.rs"]
mod tests;
