//! One key and the modifiers held with it, in the form presses are compared in and, as `Ctrl+N`, the
//! form `settings.json` keeps them in.

use std::fmt::{self, Display};

const LAST_FUNCTION_KEY: u8 = 24;

const KEY_NAMES: [(Key, &str); 16] = [
    (Key::Space, "Space"),
    (Key::Enter, "Enter"),
    (Key::Tab, "Tab"),
    (Key::Escape, "Esc"),
    (Key::Backspace, "Backspace"),
    (Key::Delete, "Delete"),
    (Key::Insert, "Insert"),
    (Key::Home, "Home"),
    (Key::End, "End"),
    (Key::PageUp, "PageUp"),
    (Key::PageDown, "PageDown"),
    (Key::Up, "Up"),
    (Key::Down, "Down"),
    (Key::Left, "Left"),
    (Key::Right, "Right"),
    (Key::Menu, "Menu"),
];

/// In the order they are written.
const MODIFIER_NAMES: [(Modifiers, &str); 4] = [
    (Modifiers::CONTROL, "Ctrl"),
    (Modifiers::ALT, "Alt"),
    (Modifiers::SHIFT, "Shift"),
    (Modifiers::META, "Meta"),
];

/// A key by what it types, or by name where it types nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Space,
    Enter,
    Tab,
    Escape,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    Menu,
    Function(u8),
}

impl Key {
    fn parse(text: &str) -> Option<Self> {
        let mut characters = text.chars();
        let first = characters.next()?;
        if characters.next().is_none() {
            let types_something = !first.is_whitespace() && !first.is_control();
            return types_something.then_some(Self::Char(first));
        }
        KEY_NAMES
            .iter()
            .map(|(key, _)| *key)
            .chain((1..=LAST_FUNCTION_KEY).map(Self::Function))
            .find(|key| key.to_string().eq_ignore_ascii_case(text))
    }
}

impl Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Char(character) => write!(f, "{}", capital(*character)),
            Self::Function(number) => write!(f, "F{number}"),
            named => {
                let name = KEY_NAMES.iter().find(|(key, _)| key == named).map(|(_, name)| *name);
                f.write_str(name.unwrap_or_default())
            }
        }
    }
}

/// `letter` as its key shows it, or as it is where the capital is two letters (`ß`) or another
/// letter's (`ı`), which would read back as something else.
fn capital(letter: char) -> char {
    let mut upper = letter.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(capital), None) if capital.to_lowercase().eq([letter]) => capital,
        _ => letter,
    }
}

/// A set of modifiers, named as Slint names them: on macOS `CONTROL` is Cmd and `META` is Ctrl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const NONE: Self = Self(0);
    pub const CONTROL: Self = Self(1);
    pub const ALT: Self = Self(1 << 1);
    pub const SHIFT: Self = Self(1 << 2);
    pub const META: Self = Self(1 << 3);

    #[must_use]
    pub fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[must_use]
    fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    fn named(text: &str) -> Option<Self> {
        MODIFIER_NAMES
            .iter()
            .find(|(_, name)| name.eq_ignore_ascii_case(text))
            .map(|(modifier, _)| *modifier)
    }
}

/// A key press, equal to another wherever the two should run the same shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Press {
    key: Key,
    modifiers: Modifiers,
}

impl Press {
    /// Takes Caps Lock out of a letter, and Shift out of a digit or a symbol: which of those need
    /// Shift depends on the layout, and the character typed already says it was held.
    pub fn new(key: Key, modifiers: Modifiers) -> Self {
        let Key::Char(typed) = key else {
            return Self { key, modifiers };
        };
        if !typed.is_alphabetic() {
            return Self { key, modifiers: modifiers.without(Modifiers::SHIFT) };
        }
        // `İ` lowers to an `i` and a combining dot, and the `i` is the key.
        let letter = typed.to_lowercase().next().unwrap_or(typed);
        Self { key: Key::Char(letter), modifiers }
    }

    /// Reads what its [`Display`] writes, in any case and with the modifiers in any order.
    pub fn parse(text: &str) -> Option<Self> {
        let mut modifiers = Modifiers::NONE;
        let mut rest = text;
        // Something has to be left after the `+`, or it is the key itself.
        while let Some((name, after)) = rest.split_once('+')
            && !after.is_empty()
            && let Some(modifier) = Modifiers::named(name)
        {
            modifiers = modifiers.with(modifier);
            rest = after;
        }
        Key::parse(rest).map(|key| Self::new(key, modifiers))
    }

    pub fn key(self) -> Key {
        self.key
    }

    pub fn modifiers(self) -> Modifiers {
        self.modifiers
    }

    /// Whether the window answers it itself, so no shortcut can have it: Esc whatever is held with
    /// it, Tab both ways and a plain Enter. On Windows Alt+Space too, which opens the window menu
    /// whether or not a shortcut ran.
    pub fn is_fixed(self) -> bool {
        let besides_shift = self.modifiers.without(Modifiers::SHIFT);
        match self.key {
            Key::Escape => true,
            Key::Tab => besides_shift == Modifiers::NONE,
            Key::Enter => self.modifiers == Modifiers::NONE,
            Key::Space => cfg!(target_os = "windows") && besides_shift == Modifiers::ALT,
            _ => false,
        }
    }
}

impl Display for Press {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (modifier, name) in MODIFIER_NAMES {
            if self.modifiers.contains(modifier) {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

#[cfg(all(test, target_os = "windows"))]
#[path = "tests/press_tests.rs"]
mod tests;
