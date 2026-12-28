use super::*;

fn event(text: impl Into<SharedString>) -> KeyEvent {
    let mut event = KeyEvent::default();
    event.text = text.into();
    event
}

fn held_with_n(hold: impl FnOnce(&mut KeyboardModifiers)) -> KeyEvent {
    let mut event = event('n');
    hold(&mut event.modifiers);
    event
}

/// The arrows sit right below F1 in Slint's range, so an F key counted from the wrong end turns one
/// into the other.
#[test]
fn a_named_key_is_heard_by_its_name() {
    let keys =
        [SlintKey::Return, SlintKey::Space, SlintKey::RightArrow, SlintKey::F1, SlintKey::F24];

    let heard = keys.map(|key| press_of(&event(key)).map(Press::key));

    assert_eq!(
        heard,
        [Key::Enter, Key::Space, Key::Right, Key::Function(1), Key::Function(24)].map(Some)
    );
}

/// A Shift arrives as a key event of its own, ahead of the letter it is held for. Counted as a press
/// it would end the wait for a second key.
#[test]
fn what_names_no_key_is_no_press() {
    let events = [
        event(""),
        event("ab"),
        event('\u{a0}'),
        event(SlintKey::Shift),
        event(SlintKey::Control),
        event(SlintKey::Backtab),
        event('\u{f7fb}'),
        event('\u{f7ff}'),
    ];

    let heard = events.each_ref().map(press_of);

    assert_eq!(heard, [None; 8]);
}

#[test]
fn each_modifier_is_heard_as_itself() {
    let events = [
        held_with_n(|held| held.control = true),
        held_with_n(|held| held.alt = true),
        held_with_n(|held| held.shift = true),
        held_with_n(|held| held.meta = true),
        held_with_n(|_| {}),
    ];

    let heard = events.each_ref().map(|event| press_of(event).map(Press::modifiers));

    assert_eq!(
        heard,
        [Modifiers::CONTROL, Modifiers::ALT, Modifiers::SHIFT, Modifiers::META, Modifiers::NONE]
            .map(Some)
    );
}

/// The compiler holds `slint_action` to an arm for each action, and not to a different answer in
/// each: two sharing one would show, and run, only the first.
#[test]
fn every_action_crosses_to_slint_and_back() {
    let crossed = ShortcutAction::ALL.map(|action| core_action(slint_action(action)));

    assert_eq!(crossed, ShortcutAction::ALL.map(Some));
}
