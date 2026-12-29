//! Reading the rows, and writing each once its covers are decoded.

use std::sync::Arc;

use slint::{ComponentHandle, SharedString, VecModel, Weak};

use super::{HomeUi, cards_of, cover_size, scope_of, shown_rows, ui_row};
use crate::ui::albums::to_slint_album_strip_row;
use crate::ui::callbacks::card_selection;
use crate::ui::grid_prewarm::unique_artwork_paths;
use crate::ui::model_diff::apply_rows_keyed;
use crate::ui::most_played::to_slint_most_played_row;
use crate::ui::paged_rows::tickets::Ticket;
use crate::ui::util::installed;
use tunebirch_app::library;
use tunebirch_app::library::home::HomeCards;
use tunebirch_app::state::AppState;
use tunebirch_core::entities::home::HomeRow;
use tunebirch_core::error::{AppResult, describe};
use tunebirch_ui::{AppWindow, EntityStripRow as UiEntityStripRow, Home, HomeStatus};

/// Reads every row left on, superseding a load still running. The scale is read here, a worker
/// having no window to ask.
pub(super) fn load(ui: &AppWindow, state: &AppState, home_ui: &Arc<HomeUi>) {
    let ticket = home_ui.loads.issue_reload();
    home_ui.covers.set_thumb_size(cover_size(f64::from(ui.window().scale_factor())));

    let state = state.clone();
    let rows = shown_rows(ui);
    let page = Page { home_ui: Arc::clone(home_ui), weak: ui.as_weak(), ticket };
    state.runtime.clone().spawn(async move {
        if let Some(status) = load_rows(&state, &page, &rows).await {
            page.write(move |ui| ui.global::<Home>().set_status(status));
        }
    });
}

/// Loads `rows` from the top, so the first shows early and one landing later pushes none down. A
/// row that can't be read keeps what it shows, and leaves no answer to why a page is empty.
async fn load_rows(state: &AppState, page: &Page, rows: &[HomeRow]) -> Option<HomeStatus> {
    let mut any_cards = false;
    let mut all_read = true;
    for &row in rows {
        // The loads a hidden window held back all start together once it shows.
        if !page.is_latest() {
            return None;
        }
        let cards = match library::home::cards(&state.db, row).await {
            Ok(cards) => to_slint_cards(cards),
            Err(e) => {
                log::warn!("home::cards({row:?}): {}", describe(&e));
                all_read = false;
                continue;
            }
        };
        any_cards |= !cards.is_empty();
        page.decode_covers(row, &cards).await;
        page.write(move |ui| write_cards(ui, row, cards));
    }

    if any_cards {
        return Some(HomeStatus::Filled);
    }
    if !all_read {
        return None;
    }
    why_empty(state, rows).await
}

/// Why no row of `rows` has a card, or `None` where the library can't be read.
async fn why_empty(state: &AppState, rows: &[HomeRow]) -> Option<HomeStatus> {
    if rows.is_empty() {
        return Some(HomeStatus::NoRows);
    }
    match empty_status(state, rows).await {
        Ok(status) => Some(status),
        Err(e) => {
            log::warn!("home::why_empty: {}", describe(&e));
            None
        }
    }
}

async fn empty_status(state: &AppState, rows: &[HomeRow]) -> AppResult<HomeStatus> {
    if library::home::library_is_empty(&state.db).await? {
        return Ok(HomeStatus::NoLibrary);
    }
    // The one row a first play fills. Without it, playing something would leave the page as it is.
    let play_would_show = rows.contains(&HomeRow::JumpBackIn);
    if play_would_show && !library::home::anything_played(&state.db).await? {
        return Ok(HomeStatus::NothingPlayed);
    }
    Ok(HomeStatus::NoRows)
}

/// The page as one load sees it: once the load isn't the latest, it reads no further row, starts no
/// decode and writes nothing.
#[derive(Clone)]
struct Page {
    home_ui: Arc<HomeUi>,
    weak: Weak<AppWindow>,
    ticket: Ticket,
}

impl Page {
    fn is_latest(&self) -> bool {
        self.home_ui.loads.is_latest(self.ticket)
    }

    async fn decode_covers(&self, row: HomeRow, cards: &[UiEntityStripRow]) {
        let paths = unique_artwork_paths(
            cards.iter().map(|card| Some(card.artwork_path.as_str())),
            cards.len(),
        );
        let page = self.clone();
        let _ = tokio::task::spawn_blocking(move || {
            // Asked on this thread, a decode starting after the leave having nothing to drop it.
            if page.is_latest() {
                page.home_ui.tier(row).prewarm(&paths);
            }
        })
        .await;
    }

    fn write(&self, write: impl FnOnce(&AppWindow) + Send + 'static) {
        let page = self.clone();
        let _ = self.weak.upgrade_in_event_loop(move |ui| {
            if page.is_latest() {
                write(&ui);
            }
        });
    }
}

fn write_cards(ui: &AppWindow, row: HomeRow, cards: Vec<UiEntityStripRow>) {
    let shown = cards_of(ui, ui_row(row));
    if let Some(model) = installed::<VecModel<_>, _>(&shown, "Home.strips") {
        apply_rows_keyed(model, cards, |card| card.id);
        card_selection::keep_shown(ui, scope_of(row));
    }
}

fn to_slint_cards(cards: HomeCards) -> Vec<UiEntityStripRow> {
    match cards {
        HomeCards::Albums(albums) => albums
            .iter()
            .map(|album| {
                to_slint_album_strip_row(album, SharedString::from(album.artist_name.as_str()))
            })
            .collect(),
        HomeCards::Tracks(tracks) => tracks.iter().map(to_slint_most_played_row).collect(),
    }
}
