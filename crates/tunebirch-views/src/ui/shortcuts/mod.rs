//! The keyboard's way from Slint to `tunebirch_core::shortcuts` and back: `ShortcutScope` hands every
//! press here, and what it comes to runs through `ShortcutActions` in
//! `globals/shortcut-actions.slint`, or, while the Keyboard page records one, becomes a shortcut.

mod convert;
mod dispatch;
pub(super) mod hold;
pub(super) mod letter;
mod page;
mod rows;

use std::rc::Rc;

use slint::ComponentHandle;

use dispatch::Dispatcher;
use page::KeyboardPage;
use tunebirch_app::state::AppState;
use tunebirch_ui::{AppWindow, Shortcuts};

pub fn install(app: &AppWindow, state: &AppState) {
    let dispatcher = Rc::new(Dispatcher::new(app.as_weak(), state.clone()));
    let page = Rc::new(KeyboardPage::new(app.as_weak(), state.clone()));
    let shortcuts = app.global::<Shortcuts>();
    page.wire(&shortcuts);

    let capturing = Rc::clone(&dispatcher);
    let recording = Rc::clone(&page);
    shortcuts.on_capture(move |event| {
        // Every press, or a shortcut in use would run and Esc would close what is under the page.
        if recording.is_recording() {
            capturing.take_press();
            recording.hear(&event);
            return true;
        }
        capturing.capture(&event)
    });
    let pressing = Rc::clone(&dispatcher);
    shortcuts.on_press(move |event| pressing.press(&event));
    let holding = Rc::clone(&dispatcher);
    shortcuts.on_key_moved(move || holding.key_moved());
    shortcuts.on_stop_waiting(move || {
        dispatcher.stop_waiting();
        page.finish_recording()
    });
}

#[cfg(test)]
#[path = "tests/shortcuts_tests.rs"]
mod tests;
