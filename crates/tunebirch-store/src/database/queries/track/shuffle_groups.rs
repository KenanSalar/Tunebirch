//! What a shuffle that orders by more than chance has to know about the songs it orders.

use super::json_array;
use crate::database::queries::artist::UNKNOWN_ARTIST_ID;
use crate::database::{DbPool, sql};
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
