//! One key and the modifiers held with it, in the form presses are compared in.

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

    pub fn key(self) -> Key {
        self.key
    }

    pub fn modifiers(self) -> Modifiers {
        self.modifiers
    }
}
