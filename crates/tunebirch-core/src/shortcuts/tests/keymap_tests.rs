use super::*;
use crate::shortcuts::press::{Key, Modifiers};

use ShortcutAction::{Favorite, Mute, Next, Shuffle};

fn typed(character: char) -> Press {
    Press::new(Key::Char(character), Modifiers::NONE)
}

fn single(character: char) -> Sequence {
    typed(character).into()
}

fn control_right() -> Sequence {
    Press::new(Key::Right, Modifiers::CONTROL).into()
}

#[test]
fn a_changed_action_has_its_own_list_and_nothing_else() {
    let keymap = Keymap::new(Changes::from([(Next, vec![single('j')]), (Mute, vec![])]));

    assert_eq!(keymap.shortcuts_of(Next), [single('j')]);
    assert_eq!(keymap.shortcuts_of(Mute), [] as [Sequence; 0]);
    assert_eq!(keymap.action_for(single('n')), None, "Next's default went with the change");
    assert_eq!(keymap.action_for(single('s')), Some(Shuffle), "an unchanged action keeps its own");
}

/// A later version can give an action a default the user already has elsewhere. The user's stays.
#[test]
fn a_default_another_action_was_given_is_dropped() {
    let keymap = Keymap::new(Changes::from([(Mute, vec![single('n')])]));

    assert_eq!(keymap.action_for(single('n')), Some(Mute));
    assert_eq!(keymap.shortcuts_of(Next), [control_right()]);
    assert!(keymap.is_changed(Next), "it lost a key, so its row offers the way back");
}

/// Only a file edited by hand lists one twice.
#[test]
fn a_shortcut_listed_twice_stays_with_the_first_action_that_has_it() {
    let keymap = Keymap::new(Changes::from([
        (Next, vec![single('j'), single('j')]),
        (Mute, vec![single('j'), single('k')]),
    ]));

    assert_eq!(keymap.shortcuts_of(Next), [single('j')]);
    assert_eq!(keymap.shortcuts_of(Mute), [single('k')]);
}

#[test]
fn assigning_a_shortcut_moves_it_from_the_action_that_had_it() {
    let mut keymap = Keymap::default();

    keymap.assign(Mute, single('n'));

    assert_eq!(keymap.shortcuts_of(Mute), [single('m'), single('n')]);
    assert_eq!(keymap.shortcuts_of(Next), [control_right()]);
}

/// Both rows of a move are changes, so the key goes back only when asked for.
#[test]
fn removing_a_moved_shortcut_does_not_hand_it_back() {
    let mut keymap = Keymap::default();
    keymap.assign(Mute, single('n'));

    keymap.remove(single('n'));

    assert_eq!(keymap.action_for(single('n')), None);
}

/// Reset promises an action the keys it came with, wherever they have gone since.
#[test]
fn a_reset_takes_the_defaults_back_from_whichever_action_has_them() {
    let mut keymap = Keymap::default();
    keymap.assign(Mute, single('n'));

    keymap.reset(Next);

    assert_eq!(keymap.shortcuts_of(Next), [control_right(), single('n')]);
    assert_eq!(keymap.shortcuts_of(Mute), [single('m')]);
}

/// What is saved is only what differs, so a later version's defaults still reach this action.
#[test]
fn an_action_given_its_defaults_back_is_no_change() {
    let mut keymap = Keymap::default();
    keymap.remove(single('n'));
    let changed = keymap.is_changed(Next);

    keymap.assign(Next, single('n'));

    assert_eq!((changed, keymap.is_changed(Next)), (true, false));
    assert_eq!(*keymap.changes(), Changes::new());
}

/// The page says on both rows that `C` waits, naming the action it runs alone. A pair whose first
/// key runs nothing alone holds nothing back.
#[test]
fn a_key_is_delayed_only_where_it_runs_alone_and_opens_a_pair() {
    let keymap = Keymap::new(Changes::from([
        (Mute, vec![single('c')]),
        (Favorite, vec![Sequence::pair(typed('c'), typed('c'))]),
        (Shuffle, vec![Sequence::pair(typed('x'), typed('x'))]),
    ]));
    let c_waits = Some(DelayedKey { press: typed('c'), action: Mute });

    let delayed = [Mute, Favorite, Shuffle, Next].map(|action| keymap.delayed_key(action));

    assert_eq!(delayed, [c_waits, c_waits, None, None]);
}
