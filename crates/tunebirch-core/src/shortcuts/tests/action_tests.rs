use super::*;

fn every_default() -> Vec<(ShortcutAction, Sequence)> {
    ShortcutAction::ALL
        .into_iter()
        .flat_map(|action| {
            action.default_shortcuts().into_iter().map(move |shortcut| (action, shortcut))
        })
        .collect()
}

/// A key runs the first action that has it, so the second would show a key that does nothing.
#[test]
fn no_two_actions_share_a_default_key() {
    let defaults = every_default();

    let shared: Vec<(ShortcutAction, String)> = defaults
        .iter()
        .filter(|(_, shortcut)| defaults.iter().filter(|(_, other)| other == shortcut).count() > 1)
        .map(|(action, shortcut)| (*action, shortcut.to_string()))
        .collect();

    assert_eq!(shared, [] as [(ShortcutAction, String); 0]);
}

/// Adding a key to an action saves its defaults beside the new one, so a default that doesn't read
/// back, a fixed key's included, is gone at the next launch.
#[test]
fn every_default_survives_being_stored() {
    let lost: Vec<(ShortcutAction, String)> = every_default()
        .into_iter()
        .filter(|(_, shortcut)| Sequence::parse(&shortcut.to_string()) != Some(*shortcut))
        .map(|(action, shortcut)| (action, shortcut.to_string()))
        .collect();

    assert_eq!(lost, [] as [(ShortcutAction, String); 0]);
}

/// Two actions stored under one name would each read the other's keys.
#[test]
fn every_action_is_found_by_the_name_it_is_stored_under() {
    let found = ShortcutAction::ALL.map(|action| ShortcutAction::from_key(action.key()));

    assert_eq!(found, ShortcutAction::ALL.map(Some));
}
