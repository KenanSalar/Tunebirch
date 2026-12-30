//! The ordered ids behind every card grid, filtered and sorted in SQL.
//!
//! A grid keeps only these and fetches the cards near its viewport by id, as the track lists do
//! (`track::track_ids`). A lowercased name compares through
//! `UNICODE_LOWER`, a missing album year reads as `0`, and every arm ends in the id, so the order
//! is total. Descending reverses every key but the name under an album's date added.

use super::track::{push_folded_match, sql_direction};
use crate::database::DbPool;
use crate::database::collation::UNICODE_LOWER;
use crate::database::sql::{self, Sql};
use tunebirch_core::entities::grid_order::{AlbumSort, ArtistSort, FavoriteArtistSort, GenreSort};
use tunebirch_core::entities::track_list::SortDir;
use tunebirch_core::error::AppError;
use tunebirch_core::utils::needle::Needle;

/// One grid's rows: where they come from, which of them it lists, and what a needle matches.
struct Grid {
    id: &'static str,
    from: &'static str,
    member: Option<&'static str>,
    search: &'static str,
    year: Option<&'static str>,
    group_by: Option<&'static str>,
}

struct SortKey {
    expr: String,
    dir: SortDir,
}

const ALBUMS: Grid = Grid {
    id: "al.id",
    from: "albums al JOIN artists ar ON ar.id = al.artist_id",
    member: Some("al.track_count > 0"),
    search: "al.search_name",
    year: Some("al.year"),
    group_by: None,
};

const ARTISTS: Grid = Grid {
    id: "ar.id",
    from: "artists ar",
    member: Some("ar.track_count > 0"),
    search: "ar.search_name",
    year: None,
    group_by: None,
};

const GENRES: Grid = Grid {
    id: "g.id",
    from: "genres g",
    member: Some("g.track_count > 0"),
    search: "g.search_name",
    year: None,
    group_by: None,
};

const PLAYLISTS: Grid = Grid {
    id: "p.id",
    from: "playlists p",
    member: None,
    search: "p.search_name",
    year: None,
    group_by: None,
};

/// Every artist credited on a favourite, as many times as it has favourites until grouped.
const FAVORITE_ARTISTS: Grid = Grid {
    id: "ar.id",
    from: "artists ar \
           JOIN track_artists ta ON ta.artist_id = ar.id \
           JOIN tracks t ON t.id = ta.track_id AND t.is_favorite = TRUE",
    member: None,
    search: "ar.search_name",
    year: None,
    group_by: Some("ar.id"),
};

/// `date_added` is RFC 3339, so its text order is its time order.
const ALBUM_LAST_ADDED: &str = "(SELECT MAX(t.date_added) FROM tracks t WHERE t.album_id = al.id)";

/// The Albums grid's ids in `sort`, narrowed by `needle` to the albums whose name or artist line
/// carries it, or whose year does.
pub async fn album_ids(
    db: &DbPool,
    sort: AlbumSort,
    dir: SortDir,
    needle: &Needle,
) -> Result<Vec<i64>, AppError> {
    let keys = match sort {
        AlbumSort::Name => all_in(dir, [lowered("al.name")]),
        AlbumSort::Year => all_in(dir, ["COALESCE(al.year, 0)".to_owned(), lowered("al.name")]),
        AlbumSort::Artist => {
            all_in(dir, [lowered("COALESCE(al.artist_credit, ar.name)"), lowered("al.name")])
        }
        AlbumSort::DateAdded => vec![
            SortKey { expr: ALBUM_LAST_ADDED.to_owned(), dir },
            SortKey { expr: lowered("al.name"), dir: SortDir::Asc },
        ],
    };
    ids(db, &ALBUMS, needle, &keys, dir).await
}

/// The Artists grid's ids in `sort`, narrowed by `needle` to the artists whose name or sort name
/// carries it.
pub async fn artist_ids(
    db: &DbPool,
    sort: ArtistSort,
    dir: SortDir,
    needle: &Needle,
) -> Result<Vec<i64>, AppError> {
    let keys = match sort {
        ArtistSort::Name => all_in(dir, [lowered("ar.name")]),
        ArtistSort::TrackCount => all_in(dir, ["ar.track_count".to_owned(), lowered("ar.name")]),
        ArtistSort::AlbumCount => all_in(dir, ["ar.album_count".to_owned(), lowered("ar.name")]),
    };
    ids(db, &ARTISTS, needle, &keys, dir).await
}

/// The Genres grid's ids in `sort`, narrowed by `needle`.
pub async fn genre_ids(
    db: &DbPool,
    sort: GenreSort,
    dir: SortDir,
    needle: &Needle,
) -> Result<Vec<i64>, AppError> {
    let keys = match sort {
        GenreSort::Name => all_in(dir, [lowered("g.name")]),
        GenreSort::TrackCount => all_in(dir, ["g.track_count".to_owned(), lowered("g.name")]),
        GenreSort::Duration => all_in(dir, ["g.total_duration_ms".to_owned(), lowered("g.name")]),
    };
    ids(db, &GENRES, needle, &keys, dir).await
}

/// The Playlists grid's ids, newest change first, narrowed by `needle`. `updated_at` is
/// RFC 3339, so its text order is its time order.
pub async fn playlist_ids(db: &DbPool, needle: &Needle) -> Result<Vec<i64>, AppError> {
    let keys = all_in(SortDir::Desc, ["p.updated_at".to_owned()]);
    ids(db, &PLAYLISTS, needle, &keys, SortDir::Desc).await
}

/// Favorites' Favorite Artists ids in `sort`, narrowed by `needle` as the Artists grid is.
pub async fn favorite_artist_ids(
    db: &DbPool,
    sort: FavoriteArtistSort,
    dir: SortDir,
    needle: &Needle,
) -> Result<Vec<i64>, AppError> {
    let keys = match sort {
        FavoriteArtistSort::FavoriteCount => {
            all_in(dir, ["COUNT(DISTINCT t.id)".to_owned(), lowered("ar.name")])
        }
        FavoriteArtistSort::Name => all_in(dir, [lowered("ar.name")]),
    };
    ids(db, &FAVORITE_ARTISTS, needle, &keys, dir).await
}

/// How many albums the Albums grid lists unfiltered.
pub async fn album_count(db: &DbPool) -> Result<i64, AppError> {
    count(db, "SELECT COUNT(*) FROM albums WHERE track_count > 0").await
}

/// How many artists the Artists grid lists unfiltered.
pub async fn artist_count(db: &DbPool) -> Result<i64, AppError> {
    count(db, "SELECT COUNT(*) FROM artists WHERE track_count > 0").await
}

/// How many genres the Genres grid lists unfiltered.
pub async fn genre_count(db: &DbPool) -> Result<i64, AppError> {
    count(db, "SELECT COUNT(*) FROM genres WHERE track_count > 0").await
}

/// How many playlists there are, smart ones included.
pub async fn playlist_count(db: &DbPool) -> Result<i64, AppError> {
    count(db, "SELECT COUNT(*) FROM playlists").await
}

/// How many playlists take tracks by hand, a smart one's coming from its rules.
pub async fn regular_playlist_count(db: &DbPool) -> Result<i64, AppError> {
    count(db, "SELECT COUNT(*) FROM playlists WHERE is_smart = FALSE").await
}

/// How many artists are credited on a favourite.
pub async fn favorite_artist_count(db: &DbPool) -> Result<i64, AppError> {
    count(
        db,
        "SELECT COUNT(DISTINCT ta.artist_id) FROM track_artists ta \
         JOIN tracks t ON t.id = ta.track_id AND t.is_favorite = TRUE",
    )
    .await
}

async fn count(db: &DbPool, statement: &'static str) -> Result<i64, AppError> {
    db.read(move |conn| sql::fetch_one(conn, statement, ())).await
}

/// `grid`'s ids that `needle` matches, ordered by `keys` then the id in `dir`.
async fn ids(
    db: &DbPool,
    grid: &Grid,
    needle: &Needle,
    keys: &[SortKey],
    dir: SortDir,
) -> Result<Vec<i64>, AppError> {
    let mut sql = Sql::new("SELECT ");
    sql.push(grid.id).push(" AS id FROM ").push(grid.from);
    if let Some(member) = grid.member {
        sql.push(" WHERE ").push(member);
    }
    if !needle.is_empty() {
        sql.push(if grid.member.is_some() { " AND " } else { " WHERE " });
        push_folded_match(&mut sql, needle, grid.search, grid.year);
    }
    if let Some(group_by) = grid.group_by {
        sql.push(" GROUP BY ").push(group_by);
    }
    sql.push(" ORDER BY ").push_vouched(&order_by(keys, grid.id, dir));
    db.read(move |conn| sql.fetch_all(conn)).await
}

fn order_by(keys: &[SortKey], id: &str, dir: SortDir) -> String {
    keys.iter()
        .map(|key| (key.expr.as_str(), key.dir))
        .chain([(id, dir)])
        .map(|(expr, dir)| format!("{expr} {}", sql_direction(dir)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Keys that all turn round with the grid.
fn all_in<const N: usize>(dir: SortDir, exprs: [String; N]) -> Vec<SortKey> {
    exprs.into_iter().map(|expr| SortKey { expr, dir }).collect()
}

/// A name compared the way `to_lowercase()` compares it.
fn lowered(column: &str) -> String {
    format!("{column} COLLATE {UNICODE_LOWER}")
}

#[cfg(test)]
#[path = "tests/entity_keyset_tests.rs"]
mod tests;
