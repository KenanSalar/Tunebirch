//! The callbacks the four track-list details share, wired once over [`DetailGlobal`] and
//! [`TrackDetail`]. Each view's own `callbacks/detail.rs` keeps close-detail, whose release policy
//! differs per view, and whatever only that view has.
//!
//! Every closure holds the global's own weak handle, `slint::Global::as_weak`'s `'static` one,
//! so none of them needs the window.

use std::sync::Arc;

use slint::Weak;

use super::macros::wire_row_flag;
use super::track_list::{
    play_displayed, wire_queue_actions, wire_row_selection, wire_toggle_column,
};
use super::{
    collect_track_ids, next_sort_with_natural, persist_view_sort, spawn_play_then_shuffle,
};
use crate::ui::nav_transition;
use crate::ui::paged_rows::track_rows;
use crate::ui::track_detail::{self, DetailGlobal, TrackDetail};
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_core::entities::track_list::TrackOrder;
use tunebirch_core::error::describe;
use tunebirch_ui::AppWindow;

/// Wires the shared callbacks of `view`'s detail global. A no-op if the window is gone.
pub(in crate::ui) fn wire<V: TrackDetail>(state: &AppState, view: &Arc<V>) {
    let weak = view.cache().global().clone();
    let Some(g) = weak.upgrade() else { return };
    wire_playback::<V>(&g, state, &weak);
    wire_row_flags(&g, state, view);
    wire_row_selection(&weak);
    wire_sort_and_columns(&g, state, &weak, view);
    wire_filter(&g, state, &weak, view);
}

/// Returns a detail another section opened to that section, answering whether it did. Called
/// before [`forget_closed`] resets the id, in the same tick, so no frame of the grid paints between.
/// A drill from a sibling tab records no origin (`cross_tab_nav::origin_stamp`).
pub(in crate::ui) fn return_to_origin(ui: &AppWindow, g: &impl DetailGlobal) -> bool {
    // Read only where the nav write below mounts a page; a body ignores it.
    nav_transition::mark_drill_back(ui);
    let origin = g.origin();
    if origin < 0 {
        return false;
    }
    nav_transition::go_to_section(ui, origin);
    g.set_origin(-1);
    true
}

/// What every close owes once the view has routed itself: the detail id back to `-1`, the needle
/// cleared on both sides, the list and the Rust state dropped, the persisted id forgotten so the
/// next launch lands on the grid, and the post-close history entry.
///
/// Call it **before** spawning the view's release: a grid prewarm in that spawn reads the id. The
/// hero slots aren't touched here, the band morphing out over them, and
/// `MyLibrary.hero-collapsed` hands them back.
pub(in crate::ui) fn forget_closed<V: TrackDetail>(
    ui: &AppWindow,
    state: &AppState,
    view: &V,
    g: &impl DetailGlobal,
) {
    g.set_detail_id(-1);
    g.clear_filter();
    track_detail::release_rows(view, g);
    view.clear_detail();
    persist_open_id::<V>(state, None);

    // After any origin restore the caller ran, so the entry names the section it landed on. A
    // no-op while a Mouse-4/5 replay drives this callback itself.
    crate::ui::nav_history::record_current(ui);
}

/// Saves which entity the detail is open on, for a restart to reopen, or `None` for the grid.
pub(in crate::ui) fn persist_open_id<V: TrackDetail>(state: &AppState, id: Option<i64>) {
    let s = state.clone();
    state.runtime.spawn_blocking(move || {
        if let Err(e) = library::settings::set_last_detail_id(&s.paths, V::VIEW_ID, id) {
            log::warn!("{}::persist_open_id({id:?}): {}", V::VIEW_ID, describe(&e));
        }
    });
}

/// Play-row, shuffle, play-next and add-to-queue. A row activation replaces the queue with the
/// displayed rows; the menu's two entries append the ids they are handed.
fn wire_playback<V: TrackDetail>(g: &V::Global, state: &AppState, weak: &Weak<V::Global>) {
    {
        let s = state.clone();
        let weak = weak.clone();
        g.bind_shuffle(move || {
            let Some(g) = weak.upgrade() else { return };
            spawn_play_then_shuffle(&s, V::VIEW_ID, track_detail::displayed_ids(&g));
        });
    }
    {
        let s = state.clone();
        let weak = weak.clone();
        g.bind_play_row(move |track_id, idx| {
            let Some(g) = weak.upgrade() else { return };
            play_displayed(&s, V::VIEW_ID, track_detail::displayed_ids(&g), track_id, idx);
        });
    }
    wire_queue_actions(g, state, collect_track_ids);
}

/// Heart and stars write through, then patch the rows they touched.
fn wire_row_flags<V: TrackDetail>(g: &V::Global, state: &AppState, view: &Arc<V>) {
    let view = Arc::clone(view);
    wire_row_flag!(g, bind_toggle_row_favorite, state,
    format_args!("{}::set_favorite", V::VIEW_ID),
    library::favorites::set_favorite, collect_track_ids,
    captures: [view],
    after: |id_vec, fav| {
        track_rows::patch_rows(&*view, id_vec, move |r| r.is_favorite = fav);
    });
    wire_row_flag!(g, bind_set_row_rating, state,
    format_args!("{}::set_rating", V::VIEW_ID),
    library::ratings::set_rating, collect_track_ids,
    captures: [view],
    after: |id_vec, rating| {
        track_rows::patch_rows(&*view, id_vec, move |r| r.rating = rating);
    });
}

/// A header click asks SQL for the ids in the new order and persists the pick, one sort shared by
/// every entity of the view.
fn wire_sort_and_columns<V: TrackDetail>(
    g: &V::Global,
    state: &AppState,
    weak: &Weak<V::Global>,
    view: &Arc<V>,
) {
    {
        let s = state.clone();
        let weak = weak.clone();
        let view = Arc::clone(view);
        g.bind_request_sort(move |clicked| {
            let Some(g) = weak.upgrade() else { return };
            let (field, dir) = g.sort();
            let (new_field, new_dir) =
                next_sort_with_natural(&field, &dir, &clicked, V::NATURAL_SORT);
            g.set_sort(&new_field, new_dir.as_str());
            view.cache().set_order(TrackOrder::new(&new_field, new_dir));
            track_rows::requery(&s, &view);
            persist_view_sort(&s, V::VIEW_ID, new_field, new_dir);
        });
    }
    wire_toggle_column(weak, state);
}

/// A settled keystroke asks SQL for the ids the needle matches.
fn wire_filter<V: TrackDetail>(
    g: &V::Global,
    state: &AppState,
    weak: &Weak<V::Global>,
    view: &Arc<V>,
) {
    let s = state.clone();
    let weak = weak.clone();
    let view = Arc::clone(view);
    g.bind_filter_changed(move |text| {
        let Some(g) = weak.upgrade() else { return };
        view.cache().set_filter(&text);
        track_rows::requery(&s, &view);
        view.refilter_beside(&g);
    });
}
