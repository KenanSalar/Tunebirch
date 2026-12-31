use slint::winit_030::winit::keyboard::KeyCode;

use super::*;

const HELD: PhysicalKey = PhysicalKey::Code(KeyCode::KeyS);
const ANOTHER: PhysicalKey = PhysicalKey::Code(KeyCode::KeyN);

/// Which key is down is set by hand, the event [`note`] reads it from being one no test can build:
/// winit keeps a field of its `KeyEvent` to itself.
#[test]
fn a_key_acts_once_and_only_when_let_go_before_its_hold_is_up() {
    type Meanwhile = fn(&Hold);
    let once = [Some(ShortcutAction::Shuffle), None];
    let rows: [(&str, Meanwhile, [Option<ShortcutAction>; 2]); 5] = [
        ("still down", |_| {}, [None, None]),
        ("let go", |_| DOWN.set(None), once),
        ("another key pressed over it", |_| DOWN.set(Some(ANOTHER)), once),
        (
            "held, then let go",
            |hold| {
                hold.finish();
                DOWN.set(None);
            },
            [None, None],
        ),
        ("a click or a lost window focus", Hold::cancel, [None, None]),
    ];
    for (what, meanwhile, expected) in rows {
        let hold = Hold::default();
        DOWN.set(Some(HELD));
        hold.start(
            Pressed { key: HELD, action: ShortcutAction::Shuffle },
            Duration::from_millis(500),
            || {},
        );

        meanwhile(&hold);

        assert_eq!([hold.let_go(), hold.let_go()], expected, "{what}");
    }
}
