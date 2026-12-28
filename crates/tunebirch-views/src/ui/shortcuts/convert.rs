//! Slint's key events, enums and structs as `tunebirch_core::shortcuts`' types, and back.

use slint::SharedString;
use slint::language::{KeyEvent, KeyboardModifiers};
use slint::platform::Key as SlintKey;

use super::letter;
use tunebirch_core::shortcuts::action::{ShortcutAction, ShortcutGroup};
use tunebirch_core::shortcuts::press::{Key, Modifiers, Press};
use tunebirch_core::shortcuts::sequence::Sequence;
use tunebirch_ui::{
    KeyName, KeyPress, ShortcutAction as SlintAction, ShortcutGroup as SlintGroup, ShortcutKeys,
};

/// Where Slint spells the arrow, function and navigation keys.
const PRIVATE_KEYS: std::ops::RangeInclusive<char> = '\u{F700}'..='\u{F7FF}';

const NAMED_KEYS: [(SlintKey, Key, KeyName); 16] = [
    (SlintKey::Space, Key::Space, KeyName::Space),
    (SlintKey::Return, Key::Enter, KeyName::Enter),
    (SlintKey::Tab, Key::Tab, KeyName::Tab),
    (SlintKey::Escape, Key::Escape, KeyName::Escape),
    (SlintKey::Backspace, Key::Backspace, KeyName::Backspace),
    (SlintKey::Delete, Key::Delete, KeyName::Delete),
    (SlintKey::Insert, Key::Insert, KeyName::Insert),
    (SlintKey::Home, Key::Home, KeyName::Home),
    (SlintKey::End, Key::End, KeyName::End),
    (SlintKey::PageUp, Key::PageUp, KeyName::PageUp),
    (SlintKey::PageDown, Key::PageDown, KeyName::PageDown),
    (SlintKey::UpArrow, Key::Up, KeyName::Up),
    (SlintKey::DownArrow, Key::Down, KeyName::Down),
    (SlintKey::LeftArrow, Key::Left, KeyName::Left),
    (SlintKey::RightArrow, Key::Right, KeyName::Right),
    (SlintKey::Menu, Key::Menu, KeyName::Menu),
];

/// `None` for a modifier on its own and for a key no shortcut can name.
pub(super) fn press_of(event: &KeyEvent) -> Option<Press> {
    let mut characters = event.text.chars();
    let typed = characters.next().filter(|_| characters.next().is_none())?;
    let key = named_key(typed).or_else(|| typed_key(typed, event.modifiers.alt))?;
    Some(Press::new(key, held(event.modifiers)))
}

fn named_key(typed: char) -> Option<Key> {
    let first_function_key = char::from(SlintKey::F1);
    if (first_function_key..=char::from(SlintKey::F24)).contains(&typed) {
        let number = u32::from(typed) - u32::from(first_function_key) + 1;
        return u8::try_from(number).ok().map(Key::Function);
    }
    NAMED_KEYS
        .iter()
        .find(|(slint_key, ..)| char::from(*slint_key) == typed)
        .map(|(_, key, _)| *key)
}

fn typed_key(typed: char, alt_held: bool) -> Option<Key> {
    // Slint spells the modifiers as control characters.
    let types_nothing =
        typed.is_control() || typed.is_whitespace() || PRIVATE_KEYS.contains(&typed);
    (!types_nothing).then(|| Key::Char(letter::counts_as(typed, alt_held)))
}

fn held(modifiers: KeyboardModifiers) -> Modifiers {
    [
        (modifiers.control, Modifiers::CONTROL),
        (modifiers.alt, Modifiers::ALT),
        (modifiers.shift, Modifiers::SHIFT),
        (modifiers.meta, Modifiers::META),
    ]
    .into_iter()
    .filter(|(is_held, _)| *is_held)
    .fold(Modifiers::NONE, |all, (_, modifier)| all.with(modifier))
}

pub(super) fn slint_keys(shortcut: Sequence) -> ShortcutKeys {
    ShortcutKeys {
        first: slint_press(shortcut.first()),
        second: shortcut.second().map_or_default(slint_press),
        is_pair: shortcut.second().is_some(),
    }
}

pub(super) fn slint_press(press: Press) -> KeyPress {
    let named = NAMED_KEYS.iter().find(|(_, key, _)| *key == press.key()).map(|(.., name)| *name);
    let character = match named {
        Some(_) => SharedString::default(),
        None => slint::format!("{}", press.key()),
    };
    let modifiers = press.modifiers();
    KeyPress {
        control: modifiers.contains(Modifiers::CONTROL),
        alt: modifiers.contains(Modifiers::ALT),
        shift: modifiers.contains(Modifiers::SHIFT),
        meta: modifiers.contains(Modifiers::META),
        name: named.unwrap_or(KeyName::Character),
        character,
    }
}

pub(super) fn core_group(group: SlintGroup) -> ShortcutGroup {
    match group {
        SlintGroup::Playback => ShortcutGroup::Playback,
        SlintGroup::Seeking => ShortcutGroup::Seeking,
        SlintGroup::Volume => ShortcutGroup::Volume,
        SlintGroup::Lists => ShortcutGroup::Lists,
        SlintGroup::Navigation => ShortcutGroup::Navigation,
    }
}

pub(super) fn core_action(action: SlintAction) -> Option<ShortcutAction> {
    ShortcutAction::ALL.into_iter().find(|known| slint_action(*known) == action)
}

pub(super) fn slint_action(action: ShortcutAction) -> SlintAction {
    match action {
        ShortcutAction::PlayPause => SlintAction::PlayPause,
        ShortcutAction::Previous => SlintAction::Previous,
        ShortcutAction::Next => SlintAction::Next,
        ShortcutAction::SeekBack => SlintAction::SeekBack,
        ShortcutAction::SeekForward => SlintAction::SeekForward,
        ShortcutAction::SeekBackFar => SlintAction::SeekBackFar,
        ShortcutAction::SeekForwardFar => SlintAction::SeekForwardFar,
        ShortcutAction::SeekTo0 => SlintAction::SeekTo0,
        ShortcutAction::SeekTo10 => SlintAction::SeekTo10,
        ShortcutAction::SeekTo20 => SlintAction::SeekTo20,
        ShortcutAction::SeekTo30 => SlintAction::SeekTo30,
        ShortcutAction::SeekTo40 => SlintAction::SeekTo40,
        ShortcutAction::SeekTo50 => SlintAction::SeekTo50,
        ShortcutAction::SeekTo60 => SlintAction::SeekTo60,
        ShortcutAction::SeekTo70 => SlintAction::SeekTo70,
        ShortcutAction::SeekTo80 => SlintAction::SeekTo80,
        ShortcutAction::SeekTo90 => SlintAction::SeekTo90,
        ShortcutAction::VolumeUp => SlintAction::VolumeUp,
        ShortcutAction::VolumeDown => SlintAction::VolumeDown,
        ShortcutAction::VolumeUpFine => SlintAction::VolumeUpFine,
        ShortcutAction::VolumeDownFine => SlintAction::VolumeDownFine,
        ShortcutAction::Mute => SlintAction::Mute,
        ShortcutAction::Favorite => SlintAction::Favorite,
        ShortcutAction::Shuffle => SlintAction::Shuffle,
        ShortcutAction::Repeat => SlintAction::Repeat,
        ShortcutAction::Pick => SlintAction::Pick,
        ShortcutAction::SelectAll => SlintAction::SelectAll,
        ShortcutAction::Remove => SlintAction::Remove,
        ShortcutAction::Undo => SlintAction::Undo,
        ShortcutAction::Queue => SlintAction::Queue,
        ShortcutAction::NowPlaying => SlintAction::NowPlaying,
        ShortcutAction::Back => SlintAction::Back,
        ShortcutAction::Forward => SlintAction::Forward,
        ShortcutAction::Search => SlintAction::Search,
        ShortcutAction::Settings => SlintAction::Settings,
        ShortcutAction::NewPlaylist => SlintAction::NewPlaylist,
        ShortcutAction::Sidebar => SlintAction::Sidebar,
        ShortcutAction::Maximize => SlintAction::Maximize,
        ShortcutAction::ShortcutList => SlintAction::ShortcutList,
    }
}

#[cfg(test)]
#[path = "tests/convert_tests.rs"]
mod tests;
