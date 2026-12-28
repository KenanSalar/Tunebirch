use super::*;
use tunebirch_core::shortcuts::press::{Key, Modifiers, Press};
use tunebirch_ui::ShortcutKeys;

fn keys_shown(rows: &ModelRc<ShortcutEntry>, action: ShortcutAction) -> Vec<ShortcutKeys> {
    rows.iter()
        .filter(|entry| entry.action == slint_action(action))
        .flat_map(|entry| entry.shortcuts.iter().collect::<Vec<_>>())
        .collect()
}

/// The page and the `?` list go on reading the models they were handed, so an edit written anywhere
/// else shows on neither until the page is opened again.
#[test]
fn a_moved_shortcut_shows_on_both_rows_already_handed_out() {
    let n = Press::new(Key::Char('n'), Modifiers::NONE);
    let m = Press::new(Key::Char('m'), Modifiers::NONE);
    let control_right = Press::new(Key::Right, Modifiers::CONTROL);
    let mut keymap = Keymap::default();
    let rows = ShortcutRows::new(&keymap);
    let playback = rows.in_group(ShortcutGroup::Playback);
    let volume = rows.in_group(ShortcutGroup::Volume);
    keymap.assign(ShortcutAction::Mute, n.into());

    rows.update(&keymap);

    assert_eq!(
        (keys_shown(&playback, ShortcutAction::Next), keys_shown(&volume, ShortcutAction::Mute)),
        (vec![slint_keys(control_right.into())], vec![slint_keys(m.into()), slint_keys(n.into())])
    );
}
