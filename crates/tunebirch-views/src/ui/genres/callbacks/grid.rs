//! `Genres.*` grid callbacks, wired as `albums/callbacks/grid.rs` argues less the covers.

use std::sync::Arc;

use slint::{ComponentHandle, SharedString};

use crate::ui::callbacks::{grid_tab, next_sort, persist_view_sort, persisted_sort};
use crate::ui::card_grid;
use crate::ui::genres::GenresUi;
use crate::ui::genres::grid::GenresGrid;
use crate::ui::track_list_view::view_id;
use tunebirch_app::services::view_state::ViewStateData;
use tunebirch_app::state::AppState;
use tunebirch_ui::{AppWindow, Genres};

pub(super) fn wire(
    ui: &AppWindow,
    state: &AppState,
    view_state: Option<&ViewStateData>,
    genres_ui: &Arc<GenresUi>,
) {
    let genres = ui.global::<Genres>();
    let weak = ui.as_weak();

    if let Some(sort) = persisted_sort(view_state, view_id::GENRES) {
        genres.set_sort_field(SharedString::from(sort.field.as_str()));
        genres.set_sort_dir(SharedString::from(sort.dir.as_str()));
    }

    {
        let weak = weak.clone();
        genres.on_columns_changed(move |cols| {
            let Some(ui) = weak.upgrade() else { return };
            card_grid::set_columns::<GenresGrid>(&ui, cols);
        });
    }

    {
        let s = state.clone();
        let gu = genres_ui.clone();
        let weak = weak.clone();
        genres.on_apply_filter(move |_text| {
            let Some(ui) = weak.upgrade() else { return };
            if gu.section_active() {
                card_grid::requery::<GenresGrid>(&ui, &s, &gu);
            }
        });
    }

    {
        let s = state.clone();
        let gu = genres_ui.clone();
        let weak = weak.clone();
        genres.on_request_sort(move |field| {
            let Some(ui) = weak.upgrade() else { return };
            let g = ui.global::<Genres>();
            let (new_field, new_dir) =
                next_sort(g.get_sort_field().as_str(), g.get_sort_dir().as_str(), &field);
            g.set_sort_field(SharedString::from(new_field.as_str()));
            g.set_sort_dir(SharedString::from(new_dir.as_str()));
            if gu.section_active() {
                card_grid::requery::<GenresGrid>(&ui, &s, &gu);
            }
            persist_view_sort(&s, view_id::GENRES, new_field, new_dir);
        });
    }

    {
        let s = state.clone();
        let gu = genres_ui.clone();
        let weak = weak.clone();
        genres.on_open_genre(move |genre_id| {
            grid_tab::open_from_grid(&s, &gu, &weak, i64::from(genre_id));
        });
    }
}
