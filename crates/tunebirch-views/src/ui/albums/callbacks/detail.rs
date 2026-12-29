//! `AlbumDetail.*` callbacks: close-detail here, the rest through
//! [`crate::ui::callbacks::track_detail`].

use std::sync::Arc;

use slint::ComponentHandle;

use crate::ui::albums::AlbumsUi;
use crate::ui::callbacks::{grid_tab, track_detail};
use tunebirch_app::state::AppState;
use tunebirch_ui::{AlbumDetail, AppWindow};

pub(super) fn wire(ui: &AppWindow, state: &AppState, albums_ui: &Arc<AlbumsUi>) {
    track_detail::wire(state, albums_ui);
    wire_close(ui, state, albums_ui);
}

/// The header's back button. Releases the detail-tier `(cover, blur)` pair off-thread and
/// re-warms the grid it hands back to, so its cards are cache hits when it mounts.
fn wire_close(ui: &AppWindow, state: &AppState, albums_ui: &Arc<AlbumsUi>) {
    let s = state.clone();
    let au = albums_ui.clone();
    let weak = ui.as_weak();
    ui.global::<AlbumDetail>().on_close_detail(move || {
        let Some(ui) = weak.upgrade() else { return };
        let g = ui.global::<AlbumDetail>();
        let left_page = track_detail::return_to_origin(&ui, &g);
        track_detail::forget_closed(&ui, &s, &*au, &g);
        let reloaded = !left_page && grid_tab::reload_owed_grid(&ui, &s, &au);

        let au = au.clone();
        s.runtime.spawn_blocking(move || {
            au.release_detail_artwork();
            // Routing to another section, the grid isn't going to mount, and one tier serves
            // every grid: prewarming would evict covers the destination still needs.
            if !left_page && !reloaded {
                au.prewarm_visible_covers();
            }
        });
    });
}
