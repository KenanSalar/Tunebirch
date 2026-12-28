//! The letter a press counts as where the character typed isn't it. Slint passes on the character
//! alone, so the winit filter notes the key behind it, ahead of Slint's dispatch.

use std::cell::Cell;

use slint::winit_030::winit::event::KeyEvent;
use slint::winit_030::winit::keyboard::{Key, KeyCode, PhysicalKey};
use slint::winit_030::winit::platform::modifier_supplement::KeyEventExtModifierSupplement;

/// The end of Latin Extended-B. Past it are the other scripts, and Latin letters few layouts have.
const LAST_LATIN: char = '\u{24F}';

/// On macOS, Option types a character of its own, `µ` on the M key.
const OPTION_TYPES: bool = cfg!(target_os = "macos");

#[derive(Clone, Copy)]
struct NotedKey {
    typed: char,
    /// What it types with no modifier held.
    plain: char,
    position: PhysicalKey,
}

thread_local! {
    static NOTED: Cell<Option<NotedKey>> = const { Cell::new(None) };
}

pub(in crate::ui) fn note(event: &KeyEvent) {
    NOTED.set(noted_key(event));
}

fn noted_key(event: &KeyEvent) -> Option<NotedKey> {
    let plain = character(&event.key_without_modifiers())?;
    // Where Ctrl+Alt types nothing on Windows, Slint falls back to the plain character.
    let typed = character(&event.logical_key).unwrap_or(plain);
    Some(NotedKey { typed, plain, position: event.physical_key })
}

fn character(key: &Key) -> Option<char> {
    let Key::Character(text) = key else { return None };
    let mut characters = text.chars();
    characters.next().filter(|_| characters.next().is_none())
}

/// What `typed` counts as in a shortcut: a letter of another script as the US letter on its key, and
/// what Option typed as the letter under it. Itself where the key noted typed something else, as
/// for a press that never went through the filter.
pub(super) fn counts_as(typed: char, alt_held: bool) -> char {
    let Some(noted) = NOTED.get().filter(|noted| noted.typed == typed) else {
        return typed;
    };
    let letter = if alt_held && OPTION_TYPES { noted.plain } else { typed };
    us_letter(letter, noted.position).unwrap_or(letter)
}

/// The US letter at `position` for a `letter` past [`LAST_LATIN`], `None` up to it, where a layout
/// keeps each letter where its user expects it.
fn us_letter(letter: char, position: PhysicalKey) -> Option<char> {
    if letter <= LAST_LATIN || !letter.is_alphabetic() {
        return None;
    }
    let PhysicalKey::Code(code) = position else { return None };
    let us = match code {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        _ => return None,
    };
    Some(us)
}

#[cfg(test)]
#[path = "tests/letter_tests.rs"]
mod tests;
