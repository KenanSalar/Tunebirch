//! The page's enter and leave, its library subscriber and its first load.

use std::sync::Arc;

use slint::{ComponentHandle, Model};

use crate::ui::home::load::load;
use crate::ui::home::{HomeUi, NAV_HOME};
use crate::ui::model_diff::clear_vec_model;
use crate::ui::signal::on_signal;
use crate::ui::window_chrome::once_built;
use tunebirch_app::state::AppState;
use tunebirch_core::error::describe;
use tunebirch_platform::services::platform::allocator;
use tunebirch_ui::{AppWindow, CardSelection, Home, HomeStatus, Nav};

pub(super) fn wire(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    wire_section(ui, state, home_ui);
    wire_library_changes(ui, state, home_ui);
    load_at_launch(ui, state, home_ui);
}

fn wire_section(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    let s = state.clone();
    let hu = Arc::clone(home_ui);
    let weak = ui.as_weak();
    ui.global::<Home>().on_section_active_changed(move |active| {
        hu.set_section_active(active);
        let Some(ui) = weak.upgrade() else { return };
        if active {
            load_once_built(&ui, &s, &hu);
            // A pinned smart playlist's cover can follow the plays, which wake no read of the pins.
            s.home_pins_changed.bump();
        } else {
            ui.global::<CardSelection>().invoke_clear();
            leave(&ui, &s, &hu);
        }
    });
}

/// Hands every card and album cover back, the songs' covers being the shared row tier's.
fn leave(ui: &AppWindow, state: &AppState, home_ui: &HomeUi) {
    home_ui.loads.revoke();
    let home = ui.global::<Home>();
    for strip in home.get_strips().iter() {
        clear_vec_model(&strip.cards, "Home.strips");
    }
    home.set_status(HomeStatus::Loading);
    // Here rather than with the trim, which can run after the next enter has started decoding.
    home_ui.covers.clear();
    state.runtime.spawn_blocking(allocator::trim);
}

/// A heart, a rating and an edited tag move this signal as a scan does, so the page also picks up
/// the plays since its last load then.
fn wire_library_changes(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    let s = state.clone();
    let hu = Arc::clone(home_ui);
    let installed =
        on_signal(&state.library_changed, ui.as_weak(), "home-library-changed", move |ui| {
            if hu.section_active() {
                load_once_built(ui, &s, &hu);
            }
        });
    if let Err(e) = installed {
        log::warn!("{}", describe(&e));
    }
}

/// A launch onto the page loads whether or not the gate reports it, which rests on when Slint first
/// reads the gate.
fn load_at_launch(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    home_ui.set_section_active(ui.global::<Nav>().get_selected_index() == NAV_HOME);
    if home_ui.section_active() {
        load_once_built(ui, state, home_ui);
    }
}

/// Waits for the window, whose scale reads 1.0 until it is built. Wayland keeps no window while it
/// is hidden, by a hidden start or the tray, so there the page waits for the next show.
fn load_once_built(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    let s = state.clone();
    let hu = Arc::clone(home_ui);
    once_built(ui, "home load", move |ui, _| {
        if hu.section_active() {
            load(ui, &s, &hu);
        }
    });
}
