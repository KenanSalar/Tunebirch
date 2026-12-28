use super::*;

/// What the winit filter notes ahead of Slint, from an event no test can build: winit keeps a field
/// of its `KeyEvent` to itself.
fn noted(typed: char, position: KeyCode) {
    NOTED.set(Some(NotedKey { typed, plain: typed, position: PhysicalKey::Code(position) }));
}

fn counts_on(typed: char, position: KeyCode) -> char {
    noted(typed, position);
    counts_as(typed, false)
}

/// On a Russian or a Greek layout nothing types an `n`, so no letter shortcut would work.
#[test]
fn a_letter_of_another_script_counts_as_the_us_letter_on_its_key() {
    let counted = [
        counts_on('т', KeyCode::KeyN),
        counts_on('ν', KeyCode::KeyN),
        counts_on('й', KeyCode::KeyQ),
        counts_on('\u{250}', KeyCode::KeyA),
    ];

    assert_eq!(counted, ['n', 'n', 'q', 'a']);
}

/// A German Y and Z, a French A and a Turkish ı sit where a US keyboard has another letter, and each
/// user presses what the key says.
#[test]
fn a_latin_letter_counts_as_itself_whichever_key_types_it() {
    let counted = [
        counts_on('z', KeyCode::KeyY),
        counts_on('a', KeyCode::KeyQ),
        counts_on('ı', KeyCode::KeyI),
        counts_on('\u{24f}', KeyCode::KeyA),
    ];

    assert_eq!(counted, ['z', 'a', 'ı', '\u{24f}']);
}

/// Russian has more letters than a US keyboard has letter keys, and a Greek Q types a semicolon.
#[test]
fn what_stands_on_no_us_letter_or_is_no_letter_counts_as_itself() {
    let counted = [counts_on('х', KeyCode::BracketLeft), counts_on(';', KeyCode::KeyQ)];

    assert_eq!(counted, ['х', ';']);
}

/// A key sent from inside the app passes no filter, so the note at hand is the last real key's.
#[test]
fn a_note_counts_only_for_the_character_it_was_taken_from() {
    noted('т', KeyCode::KeyN);
    let beside_another = counts_as('ф', false);
    NOTED.set(None);
    let with_none = counts_as('т', false);

    assert_eq!((beside_another, with_none), ('ф', 'т'));
}

/// Only a Mac's Option types a character of its own. Here, taking the plain one would turn Alt+?
/// into Alt+/.
#[cfg(target_os = "linux")]
#[test]
fn alt_leaves_the_character_typed_on_linux() {
    NOTED.set(Some(NotedKey {
        typed: '?',
        plain: '/',
        position: PhysicalKey::Code(KeyCode::Slash),
    }));

    assert_eq!(counts_as('?', true), '?');
}
