//! What a card draws and what a click on one does.

use std::sync::Arc;

use slint::{ComponentHandle, Model};

use crate::ui::albums::AlbumsUi;
use crate::ui::callbacks::cross_tab_nav::{self, Origin};
use crate::ui::callbacks::macros::spawn_logged;
use crate::ui::home::{HomeUi, NAV_HOME, cards_of};
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_ui::{AppWindow, Home, HomeRow as UiHomeRow};

pub(super) fn wire(
    ui: &AppWindow,
    state: &AppState,
    home_ui: &Arc<HomeUi>,
    albums_ui: &Arc<AlbumsUi>,
) {
    let home = ui.global::<Home>();

    {
        let hu = Arc::clone(home_ui);
        home.on_request_cover(move |artwork_path| hu.cover(artwork_path.as_str()));
    }

    let s = state.clone();
    let au = Arc::clone(albums_ui);
    let weak = ui.as_weak();
    home.on_card_clicked(move |row, id| {
        let id = i64::from(id);
        match row {
            UiHomeRow::JumpBackIn | UiHomeRow::RecentlyAdded => {
                cross_tab_nav::open_album_cross_tab(
                    &s,
                    &au,
                    &weak,
                    id,
                    Origin::section(NAV_HOME),
                    "home::open_album",
                );
            }
            UiHomeRow::MostPlayed | UiHomeRow::ForgottenFavorites => {
                let Some(ui) = weak.upgrade() else { return };
                play_row_from(&ui, &s, row, id);
            }
        }
    });
}

/// Queues the whole row, starting on the song clicked.
fn play_row_from(ui: &AppWindow, state: &AppState, row: UiHomeRow, id: i64) {
    let ids: Vec<i64> = cards_of(ui, row).iter().map(|card| i64::from(card.id)).collect();
    let start = ids.iter().position(|&shown| shown == id);
    let s = state.clone();
    spawn_logged!(
        s,
        "home::play_track",
        library::playback::player_play_tracks(&s.playback_ctx(), ids, start)
    );
}
