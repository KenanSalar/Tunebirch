//! The Home page: rows of albums and songs picked out of the library's own dates and plays, under
//! what the user pinned ([`pins`]).
//!
//! It keeps no row off screen, every leave handing its cards and album covers back and every enter
//! reading them again. A song ending is no reason to read: the plays since show on the next enter,
//! so no card moves under the pointer on its own.

mod callbacks;
mod load;
mod pins;

use std::num::NonZeroUsize;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, Image, Model, ModelRc, VecModel};

use crate::ui::albums::AlbumsUi;
use crate::ui::artists::ArtistsUi;
use crate::ui::callbacks::card_selection::scope;
use crate::ui::grid_prewarm::nonempty_artwork_path;
use crate::ui::paged_rows::tickets::KeysetTickets;
use crate::ui::playlists::PlaylistsUi;
use crate::ui::settings_bind::read_or_default;
use crate::ui::view_ctx::ViewCtx;
use tunebirch_app::library::home::ALBUMS_PER_ROW;
use tunebirch_app::services::settings::HomeFlags;
use tunebirch_core::config::Paths;
use tunebirch_core::entities::home::HomeRow;
use tunebirch_thumbnails::cover_thumbs::{CoverThumbs, draws_hidpi};
use tunebirch_ui::{
    AppWindow, EntityStripRow as UiEntityStripRow, Home, HomeRow as UiHomeRow, HomeStrip,
};

pub use pins::install as install_pins;

/// This page's `Nav.selected-index`, and the single definition of it.
pub const NAV_HOME: i32 = 11;

const COVER_SIZE: u32 = 180;

const COVER_SIZE_HIDPI: u32 = 256;

/// The views a card or a pin opens in.
#[derive(Clone)]
pub struct DetailViews {
    pub albums: Arc<AlbumsUi>,
    pub artists: Arc<ArtistsUi>,
    pub playlists: Arc<PlaylistsUi>,
}

/// Wires every `Home.*` callback but the switches' and [`install_pins`]'.
pub fn install(cx: ViewCtx<'_>, details: &DetailViews) {
    install_strips(cx.app, &read_or_default(cx.state, "home").home);
    let home_ui = Arc::new(HomeUi::new(Arc::clone(&cx.state.paths), Arc::clone(cx.cover_thumbs)));
    callbacks::wire(cx.app, cx.state, &home_ui, details);
}

/// The page's handle, shared by its callbacks and its off-thread loads.
pub(crate) struct HomeUi {
    /// The albums', Home's own, the grids' tier holding too few for its rows in a small window.
    covers: CoverThumbs,
    /// The songs', shared with every track list.
    row_covers: Arc<CoverThumbs>,
    /// Which load may still write. A leave revokes it, so nothing lands on a page already emptied.
    loads: KeysetTickets,
    section_active: AtomicBool,
}

impl HomeUi {
    fn new(paths: Arc<Paths>, row_covers: Arc<CoverThumbs>) -> Self {
        Self {
            covers: CoverThumbs::with_config(paths, COVER_SIZE, album_card_cap()),
            row_covers,
            loads: KeysetTickets::default(),
            section_active: AtomicBool::new(false),
        }
    }

    fn set_section_active(&self, active: bool) {
        self.section_active.store(active, Ordering::Relaxed);
    }

    fn section_active(&self) -> bool {
        self.section_active.load(Ordering::Relaxed)
    }

    fn tier(&self, row: HomeRow) -> &CoverThumbs {
        if row.holds_albums() { &self.covers } else { &self.row_covers }
    }

    /// Decodes on a miss, which only a cover missing from the row's prewarm reaches.
    fn cover(&self, artwork_path: &str) -> Image {
        self.covers.get_or_load_opt(nonempty_artwork_path(artwork_path))
    }
}

/// Every album the page can show at once, so no row's covers evict another's.
fn album_card_cap() -> NonZeroUsize {
    let album_rows = HomeRow::ALL.into_iter().filter(|row| row.holds_albums()).count();
    NonZeroUsize::new(album_rows * usize::from(ALBUMS_PER_ROW)).unwrap_or(NonZeroUsize::MIN)
}

fn cover_size(scale: f64) -> u32 {
    if draws_hidpi(scale) { COVER_SIZE_HIDPI } else { COVER_SIZE }
}

/// Hands the global a strip per row, each on a `VecModel` that every later write downcasts back to.
fn install_strips(ui: &AppWindow, flags: &HomeFlags) {
    let strips: Vec<HomeStrip> = HomeRow::ALL
        .into_iter()
        .map(|row| {
            let cards: Rc<VecModel<UiEntityStripRow>> = Rc::new(VecModel::default());
            HomeStrip {
                row: ui_row(row),
                holds_albums: row.holds_albums(),
                shown: flags.row_on(row),
                cards: ModelRc::from(cards),
            }
        })
        .collect();
    ui.global::<Home>().set_strips(ModelRc::from(Rc::new(VecModel::from(strips))));
}

/// The rows Settings leaves on, from the top.
fn shown_rows(ui: &AppWindow) -> Vec<HomeRow> {
    let strips = ui.global::<Home>().get_strips();
    strips.iter().filter(|strip| strip.shown).map(|strip| core_row(strip.row)).collect()
}

fn cards_of(ui: &AppWindow, row: UiHomeRow) -> ModelRc<UiEntityStripRow> {
    ui.global::<Home>()
        .get_strips()
        .iter()
        .find(|strip| strip.row == row)
        .map_or_default(|strip| strip.cards)
}

fn card_ids(ui: &AppWindow, row: UiHomeRow) -> Vec<i32> {
    cards_of(ui, row).iter().map(|card| card.id).collect()
}

/// The cards of the row whose picks are held under `pick_scope`, in the order it shows them.
pub(super) fn card_ids_in(ui: &AppWindow, pick_scope: &str) -> Vec<i32> {
    HomeRow::ALL
        .into_iter()
        .find(|&row| scope_of(row) == pick_scope)
        .map_or_default(|row| card_ids(ui, ui_row(row)))
}

fn scope_of(row: HomeRow) -> &'static str {
    match row {
        HomeRow::JumpBackIn => scope::HOME_JUMP_BACK_IN,
        HomeRow::RecentlyAdded => scope::HOME_RECENTLY_ADDED,
        HomeRow::Rediscover => scope::HOME_REDISCOVER,
        HomeRow::MostPlayed => scope::HOME_MOST_PLAYED,
        HomeRow::ForgottenFavorites => scope::HOME_FORGOTTEN_FAVORITES,
    }
}

fn ui_row(row: HomeRow) -> UiHomeRow {
    match row {
        HomeRow::JumpBackIn => UiHomeRow::JumpBackIn,
        HomeRow::RecentlyAdded => UiHomeRow::RecentlyAdded,
        HomeRow::Rediscover => UiHomeRow::Rediscover,
        HomeRow::MostPlayed => UiHomeRow::MostPlayed,
        HomeRow::ForgottenFavorites => UiHomeRow::ForgottenFavorites,
    }
}

pub(super) fn core_row(row: UiHomeRow) -> HomeRow {
    match row {
        UiHomeRow::JumpBackIn => HomeRow::JumpBackIn,
        UiHomeRow::RecentlyAdded => HomeRow::RecentlyAdded,
        UiHomeRow::Rediscover => HomeRow::Rediscover,
        UiHomeRow::MostPlayed => HomeRow::MostPlayed,
        UiHomeRow::ForgottenFavorites => HomeRow::ForgottenFavorites,
    }
}

const _: fn() = || {
    fn check<T: Send + Sync>() {}
    check::<HomeUi>();
};
