//! Wires the Home page's switch, and one per row.

use slint::ComponentHandle;

use crate::ui::home::core_row;
use crate::ui::optional_pages::{self, OptionalPage};
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_ui::{AppWindow, Home};

pub fn install(ui: &AppWindow, state: &AppState) {
    let home = ui.global::<Home>();
    home.set_enabled(state.home_enabled.get());

    let s = state.clone();
    let weak = ui.as_weak();
    home.on_enabled_changed(move |on| {
        s.home_enabled.set(on);
        if on {
            s.home_pins_changed.bump();
        } else if let Some(ui) = weak.upgrade() {
            optional_pages::leave_behind(&ui, OptionalPage::Home);
        }
        s.persist_blocking("set_home_enabled", move |paths| {
            library::settings::set_home_enabled(paths, on)
        });
    });

    let s = state.clone();
    home.on_row_shown_changed(move |row, on| {
        let row = core_row(row);
        s.persist_blocking("set_home_row", move |paths| {
            library::settings::set_home_row(paths, row, on)
        });
    });
}
