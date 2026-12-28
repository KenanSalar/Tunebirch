//! What one shortcut is made of.

use std::fmt::{self, Display};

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

    /// Reads what its [`Display`] writes, `None` too for one holding a key no shortcut can have.
    pub fn parse(text: &str) -> Option<Self> {
        let mut presses = text.split(' ').map(Press::parse);
        let first = presses.next()??;
        let second = match presses.next() {
            Some(second) => Some(second?),
            None => None,
        };
        let is_whole = presses.next().is_none();
        let is_free = !first.is_fixed() && !second.is_some_and(Press::is_fixed);
        (is_whole && is_free).then_some(Self { first, second })
    }

    pub fn first(self) -> Press {
        self.first
    }

    pub fn second(self) -> Option<Press> {
        self.second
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

impl Display for Sequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.first)?;
        match self.second {
            Some(second) => write!(f, " {second}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "tests/sequence_tests.rs"]
mod tests;
