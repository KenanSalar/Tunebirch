use super::*;
use crate::shortcuts::keymap::Changes;
use crate::shortcuts::press::{Key, Modifiers};

fn typed(character: char) -> Press {
    Press::new(Key::Char(character), Modifiers::NONE)
}

/// `C` mutes and opens `C C`, `X` only opens `X X`, and `N` is Next's by default.
fn keymap() -> Keymap {
    Keymap::new(Changes::from([
        (ShortcutAction::Mute, vec![typed('c').into()]),
        (ShortcutAction::Favorite, vec![Sequence::pair(typed('c'), typed('c'))]),
        (ShortcutAction::Shuffle, vec![Sequence::pair(typed('x'), typed('x'))]),
    ]))
}

fn waiting_on(first: char, keymap: &Keymap) -> Resolver {
    let mut resolver = Resolver::default();
    resolver.press(keymap, typed(first));
    resolver
}

#[test]
fn a_press_that_opens_a_pair_waits_even_where_it_runs_alone() {
    let mut resolver = Resolver::default();

    let resolved = resolver.press(&keymap(), typed('c'));

    assert_eq!((resolved, resolver.is_waiting()), (Resolved::Waiting, true));
}

#[test]
fn a_press_that_opens_nothing_is_answered_at_once() {
    let mut resolver = Resolver::default();

    let resolved = [typed('n'), typed('y')].map(|press| resolver.press(&keymap(), press));

    assert_eq!(resolved, [Resolved::Run(ShortcutAction::Next), Resolved::Unbound]);
    assert!(!resolver.is_waiting());
}

#[test]
fn the_second_press_of_a_pair_runs_the_pair_and_ends_the_wait() {
    let keymap = keymap();
    let mut resolver = waiting_on('c', &keymap);

    let followed = resolver.follow(&keymap, typed('c'));

    assert_eq!(followed, Followed::Completed(ShortcutAction::Favorite));
    assert!(!resolver.is_waiting());
}

/// The first key was held back, so what it runs alone is still owed.
#[test]
fn a_second_press_that_makes_no_pair_hands_back_what_the_first_runs_alone() {
    let keymap = keymap();

    let followed = ['c', 'x'].map(|first| waiting_on(first, &keymap).follow(&keymap, typed('n')));

    assert_eq!(followed, [Followed::Apart(Some(ShortcutAction::Mute)), Followed::Apart(None)]);
}

#[test]
fn a_wait_that_runs_out_answers_what_the_first_press_runs_alone_and_only_once() {
    let keymap = keymap();
    let mut resolver = waiting_on('c', &keymap);

    let expired = [resolver.expire(&keymap), resolver.expire(&keymap)];

    assert_eq!(expired, [Some(ShortcutAction::Mute), None]);
}

/// A mouse press ends the wait: the user has turned to something else, and a key from before it
/// would run its action a second later.
#[test]
fn a_cancelled_wait_forgets_its_press() {
    let keymap = keymap();
    let mut resolver = waiting_on('c', &keymap);

    resolver.cancel();

    assert!(!resolver.is_waiting());
    assert_eq!(resolver.follow(&keymap, typed('c')), Followed::Apart(None));
}
