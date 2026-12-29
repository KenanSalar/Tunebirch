use crate::database::queries::fixtures::*;
use crate::database::{DbPool, queries, sql};
use tunebirch_core::entities::scan::{ExtractedMetadata, ReleaseTags};
use tunebirch_core::entities::tags::ClearedReleaseTags;
use tunebirch_core::error::AppError;
use tunebirch_media::fixtures::make_test_metadata;

#[tokio::test]
async fn the_albums_grid_lists_every_album_by_name() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let albums = listed_albums(&db).await?;
    assert_eq!(albums.len(), 2); // "Album One" and "Album Two"
    // Sorted by name — "Album One" before "Album Two"
    assert_eq!(albums[0].name, "Album One");
    assert_eq!(albums[1].name, "Album Two");
    Ok(())
}

#[tokio::test]
async fn get_album_by_id_happy_path() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let albums = listed_albums(&db).await?;
    let found = queries::album::get_album_by_id(&db, albums[0].id).await?;
    assert_eq!(found.name, albums[0].name);
    Ok(())
}

#[tokio::test]
async fn get_album_by_id_not_found() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let result = queries::album::get_album_by_id(&db, 99999).await;
    assert!(result.is_err());
    Ok(())
}

#[tokio::test]
async fn get_albums_by_artist() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let artist_id: i64 = db
        .read(|conn| sql::fetch_one(conn, "SELECT id FROM artists WHERE name = 'Artist A'", ()))
        .await?;
    let albums = queries::album::get_albums_by_artist(&db, artist_id).await?;
    assert_eq!(albums.len(), 1);
    assert_eq!(albums[0].name, "Album One");
    Ok(())
}

#[tokio::test]
async fn an_album_card_counts_its_tracks() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let albums = listed_albums(&db).await?;
    // "Album One" has 2 tracks (track1 + track3), "Album Two" has 1
    let one = albums
        .iter()
        .find(|a| a.name == "Album One")
        .ok_or_else(|| AppError::validation_msg("Album One missing"))?;
    let two = albums
        .iter()
        .find(|a| a.name == "Album Two")
        .ok_or_else(|| AppError::validation_msg("Album Two missing"))?;
    assert_eq!(one.track_count, 2);
    assert_eq!(two.track_count, 1);
    Ok(())
}

#[tokio::test]
async fn set_album_artwork_replaces_existing_cover() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    let album_id: i64 = db
        .read(|conn| sql::fetch_one(conn, "SELECT id FROM albums WHERE name = 'Album One'", ()))
        .await?;

    db.write(move |conn| {
        sql::execute(
            conn,
            "UPDATE albums SET artwork_path = ? WHERE id = ?",
            ("/covers/old.jpg", album_id),
        )
    })
    .await?;

    db.transaction(move |tx| {
        queries::album::set_album_artwork(tx, &[album_id], Some("/covers/new.jpg"))
    })
    .await?;

    let art: Option<String> = db
        .read(move |conn| {
            sql::fetch_one(conn, "SELECT artwork_path FROM albums WHERE id = ?", (album_id,))
        })
        .await?;
    assert_eq!(art.as_deref(), Some("/covers/new.jpg"));
    Ok(())
}

#[tokio::test]
async fn prune_orphans_removes_emptied_album_artist_and_genre() -> Result<(), AppError> {
    let db = setup_seeded_db().await?;
    // "Album Two" / "Artist B" / genre "Pop" each have a single track (track2);
    // deleting it strands all three, while genre "Rock" (track1/track3) survives.
    let deleted = db
        .transaction(|tx| {
            let deleted = queries::scan::delete_track_by_path(tx, "/music/track2.mp3")?;
            queries::scan::prune_orphans(tx)?;
            Ok(deleted)
        })
        .await?;
    assert!(deleted);

    let albums: Vec<String> =
        db.read(|conn| sql::fetch_all(conn, "SELECT name FROM albums ORDER BY name", ())).await?;
    assert_eq!(albums, vec!["Album One".to_owned()]);

    let artist_b = artist_named(&db, "Artist B").await?;
    assert!(artist_b.is_none(), "orphaned Artist B should be pruned");

    // A still-used artist and the id-1 "unknown" default both survive.
    let artist_a = artist_named(&db, "Artist A").await?;
    assert!(artist_a.is_some());
    let unknown: Option<i64> = db
        .read(|conn| sql::fetch_optional(conn, "SELECT id FROM artists WHERE id = 1", ()))
        .await?;
    assert!(unknown.is_some(), "the id-1 unknown default must never be pruned");

    // The emptied genre is pruned; a still-used genre survives.
    let genres: Vec<String> =
        db.read(|conn| sql::fetch_all(conn, "SELECT name FROM genres ORDER BY name", ())).await?;
    assert_eq!(genres, vec!["Rock".to_owned()]);

    Ok(())
}

// === Release-level columns ===

/// A track carrying every release-level tag, so the album it seeds has something to clear.
fn released(title: &str) -> ExtractedMetadata {
    let mut meta = make_test_metadata(title);
    meta.release = ReleaseTags {
        label: Some("ECM".to_owned()),
        catalog_number: Some("ECM 1064".to_owned()),
        barcode: Some("042281100420".to_owned()),
        media: Some("CD".to_owned()),
        release_type: Some("Album".to_owned()),
        release_country: Some("DE".to_owned()),
        musicbrainz_release_group_id: None,
        is_compilation: true,
    };
    meta
}

/// The six text columns and the flag, as they sit on the row.
async fn stored_release(db: &DbPool, album_id: i64) -> Result<Release, AppError> {
    db.read(move |conn| {
        sql::fetch_one(
            conn,
            "SELECT label, catalog_number, barcode, media, release_type, release_country, \
                    is_compilation FROM albums WHERE id = ?",
            (album_id,),
        )
    })
    .await
}

async fn artist_named(db: &DbPool, name: &'static str) -> Result<Option<i64>, AppError> {
    db.read(move |conn| sql::fetch_optional(conn, "SELECT id FROM artists WHERE name = ?", (name,)))
        .await
}

type Release = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    bool,
);

async fn seed_released_album() -> Result<(DbPool, i64), AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    insert_tagged_track(&db, "/music/1.mp3", &released("One")).await?;

    let albums = listed_albums(&db).await?;
    let id = albums.first().map(|a| a.id).ok_or_else(|| missing("the seeded album"))?;
    Ok((db, id))
}

fn missing(what: &str) -> AppError {
    AppError::validation_msg(format!("missing {what}"))
}

/// **`upsert_album` structurally cannot empty one of these.** It coalesces a NULL away so a track
/// saying nothing doesn't blank what its neighbours said, so without this pass a release goes on
/// showing a label no file carries. The flag is the worse half: its upsert is an `OR`, which no
/// re-ingest can ever bring back down.
#[tokio::test]
async fn every_release_column_can_be_emptied() -> Result<(), AppError> {
    let (db, album_id) = seed_released_album().await?;
    assert_eq!(
        stored_release(&db, album_id).await?,
        (
            Some("ECM".to_owned()),
            Some("ECM 1064".to_owned()),
            Some("042281100420".to_owned()),
            Some("CD".to_owned()),
            Some("Album".to_owned()),
            Some("DE".to_owned()),
            true,
        )
    );

    db.transaction(move |tx| {
        queries::album::clear_release_tags(
            tx,
            &[album_id],
            ClearedReleaseTags {
                label: true,
                catalog_number: true,
                barcode: true,
                media: true,
                release_type: true,
                release_country: true,
                compilation: true,
            },
        )
    })
    .await?;

    assert_eq!(stored_release(&db, album_id).await?, (None, None, None, None, None, None, false));
    Ok(())
}

/// A flag left `false` leaves its column reading itself, which is what lets one statement carry
/// seven independent decisions.
#[tokio::test]
async fn a_column_the_edit_did_not_clear_keeps_its_value() -> Result<(), AppError> {
    let (db, album_id) = seed_released_album().await?;

    db.transaction(move |tx| {
        queries::album::clear_release_tags(
            tx,
            &[album_id],
            ClearedReleaseTags { label: true, ..ClearedReleaseTags::default() },
        )
    })
    .await?;

    let stored = stored_release(&db, album_id).await?;
    assert_eq!(stored.0, None, "the one column the edit named");
    assert_eq!(stored.1, Some("ECM 1064".to_owned()));
    assert!(stored.6, "the flag is not swept along with a text column");
    Ok(())
}

/// Both early returns, since each would otherwise run an `UPDATE` whose `SET` list nulls nothing
/// and whose `IN ()` matches nothing — free, but only by accident.
#[tokio::test]
async fn an_edit_that_cleared_nothing_touches_no_row() -> Result<(), AppError> {
    let (db, album_id) = seed_released_album().await?;
    let before = stored_release(&db, album_id).await?;

    db.transaction(move |tx| {
        queries::album::clear_release_tags(tx, &[album_id], ClearedReleaseTags::default())?;
        queries::album::clear_release_tags(
            tx,
            &[],
            ClearedReleaseTags { label: true, ..ClearedReleaseTags::default() },
        )
    })
    .await?;

    assert_eq!(stored_release(&db, album_id).await?, before);
    Ok(())
}

// === Home's albums, by when they were last played ===

/// A library of `songs`, each a title, its album (none where empty) and its last play.
async fn played_library(songs: &[(&str, &str, Option<&str>)]) -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    for &(title, album, last_played) in songs {
        let path = format!("/music/{title}.mp3");
        let id = insert_test_track(&db, &path, title, "Artist", album, "Rock").await?;
        let last_played = last_played.map(str::to_owned);
        db.write(move |conn| {
            sql::execute(conn, "UPDATE tracks SET last_played = ? WHERE id = ?", (last_played, id))
        })
        .await?;
    }
    Ok(db)
}

async fn album_names(db: &DbPool, ids: Vec<i64>) -> Result<Vec<String>, AppError> {
    let albums = queries::album::get_albums_by_ids(db, ids).await?;
    Ok(albums.into_iter().map(|album| album.name).collect())
}

/// `Beta` comes first by its id and by a byte-wise name, so only the name as the grids compare it
/// puts `alpha` ahead on the stamp the two share.
#[tokio::test]
async fn the_albums_played_last_go_by_the_latest_play_of_any_song() -> Result<(), AppError> {
    let db = played_library(&[
        ("One", "Beta", Some("2026-01-01T00:00:00+00:00")),
        ("Two", "Beta", Some("2026-06-01T00:00:00+00:00")),
        ("Three", "alpha", Some("2026-06-01T00:00:00+00:00")),
        ("Four", "Gamma", Some("2026-03-01T00:00:00+00:00")),
        ("Five", "Unplayed", None),
        ("Six", "", Some("2026-07-01T00:00:00+00:00")),
    ])
    .await?;
    let cases: [(i64, &[&str]); 2] = [(10, &["alpha", "Beta", "Gamma"]), (2, &["alpha", "Beta"])];

    for (limit, expected) in cases {
        let ids = queries::album::last_played_album_ids(&db, limit).await?;

        assert_eq!(album_names(&db, ids).await?, expected, "at most {limit}");
    }
    Ok(())
}

#[tokio::test]
async fn an_album_is_unplayed_since_a_cutoff_no_song_in_it_has_reached() -> Result<(), AppError> {
    const BEFORE: Option<&str> = Some("2026-05-31T23:59:59+00:00");
    const CUTOFF: &str = "2026-06-01T00:00:00+00:00";
    const AFTER: Option<&str> = Some("2026-06-01T00:00:01+00:00");
    let db = played_library(&[
        ("One", "Before", BEFORE),
        ("Two", "On it", Some(CUTOFF)),
        ("Three", "After", AFTER),
        ("Four", "Never", None),
        ("Five", "Before and after", BEFORE),
        ("Six", "Before and after", AFTER),
        ("Seven", "Before and never", BEFORE),
        ("Eight", "Before and never", None),
        ("Nine", "", BEFORE),
    ])
    .await?;

    let ids = queries::album::album_ids_unplayed_since(&db, CUTOFF.to_owned()).await?;

    let mut names = album_names(&db, ids).await?;
    names.sort_unstable();
    assert_eq!(names, ["Before", "Before and never", "Never"]);
    Ok(())
}
