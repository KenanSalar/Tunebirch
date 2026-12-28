//! What the user's shortcuts go through in `settings.json`, a file a newer build or a hand edit can
//! leave this one unable to read in places. Every way to get that wrong is silent: the keys are gone
//! at the next launch.

use serde_json::{Value, json};
use tempfile::TempDir;

use super::set_shortcuts;
use crate::services::settings::read_settings;
use crate::state::fixtures::{seeded_root, seeded_root_with};
use tunebirch_core::config::Paths;
use tunebirch_core::error::AppError;
use tunebirch_core::shortcuts::action::ShortcutAction;
use tunebirch_core::shortcuts::keymap::Changes;
use tunebirch_core::shortcuts::press::{Key, Modifiers, Press};
use tunebirch_core::shortcuts::sequence::Sequence;

fn typed(character: char) -> Press {
    Press::new(Key::Char(character), Modifiers::NONE)
}

fn json_err(e: serde_json::Error) -> AppError {
    AppError::validation("json error", e)
}

fn root_holding(shortcuts: Value) -> Result<(TempDir, Paths), AppError> {
    let stored = serde_json::from_value(shortcuts).map_err(json_err)?;
    seeded_root_with(|settings| settings.shortcuts = stored)
}

/// The file's own text, since the type drops what it can't read on the way out.
fn on_disk(paths: &Paths) -> Result<Value, AppError> {
    let file = std::fs::read_to_string(&paths.settings_path)?;
    let mut settings: Value = serde_json::from_str(&file).map_err(json_err)?;
    Ok(settings["shortcuts"].take())
}

#[test]
fn saved_shortcuts_read_back_as_they_were_given() -> Result<(), AppError> {
    let (_tmp, paths) = seeded_root()?;
    let changes = Changes::from([
        (ShortcutAction::Next, vec![typed('j').into(), Sequence::pair(typed('c'), typed('c'))]),
        (ShortcutAction::Mute, vec![]),
    ]);

    set_shortcuts(&paths, &changes)?;

    assert_eq!(read_settings(&paths)?.shortcuts.read(), changes);
    Ok(())
}

/// A number where a list belongs, and a key and an action this build doesn't know. Read as one typed
/// map, the number alone would reset every shortcut the user has.
#[test]
fn what_cannot_be_read_costs_the_shortcuts_beside_it_nothing() -> Result<(), AppError> {
    let (_tmp, paths) = root_holding(json!({
        "next": 5,
        "previous": ["Ctrl+Nope", 7, "J"],
        "fly": ["F9"],
        "mute": [],
    }))?;

    let changes = read_settings(&paths)?.shortcuts.read();

    assert_eq!(
        changes,
        Changes::from([
            (ShortcutAction::Previous, vec![typed('j').into()]),
            (ShortcutAction::Mute, vec![]),
        ])
    );
    Ok(())
}

/// Going back to the newer build that wrote them has to find them.
#[test]
fn a_save_leaves_what_it_cannot_read_in_the_file() -> Result<(), AppError> {
    let (_tmp, paths) = root_holding(json!({
        "next": 5,
        "previous": ["Ctrl+Nope", 7, "J"],
        "fly": ["F9"],
    }))?;
    let changes = Changes::from([
        (ShortcutAction::Previous, vec![typed('j').into()]),
        (ShortcutAction::Shuffle, vec![typed('k').into()]),
    ]);

    set_shortcuts(&paths, &changes)?;

    assert_eq!(
        on_disk(&paths)?,
        json!({
            "next": 5,
            "previous": ["Ctrl+Nope", 7, "J"],
            "fly": ["F9"],
            "shuffle": ["K"],
        })
    );
    Ok(())
}

/// Left in the file, the keys of an action that was reset would come back at the next launch.
#[test]
fn a_save_rewrites_what_changed_and_drops_what_is_back_on_its_defaults() -> Result<(), AppError> {
    let (_tmp, paths) = root_holding(json!({ "next": ["J"], "mute": ["K"] }))?;
    let changes = Changes::from([(ShortcutAction::Mute, vec![typed('x').into()])]);

    set_shortcuts(&paths, &changes)?;

    assert_eq!(on_disk(&paths)?, json!({ "mute": ["X"] }));
    Ok(())
}
