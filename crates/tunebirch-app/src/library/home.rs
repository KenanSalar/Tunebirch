//! What each row of the Home page holds.

use jiff::Timestamp;

use tunebirch_core::entities::album::AlbumStats;
use tunebirch_core::entities::grid_order::AlbumSort;
use tunebirch_core::entities::home::HomeRow;
use tunebirch_core::entities::track::MostPlayedFavorite;
use tunebirch_core::entities::track_list::{SortDir, TrackListScope};
use tunebirch_core::error::AppError;
use tunebirch_core::utils::needle::Needle;
use tunebirch_core::utils::{days_before, rfc3339};
use tunebirch_store::database::queries::entity_keyset;
use tunebirch_store::database::{DbPool, queries};

/// The most cards a row holds.
pub const CARDS_PER_ROW: u8 = 15;

/// How long a favorite goes unplayed before it counts as forgotten.
const FORGOTTEN_AFTER_DAYS: i64 = 30;

/// One row's cards, in the order it shows them.
pub enum HomeCards {
    Albums(Vec<AlbumStats>),
    Tracks(Vec<MostPlayedFavorite>),
}

pub async fn cards(db: &DbPool, row: HomeRow) -> Result<HomeCards, AppError> {
    let limit = i64::from(CARDS_PER_ROW);
    match row {
        HomeRow::JumpBackIn => {
            albums(db, queries::album::last_played_album_ids(db, limit).await?).await
        }
        HomeRow::RecentlyAdded => albums(db, recently_added_album_ids(db).await?).await,
        HomeRow::MostPlayed => tracks(db, queries::track::most_played_head(db, limit).await?).await,
        HomeRow::ForgottenFavorites => {
            let cutoff = rfc3339(days_before(Timestamp::now(), FORGOTTEN_AFTER_DAYS));
            tracks(db, queries::track::forgotten_favorite_ids(db, cutoff, limit).await?).await
        }
    }
}

/// Whether the library holds no track at all, for a page with no row to show.
pub async fn library_is_empty(db: &DbPool) -> Result<bool, AppError> {
    let facts = queries::track::scope_facts(db, TrackListScope::Library).await?;
    Ok(facts.tracks == 0)
}

/// The head of the Albums tab sorted by date added, newest first, so row and tab can't disagree.
async fn recently_added_album_ids(db: &DbPool) -> Result<Vec<i64>, AppError> {
    let mut ids =
        entity_keyset::album_ids(db, AlbumSort::DateAdded, SortDir::Desc, &Needle::default())
            .await?;
    ids.truncate(usize::from(CARDS_PER_ROW));
    Ok(ids)
}

async fn albums(db: &DbPool, ids: Vec<i64>) -> Result<HomeCards, AppError> {
    queries::album::get_albums_by_ids(db, ids).await.map(HomeCards::Albums)
}

async fn tracks(db: &DbPool, ids: Vec<i64>) -> Result<HomeCards, AppError> {
    queries::track::get_most_played_by_ids(db, ids).await.map(HomeCards::Tracks)
}
