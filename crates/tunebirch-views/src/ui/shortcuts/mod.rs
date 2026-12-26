//! The keyboard's way from Slint to `tunebirch_core::shortcuts` and back: `ShortcutScope` hands every
//! press here, and what it comes to runs through `ShortcutActions` in
//! `globals/shortcut-actions.slint`.

mod dispatch;
pub(super) mod letter;

use std::rc::Rc;

use slint::ComponentHandle;

use dispatch::Dispatcher;
use tunebirch_ui::{AppWindow, Shortcuts};

pub fn install(app: &AppWindow) {
    let dispatcher = Rc::new(Dispatcher::new(app.as_weak()));
    let shortcuts = app.global::<Shortcuts>();

    let capturing = Rc::clone(&dispatcher);
    shortcuts.on_capture(move |event| capturing.capture(&event));
    let pressing = Rc::clone(&dispatcher);
    shortcuts.on_press(move |event| pressing.press(&event));
    shortcuts.on_stop_waiting(move || dispatcher.stop_waiting());
}
