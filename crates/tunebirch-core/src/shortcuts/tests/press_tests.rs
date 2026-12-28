use super::*;

fn bare(key: Key) -> Press {
    Press::new(key, Modifiers::NONE)
}

fn typed(character: char) -> Press {
    bare(Key::Char(character))
}

fn shifted(key: Key) -> Press {
    Press::new(key, Modifiers::SHIFT)
}

/// Caps Lock types the capital with no Shift held, and İ is what it types on a Turkish i key.
#[test]
fn caps_lock_leaves_a_letter_the_same_press() {
    assert_eq!(typed('M'), typed('m'));
    assert_eq!(typed('Я'), typed('я'));
    assert_eq!(typed('İ'), typed('i'));
}

/// A French layout holds Shift for a digit and a German one for `?`, so counting it would tie those
/// shortcuts to one layout.
#[test]
fn shift_counts_with_a_letter_or_a_named_key_and_not_with_a_symbol() {
    assert_eq!(shifted(Key::Char('?')), typed('?'));
    assert_eq!(shifted(Key::Char('1')), typed('1'));

    assert_ne!(shifted(Key::Char('N')), typed('n'));
    assert_ne!(shifted(Key::Left), bare(Key::Left));
}

/// `settings.json` holds these, so a name that changes drops every shortcut saved under it. A trip
/// there and back can't see that, both halves changing together.
#[test]
fn a_press_is_written_and_read_by_its_settings_json_text() {
    let every_modifier =
        Modifiers::CONTROL.with(Modifiers::ALT).with(Modifiers::SHIFT).with(Modifiers::META);
    let rows = [
        (Press::new(Key::Char('n'), every_modifier), "Ctrl+Alt+Shift+Meta+N"),
        (Press::new(Key::Char('+'), Modifiers::CONTROL), "Ctrl++"),
        (typed('+'), "+"),
        (typed('?'), "?"),
        (typed('ñ'), "Ñ"),
        // Capitals that are two letters, or another letter's.
        (typed('ß'), "ß"),
        (typed('ı'), "ı"),
        (bare(Key::Space), "Space"),
        (bare(Key::Enter), "Enter"),
        (bare(Key::Tab), "Tab"),
        (bare(Key::Escape), "Esc"),
        (bare(Key::Backspace), "Backspace"),
        (bare(Key::Delete), "Delete"),
        (bare(Key::Insert), "Insert"),
        (bare(Key::Home), "Home"),
        (bare(Key::End), "End"),
        (bare(Key::PageUp), "PageUp"),
        (bare(Key::PageDown), "PageDown"),
        (bare(Key::Up), "Up"),
        (bare(Key::Down), "Down"),
        (bare(Key::Left), "Left"),
        (bare(Key::Right), "Right"),
        (bare(Key::Menu), "Menu"),
        (bare(Key::Function(1)), "F1"),
        (bare(Key::Function(24)), "F24"),
    ];

    for (press, text) in rows {
        assert_eq!(
            (press.to_string().as_str(), Press::parse(text)),
            (text, Some(press)),
            "(written, read) for {text}"
        );
    }
}

/// The file is one people edit by hand.
#[test]
fn a_press_reads_in_any_case_and_modifier_order() {
    let control_shift_n = Press::new(Key::Char('n'), Modifiers::CONTROL.with(Modifiers::SHIFT));

    assert_eq!(Press::parse("shift+CTRL+n"), Some(control_shift_n));
    assert_eq!(Press::parse("pageup"), Some(bare(Key::PageUp)));
    assert_eq!(Press::parse("f11"), Some(bare(Key::Function(11))));
}

#[test]
fn text_naming_no_key_is_no_press() {
    let texts =
        ["", " ", "\t", "Ctrl", "Ctrl+", "Ctrl+Shift", "Hyper+N", "+N", "Nope", "F0", "F25"];

    let read: Vec<&str> = texts.into_iter().filter(|text| Press::parse(text).is_some()).collect();

    assert_eq!(read, [] as [&str; 0]);
}

/// Given to an action, Tab would stop moving the keyboard and Esc would never run it, the window
/// answering it first. A key refused without need is lost to the user.
#[test]
fn esc_tab_both_ways_and_a_plain_enter_are_fixed() {
    let control = Modifiers::CONTROL;
    let fixed = [
        bare(Key::Escape),
        Press::new(Key::Escape, control),
        bare(Key::Tab),
        shifted(Key::Tab),
        bare(Key::Enter),
    ];
    let free = [
        Press::new(Key::Tab, control),
        Press::new(Key::Tab, control.with(Modifiers::SHIFT)),
        shifted(Key::Enter),
        Press::new(Key::Enter, control),
        bare(Key::Space),
        typed('n'),
    ];

    let kept: Vec<Press> =
        [&fixed[..], &free[..]].concat().into_iter().filter(|press| press.is_fixed()).collect();

    assert_eq!(kept, fixed);
}

/// A desktop that wants it takes it before the window hears it, so one that arrives is free.
#[cfg(target_os = "linux")]
#[test]
fn alt_space_is_free_on_linux() {
    let alt_space = Press::new(Key::Space, Modifiers::ALT);

    assert!(!alt_space.is_fixed());
}

/// Windows opens the window menu on Alt+Space whether or not a shortcut ran, Shift making no
/// difference. Refusing more than that would take Space from Play and Ctrl+Space from picking.
#[cfg(target_os = "windows")]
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
