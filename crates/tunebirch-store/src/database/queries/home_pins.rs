//! The Home page's pins, in the order they were made. A pin goes with what it names, and moves along
//! with a rename through the triggers its migration argues.

use std::collections::HashMap;

use rusqlite::Transaction;

use crate::database::sql::{self, Sql};
use crate::database::{DbPool, chunked_in_query};
use tunebirch_core::entities::home::{HomePin, MAX_HOME_PINS, PinOutcome};
use tunebirch_core::error::AppError;

/// A pin's album, artist and playlist, of which its `CHECK` leaves one set.
type PinRow = (Option<i64>, Option<i64>, Option<i64>);

pub async fn list(db: &DbPool) -> Result<Vec<HomePin>, AppError> {
    let rows: Vec<PinRow> = db
        .read(|conn| {
            sql::fetch_all(
                conn,
                "SELECT album_id, artist_id, playlist_id FROM home_pins ORDER BY id",
                (),
            )
        })
        .await?;
    let pins = rows.into_iter().filter_map(|(album, artist, playlist)| {
        album
            .map(HomePin::Album)
            .or(artist.map(HomePin::Artist))
            .or(playlist.map(HomePin::Playlist))
    });
    Ok(pins.collect())
}

/// Pins `pin` after the others. One pinned already keeps its place, and one whose album, artist or
/// playlist is gone is skipped rather than failing the foreign key.
pub async fn pin(db: &DbPool, pin: HomePin) -> Result<PinOutcome, AppError> {
    let Target { table, column, id } = Target::of(pin);
    let already_pinned =
        by_id(format!("SELECT EXISTS (SELECT 1 FROM home_pins WHERE {column} = ?)"), id);
    let insert =
        by_id(format!("INSERT INTO home_pins ({column}) SELECT id FROM {table} WHERE id = ?"), id);
    db.transaction(move |tx| {
        if already_pinned.fetch_one(tx)? {
            return Ok(PinOutcome::Pinned);
        }
        if is_full(tx)? {
            return Ok(PinOutcome::Full);
        }
        insert.execute(tx)?;
        Ok(PinOutcome::Pinned)
    })
    .await
}

pub async fn unpin(db: &DbPool, pin: HomePin) -> Result<(), AppError> {
    let Target { column, id, .. } = Target::of(pin);
    let delete = by_id(format!("DELETE FROM home_pins WHERE {column} = ?"), id);
    db.write(move |conn| delete.execute(conn)).await?;
    Ok(())
}

fn by_id(statement: String, id: i64) -> Sql {
    let mut sql = Sql::vouched(statement);
    sql.bind(id);
    sql
}

/// The id of the pin on each of `playlist_ids` that has one, for a delete to hold.
pub(crate) fn of_playlists(
    tx: &Transaction<'_>,
    playlist_ids: &[i64],
) -> Result<HashMap<i64, i64>, AppError> {
    let pairs: Vec<(i64, i64)> = chunked_in_query(tx, playlist_ids, |placeholders| {
        format!("SELECT playlist_id, id FROM home_pins WHERE playlist_id IN ({placeholders})")
    })?;
    Ok(pairs.into_iter().collect())
}

/// Puts a deleted playlist's pin back under its own id, which is its place, unless the page has
/// filled up since.
pub(crate) fn restore_on_playlist(
    tx: &Transaction<'_>,
    pin_id: i64,
    playlist_id: i64,
) -> Result<(), AppError> {
    if !is_full(tx)? {
        sql::execute(
            tx,
            "INSERT INTO home_pins (id, playlist_id) VALUES (?, ?)",
            (pin_id, playlist_id),
        )?;
    }
    Ok(())
}

/// Counts the pins on show. An artist can outlive their last song as a composer or an album artist,
/// and a pin the page leaves out can't be unpinned to make room.
fn is_full(tx: &Transaction<'_>) -> Result<bool, AppError> {
    let shown: i64 = sql::fetch_one(
        tx,
        "SELECT COUNT(*) FROM home_pins p
         WHERE p.playlist_id IS NOT NULL
            OR EXISTS (SELECT 1 FROM album_stats WHERE id = p.album_id)
            OR EXISTS (SELECT 1 FROM artist_stats WHERE id = p.artist_id)",
        (),
    )?;
    Ok(shown >= MAX_HOME_PINS)
}

/// Where a pin's kind is kept: the table it names a row of, and its column in `home_pins`.
struct Target {
    table: &'static str,
    column: &'static str,
    id: i64,
}

impl Target {
    fn of(pin: HomePin) -> Self {
        match pin {
            HomePin::Album(id) => Self { table: "albums", column: "album_id", id },
            HomePin::Artist(id) => Self { table: "artists", column: "artist_id", id },
            HomePin::Playlist(id) => Self { table: "playlists", column: "playlist_id", id },
        }
    }
}

#[cfg(test)]
#[path = "tests/home_pins_tests.rs"]
mod tests;
