//! Every `Home.*` callback but the switch's, split by concern.

mod actions;
mod lifecycle;

use std::sync::Arc;

use crate::ui::albums::AlbumsUi;
use crate::ui::home::HomeUi;
use tunebirch_app::state::AppState;
use tunebirch_ui::AppWindow;

pub(super) fn wire(
    ui: &AppWindow,
    state: &AppState,
    home_ui: &Arc<HomeUi>,
    albums_ui: &Arc<AlbumsUi>,
) {
    actions::wire(ui, state, home_ui, albums_ui);
    lifecycle::wire(ui, state, home_ui);
}
