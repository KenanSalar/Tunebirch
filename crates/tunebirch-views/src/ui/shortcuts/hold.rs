//! A key that does one thing let go and another held. Slint hands a release to whatever has the
//! keyboard by then, so the winit filter notes each key, ahead of Slint's dispatch.

use std::cell::Cell;
use std::time::Duration;

use slint::winit_030::winit::event::{ElementState, KeyEvent};
use slint::winit_030::winit::keyboard::PhysicalKey;
use slint::{Timer, TimerMode};

use tunebirch_core::shortcuts::action::ShortcutAction;

thread_local! {
    /// The key pressed last, until it is let go.
    static DOWN: Cell<Option<PhysicalKey>> = const { Cell::new(None) };
}

/// A press takes the place of the key before it, which counts as letting that one go.
pub(in crate::ui) fn note(event: &KeyEvent) {
    match event.state {
        ElementState::Pressed if event.repeat => {}
        ElementState::Pressed => DOWN.set(Some(event.physical_key)),
        ElementState::Released if is_down(event.physical_key) => DOWN.set(None),
        ElementState::Released => {}
    }
}

/// The key still down. A press sent past the filter has none, and no release to wait for.
pub(super) fn key_down() -> Option<PhysicalKey> {
    DOWN.get()
}

pub(super) fn is_down(key: PhysicalKey) -> bool {
    DOWN.get() == Some(key)
}

#[derive(Clone, Copy)]
pub(super) struct Pressed {
    pub(super) key: PhysicalKey,
    pub(super) action: ShortcutAction,
}

/// The wait that tells a key let go from one held.
#[derive(Default)]
pub(super) struct Hold {
    pressed: Cell<Option<Pressed>>,
    timer: Timer,
}

impl Hold {
    /// Runs `held` after `delay`, unless the wait ends first.
    pub(super) fn start(&self, pressed: Pressed, delay: Duration, held: impl FnMut() + 'static) {
        self.pressed.set(Some(pressed));
        self.timer.start(TimerMode::SingleShot, delay, held);
    }

    /// Ends the wait of a key that is no longer down, handing over its action.
    pub(super) fn let_go(&self) -> Option<ShortcutAction> {
        let pressed = self.pressed.get().filter(|pressed| !is_down(pressed.key))?;
        self.finish();
        Some(pressed.action)
    }

    pub(super) fn finish(&self) {
        self.timer.stop();
        self.pressed.set(None);
    }

    /// Ends the wait and forgets the key, whose release may go to another window.
    pub(super) fn cancel(&self) {
        self.finish();
        DOWN.set(None);
    }
}

#[cfg(test)]
#[path = "tests/hold_tests.rs"]
mod tests;
