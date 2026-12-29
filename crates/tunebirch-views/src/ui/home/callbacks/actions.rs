//! What a card draws, and what a click on one, on a pin or on a row's heading does.

use std::sync::Arc;

use slint::ComponentHandle;

use crate::ui::albums::{self, AlbumsUi};
use crate::ui::callbacks::cross_tab_nav::{Origin, open_detail_cross_tab};
use crate::ui::callbacks::macros::spawn_logged;
use crate::ui::home::pins::pin_of;
use crate::ui::home::{DetailViews, HomeUi, NAV_HOME, card_ids};
use crate::ui::{favorites, my_library, nav_transition, recently_played};
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_core::entities::grid_order::AlbumSort;
use tunebirch_core::entities::home::HomePin;
use tunebirch_core::entities::track_list::SortDir;
use tunebirch_ui::{
    AppWindow, Favorites, Home, HomeRow as UiHomeRow, MyLibrary, NavEnterFrom, RecentlyPlayed,
};

pub(super) fn wire(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>, details: &DetailViews) {
    let home = ui.global::<Home>();

    {
        let hu = Arc::clone(home_ui);
        home.on_request_cover(move |artwork_path| hu.cover(artwork_path.as_str()));
    }

    let s = state.clone();
    let views = details.clone();
    let weak = ui.as_weak();
    home.on_pin_clicked(move |kind, id| {
        let origin = Origin::section(NAV_HOME);
        match pin_of(&kind, id) {
            Some(HomePin::Album(id)) => {
                open_detail_cross_tab(&s, &views.albums, &weak, id, origin);
            }
            Some(HomePin::Artist(id)) => {
                open_detail_cross_tab(&s, &views.artists, &weak, id, origin);
            }
            Some(HomePin::Playlist(id)) => {
                open_detail_cross_tab(&s, &views.playlists, &weak, id, origin);
            }
            None => {}
        }
    });

    let s = state.clone();
    let au = Arc::clone(&details.albums);
    let weak = ui.as_weak();
    home.on_card_clicked(move |row, id| {
        let id = i64::from(id);
        match row {
            UiHomeRow::JumpBackIn | UiHomeRow::RecentlyAdded | UiHomeRow::Rediscover => {
                open_detail_cross_tab(&s, &au, &weak, id, Origin::section(NAV_HOME));
            }
            UiHomeRow::MostPlayed | UiHomeRow::ForgottenFavorites => {
                let Some(ui) = weak.upgrade() else { return };
                play_row_from(&ui, &s, row, id);
            }
        }
    });

    let s = state.clone();
    let au = Arc::clone(&details.albums);
    let weak = ui.as_weak();
    home.on_heading_clicked(move |row| {
        let Some(ui) = weak.upgrade() else { return };
        open_page_behind(&ui, &s, &au, row);
    });
}

/// Opens the page a row is the head of, on the tab and in the order that match it.
fn open_page_behind(ui: &AppWindow, state: &AppState, albums_ui: &Arc<AlbumsUi>, row: UiHomeRow) {
    match row {
        UiHomeRow::JumpBackIn => {
            recently_played::go_to_tab(ui, ui.global::<RecentlyPlayed>().get_tab_songs());
        }
        UiHomeRow::RecentlyAdded => open_newest_albums(ui, state, albums_ui),
        // No page lists these albums, so its heading is no link.
        UiHomeRow::Rediscover => {}
        UiHomeRow::MostPlayed => {
            recently_played::go_to_tab(ui, ui.global::<RecentlyPlayed>().get_tab_most_played());
        }
        UiHomeRow::ForgottenFavorites => {
            favorites::go_to_tab(ui, ui.global::<Favorites>().get_tab_songs());
        }
    }
}

fn open_newest_albums(ui: &AppWindow, state: &AppState, albums_ui: &Arc<AlbumsUi>) {
    albums::reset_to_grid(ui, albums_ui);
    let date_added = AlbumSort::DATE_ADDED_TOKEN.to_owned();
    albums::sort_by(ui, state, albums_ui, date_added, SortDir::Desc);

    let my_library = ui.global::<MyLibrary>();
    // After the reset, whose close marks a direction of its own.
    nav_transition::mark(ui, NavEnterFrom::Right);
    my_library::go_to_tab(ui, my_library.get_tab_albums());
    my_library.invoke_detail_scope_changed();
}

/// Queues the whole row, starting on the song clicked.
fn play_row_from(ui: &AppWindow, state: &AppState, row: UiHomeRow, id: i64) {
    let ids: Vec<i64> = card_ids(ui, row).into_iter().map(i64::from).collect();
    let start = ids.iter().position(|&shown| shown == id);
    let s = state.clone();
    spawn_logged!(
        s,
        "home::play_track",
        library::playback::player_play_tracks(&s.playback_ctx(), ids, start)
    );
}
