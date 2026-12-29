//! What each row of the Home page holds, and the user's pins above them.

use jiff::{Timestamp, ZonedDateTime, civil};

use super::smart_playlists;
use crate::state::AppState;
use tunebirch_core::entities::album::AlbumStats;
use tunebirch_core::entities::artist::ArtistStats;
use tunebirch_core::entities::grid_order::AlbumSort;
use tunebirch_core::entities::home::{HomePin, HomeRow, PinOutcome};
use tunebirch_core::entities::playlist::PlaylistStats;
use tunebirch_core::entities::track::MostPlayedFavorite;
use tunebirch_core::entities::track_list::{SortDir, TrackListScope};
use tunebirch_core::error::AppError;
use tunebirch_core::utils::needle::Needle;
use tunebirch_core::utils::{days_before, rfc3339};
use tunebirch_store::database::queries::entity_keyset;
use tunebirch_store::database::{DbPool, queries};

/// The most cards a row of albums holds.
pub const ALBUMS_PER_ROW: u8 = 15;

/// The most cards a row of songs holds.
const SONGS_PER_ROW: u8 = 16;

/// The plays a song needs to rank among the most played, a first one saying nothing about it.
const MOST_PLAYED_MIN_PLAYS: i64 = 2;

/// How long a favorite goes unplayed before it counts as forgotten.
const FORGOTTEN_AFTER_DAYS: i64 = 30;

/// How long an album goes unplayed before it is one to rediscover.
const REDISCOVER_AFTER_DAYS: i64 = 180;

/// One row's cards, in the order it shows them.
pub enum HomeCards {
    Albums(Vec<AlbumStats>),
    Tracks(Vec<MostPlayedFavorite>),
}

pub async fn cards(db: &DbPool, row: HomeRow) -> Result<HomeCards, AppError> {
    match row {
        HomeRow::JumpBackIn => {
            let limit = i64::from(ALBUMS_PER_ROW);
            albums(db, queries::album::last_played_album_ids(db, limit).await?).await
        }
        HomeRow::RecentlyAdded => albums(db, recently_added_album_ids(db).await?).await,
        HomeRow::Rediscover => {
            let now = ZonedDateTime::now();
            // From the day's start: an album coming due mid-day could push another out of the row.
            let today = now.start_of_day().unwrap_or(now);
            let cutoff = cutoff(today.timestamp(), REDISCOVER_AFTER_DAYS);
            let due = queries::album::album_ids_unplayed_since(db, cutoff).await?;
            albums(db, pick_of_day(due, today.date())).await
        }
        HomeRow::MostPlayed => {
            let limit = i64::from(SONGS_PER_ROW);
            let ids = queries::track::most_played_head(db, MOST_PLAYED_MIN_PLAYS, limit).await?;
            tracks(db, ids).await
        }
        HomeRow::ForgottenFavorites => {
            let limit = i64::from(SONGS_PER_ROW);
            let cutoff = cutoff(Timestamp::now(), FORGOTTEN_AFTER_DAYS);
            tracks(db, queries::track::forgotten_favorite_ids(db, cutoff, limit).await?).await
        }
    }
}

/// What a pin names, as its tile shows it.
pub enum PinnedCard {
    Album(AlbumStats),
    Artist(ArtistStats),
    Playlist(PlaylistStats),
}

/// The pins in the order they were made, one read each, [`MAX_HOME_PINS`] being few. An album or
/// artist left with no song is in no grid, so its pin shows nowhere either.
///
/// [`MAX_HOME_PINS`]: tunebirch_core::entities::home::MAX_HOME_PINS
pub async fn pins(db: &DbPool) -> Result<Vec<PinnedCard>, AppError> {
    let mut cards = Vec::new();
    for pin in queries::home_pins::list(db).await? {
        cards.extend(pinned_card(db, pin).await?);
    }
    Ok(cards)
}

async fn pinned_card(db: &DbPool, pin: HomePin) -> Result<Option<PinnedCard>, AppError> {
    Ok(match pin {
        HomePin::Album(id) => {
            queries::album::get_albums_by_ids(db, vec![id]).await?.pop().map(PinnedCard::Album)
        }
        HomePin::Artist(id) => {
            queries::artist::get_artists_by_ids(db, vec![id]).await?.pop().map(PinnedCard::Artist)
        }
        HomePin::Playlist(id) => {
            let mut found = queries::playlist::get_playlists_by_ids(db, vec![id]).await?.pop();
            if let Some(playlist) = &mut found {
                smart_playlists::fill_automatic_thumbnail(db, playlist).await;
            }
            found.map(PinnedCard::Playlist)
        }
    })
}

pub async fn pin(state: &AppState, pin: HomePin) -> Result<PinOutcome, AppError> {
    let outcome = queries::home_pins::pin(&state.db, pin).await?;
    if outcome == PinOutcome::Pinned {
        state.home_pins_changed.bump();
    }
    Ok(outcome)
}

pub async fn unpin(state: &AppState, pin: HomePin) -> Result<(), AppError> {
    queries::home_pins::unpin(&state.db, pin).await?;
    state.home_pins_changed.bump();
    Ok(())
}

/// Why the page has no card to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyReason {
    /// The library holds no track at all.
    NoLibrary,
    NothingPlayed,
    /// Every row is hidden or empty, and neither of the others is sure to be why.
    NoRows,
}

/// Why none of `rows`, the ones Settings leaves on, has a card.
pub async fn why_empty(db: &DbPool, rows: &[HomeRow]) -> Result<EmptyReason, AppError> {
    if rows.is_empty() {
        return Ok(EmptyReason::NoRows);
    }
    let library = queries::track::scope_facts(db, TrackListScope::Library).await?;
    if library.tracks == 0 {
        return Ok(EmptyReason::NoLibrary);
    }
    // The one row a first play fills. Without it, playing something would leave the page as it is.
    let play_would_show = rows.contains(&HomeRow::JumpBackIn);
    if play_would_show && !queries::track::anything_played(db).await? {
        return Ok(EmptyReason::NothingPlayed);
    }
    Ok(EmptyReason::NoRows)
}

/// `days` before `at`, in the spelling `last_played` is compared in.
fn cutoff(at: Timestamp, days: i64) -> String {
    rfc3339(days_before(at, days))
}

/// The head of the Albums tab sorted by date added, newest first, so row and tab can't disagree.
async fn recently_added_album_ids(db: &DbPool) -> Result<Vec<i64>, AppError> {
    let mut ids =
        entity_keyset::album_ids(db, AlbumSort::DateAdded, SortDir::Desc, &Needle::default())
            .await?;
    ids.truncate(usize::from(ALBUMS_PER_ROW));
    Ok(ids)
}

/// The albums of `due` a row shows on `day`. Each one's place hangs on itself and the day alone, so
/// one played leaves the rest in order, where a shuffle seeded by the day would move them.
fn pick_of_day(mut due: Vec<i64>, day: civil::Date) -> Vec<i64> {
    due.sort_by_cached_key(|&album_id| place_on(day, album_id));
    due.truncate(usize::from(ALBUMS_PER_ROW));
    due
}

fn place_on(day: civil::Date, album_id: i64) -> [u8; blake3::OUT_LEN] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&day.year().to_le_bytes());
    hasher.update(&day.day_of_year().to_le_bytes());
    hasher.update(&album_id.to_le_bytes());
    *hasher.finalize().as_bytes()
}

async fn albums(db: &DbPool, ids: Vec<i64>) -> Result<HomeCards, AppError> {
    queries::album::get_albums_by_ids(db, ids).await.map(HomeCards::Albums)
}

async fn tracks(db: &DbPool, ids: Vec<i64>) -> Result<HomeCards, AppError> {
    queries::track::get_most_played_by_ids(db, ids).await.map(HomeCards::Tracks)
}

#[cfg(test)]
#[path = "tests/home_tests.rs"]
mod tests;
