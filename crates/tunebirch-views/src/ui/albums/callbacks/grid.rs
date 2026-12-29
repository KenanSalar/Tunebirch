//! `Albums.*` grid callbacks.

use std::sync::Arc;

use slint::{ComponentHandle, SharedString};

use crate::ui::albums::grid::AlbumsGrid;
use crate::ui::albums::{self as albums_ui_mod, AlbumsUi};
use crate::ui::callbacks::{grid_tab, next_sort, persisted_sort};
use crate::ui::card_grid;
use crate::ui::track_list_view::view_id;
use tunebirch_app::services::view_state::ViewStateData;
use tunebirch_app::state::AppState;
use tunebirch_ui::{Albums, AppWindow};

pub(super) fn wire(
    ui: &AppWindow,
    state: &AppState,
    view_state: Option<&ViewStateData>,
    albums_ui: &Arc<AlbumsUi>,
) {
    let albums = ui.global::<Albums>();
    let weak = ui.as_weak();

    // Ahead of the first load, so it runs in the remembered order.
    if let Some(sort) = persisted_sort(view_state, view_id::ALBUMS) {
        albums.set_sort_field(SharedString::from(sort.field.as_str()));
        albums.set_sort_dir(SharedString::from(sort.dir.as_str()));
    }

    // `generation` is read for its effect on the binding, never its value; the notifier that
    // moves it is `boot::ui_setup::views::install_grid_covers`, one for the shared tier.
    albums.on_request_cover(|path, _generation| crate::ui::grid_prewarm::grid_cover(path.as_str()));

    {
        let weak = weak.clone();
        albums.on_columns_changed(move |cols| {
            let Some(ui) = weak.upgrade() else { return };
            card_grid::set_columns::<AlbumsGrid>(&ui, cols);
        });
    }

    // A hidden grid reloads under the filter on its enter instead.
    {
        let s = state.clone();
        let au = albums_ui.clone();
        let weak = weak.clone();
        albums.on_apply_filter(move |_text| {
            let Some(ui) = weak.upgrade() else { return };
            if au.section_active() {
                card_grid::requery::<AlbumsGrid>(&ui, &s, &au);
            }
        });
    }

    {
        let s = state.clone();
        let au = albums_ui.clone();
        let weak = weak.clone();
        albums.on_request_sort(move |field| {
            let Some(ui) = weak.upgrade() else { return };
            let g = ui.global::<Albums>();
            let (new_field, new_dir) =
                next_sort(g.get_sort_field().as_str(), g.get_sort_dir().as_str(), &field);
            albums_ui_mod::sort_by(&ui, &s, &au, new_field, new_dir);
        });
    }

    // The grid unmounts under the detail, so its covers go back as proxies until the close
    // re-warms them.
    {
        let s = state.clone();
        let au = albums_ui.clone();
        let weak = weak.clone();
        albums.on_open_album(move |album_id| {
            grid_tab::open_from_grid(&s, &au, &weak, i64::from(album_id));
            s.runtime.spawn_blocking(crate::ui::grid_prewarm::hand_back_covers);
        });
    }
}
