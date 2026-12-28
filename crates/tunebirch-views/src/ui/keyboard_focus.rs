//! Keeps the keyboard with something that hears it. Slint delivers a key to the focused item and to
//! what is around it, so once that item is destroyed no key arrives anywhere, a shortcut included.

use slint::platform::{Key, WindowEvent, WindowEventDispatchResult};
use slint::{ComponentHandle, SharedString, Weak, Window};

use tunebirch_core::error::describe;
use tunebirch_ui::{AppWindow, KeyboardAim, KeyboardFocus};

pub fn install(app: &AppWindow) {
    let focus = app.global::<KeyboardFocus>();
    let weak = app.as_weak();
    focus.on_step_forward(move || step(&weak, Key::Tab));
    let weak = app.as_weak();
    focus.on_step_back(move || step(&weak, Key::Backtab));
    let weak = app.as_weak();
    focus.on_ask_list(move |key| weak.upgrade().is_some_and(|ui| press(ui.window(), key)));
    let weak = app.as_weak();
    focus.on_build_due(move || {
        if let Some(ui) = weak.upgrade() {
            // Slint builds what is due ahead of any key, and this one does nothing.
            press(ui.window(), ui.global::<KeyboardFocus>().get_check_key());
        }
    });
}

/// Moves the keyboard as Tab does. Called from a key handler, which Slint skips for a key sent
/// while it runs, so nothing may count on it hearing this one.
fn step(app: &Weak<AppWindow>, key: Key) {
    if let Some(ui) = app.upgrade() {
        press(ui.window(), key.into());
    }
}

/// Puts a lost keyboard back, ahead of the key Slint is about to deliver.
pub(super) fn ensure_holder(ui: &AppWindow) {
    let focus = ui.global::<KeyboardFocus>();
    if press(ui.window(), focus.get_check_key()) {
        return;
    }
    // From nothing, a Tab starts at the open popup, or at the window where there is none.
    focus.set_aim(KeyboardAim::Holder);
    press(ui.window(), Key::Tab.into());
    focus.set_aim(KeyboardAim::Stops);
    // With Ctrl, Alt or Meta held that Tab moves nothing.
    if !press(ui.window(), focus.get_check_key()) {
        ui.invoke_take_keyboard();
    }
}

/// Hides the ring and takes the keyboard off a control, giving the arrows and Space back to the
/// player. It runs ahead of Slint's dispatch, so a field the press lands on still gets the keyboard.
pub(super) fn on_pointer_press(ui: &AppWindow) {
    let focus = ui.global::<KeyboardFocus>();
    focus.set_ring_shown(false);
    if focus.get_on_control() {
        press(ui.window(), focus.get_let_go_key());
    }
}

/// Answers whether anything took the key.
fn press(window: &Window, text: SharedString) -> bool {
    match window.dispatch_event_with_result(WindowEvent::KeyPressed { text }) {
        Ok(result) => matches!(result, WindowEventDispatchResult::Accepted),
        Err(e) => {
            log::warn!("keyboard focus: send a key: {}", describe(&e));
            false
        }
    }
}
