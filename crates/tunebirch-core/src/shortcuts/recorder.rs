//! Turns presses into a new shortcut rather than an action.

use super::press::{Key, Press};
use super::sequence::Sequence;

/// What a press comes to while a shortcut is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    Cancelled,
    /// No shortcut can have it. The recording starts over.
    Refused(Press),
    /// The whole shortcut, unless a second press follows within `SEQUENCE_WAIT`.
    First(Press),
    Complete(Sequence),
}

#[derive(Default)]
pub struct Recorder {
    first: Option<Press>,
}

impl Recorder {
    pub fn hear(&mut self, press: Press) -> Heard {
        if press.key() == Key::Escape {
            return Heard::Cancelled;
        }
        let first = self.first.take();
        if press.is_fixed() {
            return Heard::Refused(press);
        }
        if let Some(first) = first {
            return Heard::Complete(Sequence::pair(first, press));
        }
        self.first = Some(press);
        Heard::First(press)
    }

    /// What it has with no more presses to come.
    pub fn finish(self) -> Option<Sequence> {
        self.first.map(Sequence::from)
    }
}

#[cfg(test)]
#[path = "tests/recorder_tests.rs"]
mod tests;
