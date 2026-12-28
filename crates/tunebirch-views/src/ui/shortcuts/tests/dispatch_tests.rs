use super::*;

fn waiting_for_the_field(presses: impl IntoIterator<Item = Press>) -> Vec<String> {
    presses
        .into_iter()
        .filter(|press| !runs_over_a_field(*press))
        .map(|press| press.to_string())
        .collect()
}

/// Search focuses its field as it opens, and a field takes an arrow for its cursor whatever is held
/// with it, so a Back that waited its turn wouldn't leave the page.
#[cfg(target_os = "linux")]
#[test]
fn back_and_forward_run_over_a_focused_field_on_linux() {
    use tunebirch_core::shortcuts::sequence::Sequence;

    let defaults = [ShortcutAction::Back, ShortcutAction::Forward]
        .into_iter()
        .flat_map(ShortcutAction::default_shortcuts)
        .map(Sequence::first);

    assert_eq!(waiting_for_the_field(defaults), [] as [String; 0]);
}

/// Run ahead of the field, each of these would be a letter that can't be typed or an edit that
/// can't be made.
#[test]
fn a_press_without_alt_waits_for_the_field() {
    let presses = [
        Press::new(Key::Char('n'), Modifiers::NONE),
        Press::new(Key::Char('n'), Modifiers::SHIFT),
        Press::new(Key::Char('a'), Modifiers::CONTROL),
        Press::new(Key::Left, Modifiers::CONTROL.with(Modifiers::SHIFT)),
    ];

    assert_eq!(waiting_for_the_field(presses), ["N", "Shift+N", "Ctrl+A", "Ctrl+Shift+Left"]);
}
