//! What an action owes the `.slint` tree. It is declared in Rust and named, worded and carried out
//! over there, and one that misses a part builds, runs and says nothing.

use std::collections::BTreeSet;

use tunebirch_core::shortcuts::action::ShortcutAction;
use tunebirch_testkit::{block_after, code_tokens};

const SHORTCUTS: &str = include_str!("../../../../../tunebirch-ui/ui/globals/shortcuts.slint");
const ACTIONS: &str = include_str!("../../../../../tunebirch-ui/ui/globals/shortcut-actions.slint");
const WORDS: &str = include_str!("../../../../../tunebirch-ui/ui/globals/shortcut-text.slint");
const PAGE: &str =
    include_str!("../../../../../tunebirch-ui/ui/views/settings/pages/keyboard-page.slint");
const LIST: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/dialog/shortcuts-body.slint");

fn declared_by(slint_enum: &str) -> BTreeSet<String> {
    let code = code_tokens(SHORTCUTS);
    block_after(&code, &format!("export enum {slint_enum} "))
        .split(',')
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Every action by the name both sides spell, each its own way.
fn actions() -> BTreeSet<String> {
    ShortcutAction::ALL.into_iter().map(|action| action.key().replace('_', "-")).collect()
}

/// An action the compiler has seen everywhere else and `ALL` leaves out has no key, no row on the
/// Keyboard page and no way to be given either.
#[test]
fn every_action_slint_declares_is_one_the_keymap_knows() {
    let mut declared = declared_by("ShortcutAction");
    assert!(declared.remove("none"), "`none` is what a button running no action shows");

    assert_eq!(declared, actions());
}

#[test]
fn every_action_has_a_name_to_list_it_by() {
    let code = code_tokens(WORDS);
    let names = block_after(&code, "function action-name(");

    let nameless: Vec<String> = actions()
        .into_iter()
        .filter(|action| !names.contains(&format!("(action == ShortcutAction.{action})")))
        .collect();

    assert_eq!(nameless, [] as [String; 0]);
}

/// An action with no arm is still listed, with a key that does nothing.
#[test]
fn every_action_does_something() {
    let code = code_tokens(ACTIONS);

    let idle: Vec<String> = actions()
        .into_iter()
        .filter(|action| {
            [")", " &&"]
                .iter()
                .all(|end| !code.contains(&format!("(action == ShortcutAction.{action}{end}")))
        })
        .collect();

    assert_eq!(idle, [] as [String; 0]);
}

/// Each list mounts its groups by hand, so a group one of them leaves out hides its actions there.
#[test]
fn every_group_is_on_the_keyboard_page_and_in_the_shortcut_list() {
    let groups = declared_by("ShortcutGroup");
    let mounted_in = |sheet: &str| -> BTreeSet<String> {
        let code = code_tokens(sheet);
        groups
            .iter()
            .filter(|group| code.contains(&format!("group: ShortcutGroup.{group};")))
            .cloned()
            .collect()
    };

    assert_ne!(groups, BTreeSet::new(), "no `ShortcutGroup` found: the walk is broken");
    assert_eq!(mounted_in(PAGE), groups, "on the Keyboard page");
    assert_eq!(mounted_in(LIST), groups, "in the shortcut list");
}
