use super::*;

/// Windows opens the window menu on Alt+Space whether or not a shortcut ran, Shift making no
/// difference. Refusing more than that would take Space from Play and Ctrl+Space from picking.
#[test]
fn only_alt_space_with_or_without_shift_is_fixed_on_windows() {
    let presses = [
        Modifiers::NONE,
        Modifiers::SHIFT,
        Modifiers::CONTROL,
        Modifiers::META,
        Modifiers::ALT,
        Modifiers::ALT.with(Modifiers::SHIFT),
        Modifiers::CONTROL.with(Modifiers::ALT),
    ]
    .map(|held| Press::new(Key::Space, held));

    let fixed: Vec<Press> = presses.into_iter().filter(|press| press.is_fixed()).collect();

    assert_eq!(
        fixed,
        [
            Press::new(Key::Space, Modifiers::ALT),
            Press::new(Key::Space, Modifiers::ALT.with(Modifiers::SHIFT)),
        ]
    );
}
