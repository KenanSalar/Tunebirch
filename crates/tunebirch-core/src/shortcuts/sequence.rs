//! What one shortcut is made of.

use super::press::Press;

/// One press, or two in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sequence {
    first: Press,
    second: Option<Press>,
}

impl Sequence {
    pub fn pair(first: Press, second: Press) -> Self {
        Self { first, second: Some(second) }
    }

    /// Whether `press` opens this one and leaves it waiting for a second.
    pub fn is_opened_by(self, press: Press) -> bool {
        self.second.is_some() && self.first == press
    }
}

impl From<Press> for Sequence {
    fn from(press: Press) -> Self {
        Self { first: press, second: None }
    }
}
