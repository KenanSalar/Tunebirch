//! The pages a switch in Settings takes away. The router gates each one's branch and the
//! placeholder passes over its index, so whatever still selects a page switched off paints an empty
//! panel.

use slint::ComponentHandle;

use crate::ui::home::NAV_HOME;
use crate::ui::my_library::NAV_MY_LIBRARY;
use crate::ui::nav_history;
use crate::ui::nav_transition::go_to_section;
use crate::ui::radio::NAV_RADIO;
use crate::ui::track_detail::DetailGlobal;
use tunebirch_app::state::AppState;
use tunebirch_ui::{AlbumDetail, AppWindow, ArtistDetail, GenreDetail, Nav, PlaylistDetail};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionalPage {
    Home,
    Radio,
}

impl OptionalPage {
    const ALL: [Self; 2] = [Self::Home, Self::Radio];

    fn nav_index(self) -> i32 {
        match self {
            Self::Home => NAV_HOME,
            Self::Radio => NAV_RADIO,
        }
    }

    pub fn is_on(self, state: &AppState) -> bool {
        match self {
            Self::Home => state.home_enabled.get(),
            Self::Radio => state.radio_enabled.flag().get(),
        }
    }
}

/// `idx`, or My Library's where it names a page `is_on` says is off. A sibling of
/// [`crate::ui::my_library::fold_retired_nav_index`] rather than an arm in it: a retired index is a
/// fact about the file, where these flip with a setting.
pub fn fold_nav_index(idx: i32, is_on: impl Fn(OptionalPage) -> bool) -> i32 {
    let names_page_off =
        OptionalPage::ALL.into_iter().any(|page| page.nav_index() == idx && !is_on(page));
    if names_page_off { NAV_MY_LIBRARY } else { idx }
}

/// Clears every way back to `page`, whose switch was just turned off. Last in a page's own
/// teardown, since closing a detail there records one more visit.
pub fn leave_behind(ui: &AppWindow, page: OptionalPage) {
    let index = page.nav_index();
    nav_history::nav().history().forget_section(index);
    forget_origin(ui, index);

    let nav = ui.global::<Nav>();
    let selected = nav.get_selected_index();
    let landed = fold_nav_index(selected, |other| other != page);
    if landed != selected {
        go_to_section(ui, landed);
    }

    // A row unmounted under the pointer leaves its tooltip up with nothing to retract it.
    if nav.get_sidebar_tip_idx() == index {
        nav.set_sidebar_tip_idx(-1);
    }
}

/// Has a detail opened from the page at `index` close onto its own grid instead of returning there.
fn forget_origin(ui: &AppWindow, index: i32) {
    fn forget(detail: &impl DetailGlobal, index: i32) {
        if detail.origin() == index {
            detail.set_origin(-1);
        }
    }
    forget(&ui.global::<AlbumDetail>(), index);
    forget(&ui.global::<ArtistDetail>(), index);
    forget(&ui.global::<GenreDetail>(), index);
    forget(&ui.global::<PlaylistDetail>(), index);
}

#[cfg(test)]
#[path = "tests/optional_pages_tests.rs"]
mod tests;
