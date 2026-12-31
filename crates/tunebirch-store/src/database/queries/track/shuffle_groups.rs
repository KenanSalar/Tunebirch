//! What a shuffle that orders by more than chance has to know about the songs it orders.

use std::sync::LazyLock;

use super::json_array;
use super::keyset::detail_order;
use crate::database::queries::artist::UNKNOWN_ARTIST_ID;
use crate::database::{DbPool, sql};
use tunebirch_core::entities::track_list::TrackSortField;
use tunebirch_core::error::AppError;

/// The second arm is a file opened from outside the library, which links to no artist: it takes the
/// one its tag names, or an id no artist has, shared by every such file with that tag. It asks for
/// `ids` as a set: joined, `SQLite` parses the whole array again for each of those files.
const CREDITED_ARTISTS: &str = "\
    SELECT ta.track_id, ta.artist_id \
    FROM json_each(?1) queued JOIN track_artists ta ON ta.track_id = queued.value \
    WHERE ta.artist_id <> ?2 \
    UNION ALL \
    SELECT t.id, COALESCE(a.id, -MIN(t.id) OVER (PARTITION BY t.artist COLLATE NOCASE)) \
    FROM tracks t LEFT JOIN artists a ON a.name = t.artist \
    WHERE t.artist_id IS NULL AND t.id IN (SELECT value FROM json_each(?1)) \
      AND t.artist <> '' AND a.id IS NOT ?2";

/// `(track, artist)` for every artist `ids` credit, in no set order and possibly repeated. A track
/// without an artist tag has no pair, Unknown Artist being nobody to keep apart.
pub async fn credited_artists(db: &DbPool, ids: &[i64]) -> Result<Vec<(i64, i64)>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids = json_array(ids);
    db.read(move |conn| sql::fetch_all(conn, CREDITED_ARTISTS, (ids, UNKNOWN_ARTIST_ID))).await
}

static LIBRARY_ALBUMS: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT t.album_id, t.id FROM tracks t \
         WHERE t.album_id IS NOT NULL AND t.id IN (SELECT value FROM json_each(?1)) \
         ORDER BY t.album_id, {order}",
        order = detail_order(TrackSortField::TrackNumber),
    )
});

/// Files opened from outside the library, which link to no album: grouped by their album and album
/// artist tags, under an id no album has. Without an album artist the folder stands in, since the
/// track's own artist would split an album at each guest.
static OUTSIDE_ALBUMS: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT -MIN(t.id) OVER ( \
             PARTITION BY t.album COLLATE NOCASE, NULLIF(t.album_artist, '') COLLATE NOCASE, \
                          IIF(t.album_artist <> '', NULL, t.folder_id) \
         ) AS album_group, t.id FROM tracks t \
         WHERE t.album_id IS NULL AND t.album <> '' \
           AND t.id IN (SELECT value FROM json_each(?1)) \
         ORDER BY album_group, {order}",
        order = detail_order(TrackSortField::TrackNumber),
    )
});

/// `(album, track)` for every one of `ids` on an album, an album's tracks together and in the order
/// its page defaults to.
pub async fn albums_in_order(db: &DbPool, ids: &[i64]) -> Result<Vec<(i64, i64)>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids = json_array(ids);
    db.read(move |conn| {
        let mut albums = sql::fetch_all(conn, LIBRARY_ALBUMS.as_str(), (ids.as_str(),))?;
        albums.extend(sql::fetch_all::<(i64, i64)>(conn, OUTSIDE_ALBUMS.as_str(), (ids,))?);
        Ok(albums)
    })
    .await
}

#[cfg(test)]
#[path = "../tests/shuffle_groups_tests.rs"]
mod tests;
