//! Every `Home.*` callback but the switches' and those [`super::pins`] wires, split by concern.

mod actions;
mod lifecycle;

use std::sync::Arc;

use crate::ui::home::{DetailViews, HomeUi};
use tunebirch_app::state::AppState;
use tunebirch_ui::AppWindow;

pub(super) fn wire(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>, details: &DetailViews) {
    actions::wire(ui, state, home_ui, details);
    lifecycle::wire(ui, state, home_ui);
}
