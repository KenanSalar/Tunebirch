//! Opening a detail from another page: `Nav.go-to-album` / `go-to-artist` / `go-to-genre`, which
//! every right-click menu's "Go to …" calls straight, and the cards of the pages outside My Library.
//! Wired after every `wire_*`, so the target handles exist.
//!
//! A drill stamps `*Detail.origin-nav-index` synchronously from where the user stands
//! ([`origin_stamp`]), marks the slide, spawns the open and moves the nav index and tab in its
//! completion closure, then persists `last_detail_ids[target_view]` so a restart reopens the same
//! detail.

use std::sync::Arc;

use slint::{ComponentHandle, Weak};

use super::grid_tab::GridTab;
use crate::ui::albums::AlbumsUi;
use crate::ui::artists::ArtistsUi;
use crate::ui::genres::GenresUi;
use crate::ui::my_library::{NAV_MY_LIBRARY, NO_TAB, go_to_tab, tab_index, tab_of_section};
use crate::ui::nav_transition;
use crate::ui::track_detail::DetailGlobal;
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_core::error::describe;
use tunebirch_ui::{AppWindow, MyLibrary, Nav, NavEnterFrom, Queue};

/// Where the user stands when a "Go to …" fires: the nav index, plus the My Library tab when
/// that index *is* My Library. Read synchronously, before any await.
#[derive(Clone, Copy)]
pub(in crate::ui) struct Origin {
    nav: i32,
    tab: i32,
}

impl Origin {
    /// A section that has no tabs: Favorites, Search and the rest.
    pub(in crate::ui) fn section(nav: i32) -> Self {
        Self { nav, tab: NO_TAB }
    }

    /// Read the current position off the globals. UI thread only.
    pub(in crate::ui) fn read(ui: &AppWindow) -> Self {
        let nav = ui.global::<Nav>().get_selected_index();
        Self { nav, tab: tab_of_section(ui, nav) }
    }

    /// What the destination stamps as its `origin-nav-index`. See [`origin_stamp`].
    fn stamp(self) -> i32 {
        origin_stamp(self.nav)
    }

    /// Whether the user is still where the drill started, so the fetch's completion doesn't
    /// move them after they navigated away. The tab half is what tells within My Library.
    fn still_current(self, ui: &AppWindow) -> bool {
        ui.global::<Nav>().get_selected_index() == self.nav
            && (self.nav != NAV_MY_LIBRARY || ui.global::<MyLibrary>().get_tab_idx() == self.tab)
    }
}

/// The `origin-nav-index` a drill starting at section `nav` records: `-1` when that
/// section *is* My Library, the index itself otherwise.
///
/// **An origin means "another section".** The four destinations are all tabs of one page, so a
/// drill that starts there ends there: the tab bar names the detail's own tab for the whole
/// visit, and a back arrow restoring the tab it came from would contradict it. The arrow means
/// "close this detail"; Mouse-4/5 walks the real history. A free fn so it tests without an
/// `AppWindow`.
pub(in crate::ui) fn origin_stamp(nav: i32) -> i32 {
    if nav == NAV_MY_LIBRARY { -1 } else { nav }
}

/// Wire the three `Nav.go-to-*` callbacks to their cross-tab handlers. Must run *after* the
/// three target `install`s, so their UI handles exist.
pub fn wire_cross_tab_nav(
    ui: &AppWindow,
    state: &AppState,
    albums_ui: &Arc<AlbumsUi>,
    artists_ui: &Arc<ArtistsUi>,
    genres_ui: &Arc<GenresUi>,
) {
    let nav = ui.global::<Nav>();
    nav.on_go_to_album(make_go_to(ui, state, albums_ui));
    nav.on_go_to_artist(make_go_to(ui, state, artists_ui));
    nav.on_go_to_genre(make_go_to(ui, state, genres_ui));
}

fn make_go_to<V: GridTab>(
    ui: &AppWindow,
    state: &AppState,
    view: &Arc<V>,
) -> impl Fn(i32) + 'static {
    let s = state.clone();
    let view = Arc::clone(view);
    let weak = ui.as_weak();
    move |id| {
        let Some(ui) = weak.upgrade() else { return };
        nav_transition::mark(&ui, NavEnterFrom::Right);
        open_detail_cross_tab(&s, &view, &weak, i64::from(id), Origin::read(&ui));
    }
}

/// Opens entity `id` in `view`'s detail under its own tab, for a card or an entry on another page
/// or tab.
///
/// Sets no transition direction, [`GridTab::open_with`] marking it from its argument; a caller that
/// wants an early `nav_transition::mark` for the same-tab case calls it first.
pub(in crate::ui) fn open_detail_cross_tab<V: GridTab>(
    state: &AppState,
    view: &Arc<V>,
    weak: &Weak<AppWindow>,
    id: i64,
    origin: Origin,
) {
    let Some(ui) = weak.upgrade() else { return };
    let Some(detail) = view.cache().global().upgrade() else { return };
    detail.set_origin(origin.stamp());
    let target_tab = tab_index(&ui.global::<MyLibrary>(), V::TAB);

    let s_fetch = state.clone();
    let view = Arc::clone(view);
    let weak = weak.clone();
    state.runtime.spawn(async move {
        let land_if_current = move |ui: &AppWindow| {
            if origin.still_current(ui) {
                land(ui, target_tab);
            }
        };
        let opened =
            V::open_with(&s_fetch, &view, weak, id, NavEnterFrom::Right, land_if_current).await;
        if let Err(e) = opened {
            log::warn!("{}::open_cross_tab({id}): {}", V::VIEW_ID, describe(&e));
        }
    });

    let s_disk = state.clone();
    state.runtime.spawn_blocking(move || {
        if let Err(e) = library::settings::set_last_detail_id(&s_disk.paths, V::VIEW_ID, Some(id)) {
            log::warn!("{}::open_cross_tab persist: {}", V::VIEW_ID, describe(&e));
        }
    });
}

/// Moves to the drill's tab once it has landed, uncovering the content panel first: the bar
/// stays reachable over Now Playing and the floating queue, and a detail opened under either is
/// one nobody sees. The docked panel stays, beside the page rather than over it.
fn land(ui: &AppWindow, tab: i32) {
    ui.global::<Nav>().set_now_playing_open(false);
    ui.global::<Queue>().invoke_close_overlay();
    go_to_tab(ui, tab);
}

#[cfg(test)]
#[path = "tests/cross_tab_nav_tests.rs"]
mod tests;
