use super::*;

/// `settings.json` holds this text, so a form that stops reading back drops the user's shortcut.
#[test]
fn one_press_or_two_read_back_as_written() {
    let texts = ["N", "Ctrl+Shift+N", "C C", "Ctrl+K Ctrl+S", "Space Space"];

    let read_back = texts.map(|text| Sequence::parse(text).map(|shortcut| shortcut.to_string()));

    assert_eq!(read_back, texts.map(|text| Some(text.to_owned())));
}

#[test]
fn text_that_is_not_one_or_two_presses_is_no_shortcut() {
    let texts = ["", "C C C", "C  C", " C", "C ", "C Nope"];

    let read: Vec<&str> =
        texts.into_iter().filter(|text| Sequence::parse(text).is_some()).collect();

    assert_eq!(read, [] as [&str; 0]);
}

/// The Keyboard page refuses these, so only a file edited by hand can ask for one.
#[test]
fn a_key_the_window_answers_is_refused_as_either_press() {
    let texts = ["Esc", "Enter", "Shift+Tab", "Tab C", "C Enter"];

    let read: Vec<&str> =
        texts.into_iter().filter(|text| Sequence::parse(text).is_some()).collect();

    assert_eq!(read, [] as [&str; 0]);
}
