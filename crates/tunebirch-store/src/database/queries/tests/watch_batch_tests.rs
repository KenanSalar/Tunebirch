//! Which branch a watcher event takes, and what each one is allowed to write.
//!
//! Two threads run through them. The first is *where the stored mtime comes from*: a re-point
//! writes `date_modified` but not `file_size` / `file_hash`, so it stores the mtime it is handed
//! rather than a fresh `stat`. The second is *what a move costs*. Rating, play count and favourite
//! are not derived from the file, so a batch that reads a relocation as an import loses them and
//! no rescan brings them back. These drive that decision directly, with nothing on disk; the
//! reconcile task's own tests drive it against real bytes, because a delete and a create only meet
//! at that level.

use std::path::Path;

use tempfile::TempDir;

use super::*;
use crate::database::queries::fixtures::{
    execute, fetch_one, insert_tagged_track, insert_test_track, keep_out, set_test_artwork,
};
use crate::database::{queries, sql};
use tunebirch_media::fixtures::make_test_metadata;

/// An mtime no file on disk can have, so a value that reaches the row proves it
/// came from what the handler was handed and not from a fresh `stat`.
const SENTINEL_MTIME: &str = "2001-02-03T04:05:06+00:00";

/// A pool with `dir` registered as the one library folder, so `find_folder_for_path` answers
/// for everything under it and refuses everything beside it.
async fn seed_folder(dir: &Path) -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, &dir.to_string_lossy(), true).await?;
    Ok(db)
}

/// [`seed_folder`] plus one track row at `<dir>/from.mp3` — the row a rename has to re-point.
/// Its `file_hash` is `make_test_metadata("Before")`'s, which is what lets a test collide with
/// it by hash without putting a byte on disk.
async fn seed_folder_with_track(dir: &Path) -> Result<(DbPool, i64), AppError> {
    let db = seed_folder(dir).await?;

    // Joined, not interpolated: the handlers look the row up by the path `Path::join` gives
    // them, so a hand-spelled `/` seeds a row Windows can never match.
    let from = dir.join("from.mp3").to_string_lossy().into_owned();
    let id = insert_test_track(&db, &from, "Before", "Artist A", "Album One", "Rock").await?;
    Ok((db, id))
}

/// Read back the columns a re-point is allowed to touch.
async fn track_location(db: &DbPool, id: i64) -> Result<(String, Option<String>), AppError> {
    db.read(move |conn| {
        sql::fetch_one(conn, "SELECT file_path, date_modified FROM tracks WHERE id = ?", (id,))
    })
    .await
}

async fn track_hash(db: &DbPool, id: i64) -> Result<Option<String>, AppError> {
    db.read(move |conn| sql::fetch_one(conn, "SELECT file_hash FROM tracks WHERE id = ?", (id,)))
        .await
}

async fn track_id_at(db: &DbPool, path: &Path) -> Result<Option<i64>, AppError> {
    let path = path.to_string_lossy().into_owned();
    db.read(move |conn| {
        sql::fetch_optional(conn, "SELECT id FROM tracks WHERE file_path = ?", (path,))
    })
    .await
}

async fn track_count(db: &DbPool) -> Result<i64, AppError> {
    db.read(|conn| sql::fetch_one(conn, "SELECT COUNT(*) FROM tracks", ())).await
}

async fn rating_at(db: &DbPool, path: &Path) -> Result<i32, AppError> {
    let path = path.to_string_lossy().into_owned();
    db.read(move |conn| {
        sql::fetch_one(conn, "SELECT rating FROM tracks WHERE file_path = ?", (path,))
    })
    .await
}

/// A track at `path` with [`bytes_of`] `title`, its rating standing for the history a row keeps.
async fn seed_rated(db: &DbPool, path: &Path, title: &str, stars: i32) -> Result<(), AppError> {
    let id = insert_test_track(db, &spelled(path), title, "Artist A", "Album One", "Rock").await?;
    queries::track::set_rating(db, &[id], stars).await?;
    Ok(())
}

fn bytes_of(title: &str) -> String {
    make_test_metadata(title).file_hash
}

/// The rating and hash at `path`: whose history the row carries, and whose bytes.
async fn row_at(db: &DbPool, path: &Path) -> Result<(i32, String), AppError> {
    let path = spelled(path);
    db.read(move |conn| {
        sql::fetch_one(conn, "SELECT rating, file_hash FROM tracks WHERE file_path = ?", (path,))
    })
    .await
}

/// A rename that leaves [`bytes_of`] `title` at `to`.
fn renamed(from: &Path, to: &Path, title: &str) -> WatchedChange {
    WatchedChange::Renamed {
        from: from.to_path_buf(),
        to: to.to_path_buf(),
        meta: Some(make_test_metadata(title)),
        date_modified: None,
    }
}

/// A batch whose one move candidate is the row `id`, last seen at `vanished`.
fn batch_with_candidate(hash: &str, id: i64, vanished: &Path) -> Batch {
    let candidate = (id, vanished.to_string_lossy().into_owned());
    let mut moved = MoveCandidates::default();
    moved.tracks.insert(hash.to_owned(), vec![candidate]);
    Batch { moved, ..Batch::default() }
}

#[tokio::test]
async fn a_rename_stores_the_mtime_it_is_handed() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, id) = seed_folder_with_track(tmp.path()).await?;

    let to = tmp.path().join("to.mp3");
    std::fs::write(&to, b"audio")?;

    // The file on disk was just written, so its real mtime is ~now. If the
    // handler re-`stat`s instead of storing what it was handed, the row gets that.
    let from = tmp.path().join("from.mp3");
    let changed = db
        .transaction({
            let to = to.clone();
            move |tx| {
                handle_renamed(
                    tx,
                    &from,
                    &to,
                    Some(&make_test_metadata("Before")),
                    Some(SENTINEL_MTIME),
                    &mut Batch::default(),
                )
            }
        })
        .await?;

    assert!(changed, "an existing row at `from` must be re-pointed");

    let (path, date_modified) = track_location(&db, id).await?;
    assert_eq!(path, to.to_string_lossy());
    assert_eq!(
        date_modified.as_deref(),
        Some(SENTINEL_MTIME),
        "the mtime must be the one the batch carried, not a second stat"
    );
    Ok(())
}

#[tokio::test]
async fn a_created_file_inside_a_library_folder_lands_as_a_row() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;

    let path = tmp.path().join("new.mp3");
    let changed = db
        .transaction({
            let path = path.clone();
            move |tx| handle_written(tx, &path, &make_test_metadata("New"), &mut Batch::default())
        })
        .await?;

    assert!(changed);
    assert!(track_id_at(&db, &path).await?.is_some());
    Ok(())
}

/// A file moved over a track's arrives as a create, and one saved through a temporary file as a
/// rename from a name the library doesn't know.
#[tokio::test]
async fn a_file_moved_or_saved_over_a_track_is_read_into_its_row() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let song = tmp.path().join("song.mp3");
    let moved = WatchedChange::Created { path: song.clone(), meta: make_test_metadata("New") };
    let saved = renamed(&tmp.path().join("song.tmp"), &song, "New");

    for (arrival, change) in [("moved", moved), ("saved", saved)] {
        let db = seed_folder(tmp.path()).await?;
        seed_rated(&db, &song, "Old", 4).await?;

        apply_watch_batch(&db, vec![change]).await?;

        assert_eq!(row_at(&db, &song).await?, (4, bytes_of("New")), "{arrival}");
    }
    Ok(())
}

/// The read finds the cover beside the file, which a write would put in the picked one's place.
#[tokio::test]
async fn a_file_whose_bytes_the_row_holds_keeps_its_picked_cover() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (path, to) = (tmp.path().join("from.mp3"), tmp.path().join("to.mp3"));
    let mut meta = make_test_metadata("Before");
    meta.artwork_path = Some("/art/beside.jpg".to_owned());
    let reports = [
        ("created", WatchedChange::Created { path: path.clone(), meta: meta.clone() }),
        ("modified", WatchedChange::Modified { path: path.clone(), meta: meta.clone() }),
        (
            "renamed",
            WatchedChange::Renamed { from: path, to, meta: Some(meta), date_modified: None },
        ),
    ];

    for (report, change) in reports {
        let (db, id) = seed_folder_with_track(tmp.path()).await?;
        set_test_artwork(&db, id, "/art/picked.jpg").await?;

        apply_watch_batch(&db, vec![change]).await?;

        let cover: Option<String> = fetch_one(&db, "SELECT artwork_path FROM tracks").await?;
        assert_eq!(cover.as_deref(), Some("/art/picked.jpg"), "{report}");
    }
    Ok(())
}

/// The album has a cover column of its own, which no write to its tracks reaches.
#[tokio::test]
async fn a_track_rewritten_with_a_new_cover_hands_it_to_its_album() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let song = tmp.path().join("song.mp3");
    insert_tagged_track(&db, &spelled(&song), &make_test_metadata("Before")).await?;
    execute(&db, "UPDATE albums SET artwork_path = '/art/old.jpg'").await?;
    let mut rewritten = make_test_metadata("After");
    rewritten.artwork_path = Some("/art/new.jpg".to_owned());

    apply_watch_batch(&db, vec![WatchedChange::Modified { path: song, meta: rewritten }]).await?;

    let shown: Option<String> = fetch_one(&db, "SELECT artwork_path FROM albums").await?;
    assert_eq!(shown.as_deref(), Some("/art/new.jpg"));
    Ok(())
}

#[tokio::test]
async fn a_created_file_outside_every_library_folder_is_skipped() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(&tmp.path().join("music")).await?;

    let outside = tmp.path().join("elsewhere.mp3");
    let changed = db
        .transaction(move |tx| {
            handle_written(tx, &outside, &make_test_metadata("Stray"), &mut Batch::default())
        })
        .await?;

    assert!(!changed);
    assert_eq!(track_count(&db).await?, 0, "a file nobody asked us to watch is not a track");
    Ok(())
}

/// The re-point arm, and the reason the candidate is consumed: two files with identical bytes
/// can both arrive as `Created` in one batch, and only one of them is the row's new home. The
/// second has to insert.
#[tokio::test]
async fn a_created_file_matching_a_vanished_row_repoints_it_once() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, id) = seed_folder_with_track(tmp.path()).await?;

    let meta = make_test_metadata("Before");
    let mut batch = batch_with_candidate(&meta.file_hash, id, &tmp.path().join("from.mp3"));

    let moved = tmp.path().join("moved.mp3");
    let twin = tmp.path().join("twin.mp3");

    let (repointed, inserted, batch) = db
        .transaction({
            let moved = moved.clone();
            move |tx| {
                let repointed = handle_written(tx, &moved, &meta, &mut batch)?;
                let inserted = handle_written(tx, &twin, &meta, &mut batch)?;
                Ok((repointed, inserted, batch))
            }
        })
        .await?;

    assert!(repointed);
    assert!(inserted);
    assert!(batch.moved.tracks.is_empty(), "a consumed candidate must not re-point a second file");
    assert_eq!(track_id_at(&db, &moved).await?, Some(id), "the move keeps the original row");
    assert_eq!(track_count(&db).await?, 2, "the twin is a new file, not the same one again");
    Ok(())
}

/// Met in reverse id order, so each file has to find its own row, and spending one has to leave
/// the other. The rating proves it, a fresh insert having none.
#[tokio::test]
async fn each_twin_in_a_batch_takes_the_row_with_its_name() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let (old_a, old_b) =
        (tmp.path().join("old").join("a.mp3"), tmp.path().join("old").join("b.mp3"));
    let (old_a, old_b) =
        (old_a.to_string_lossy().into_owned(), old_b.to_string_lossy().into_owned());
    let first = insert_test_track(&db, &old_a, "Twin", "Artist A", "Album One", "Rock").await?;
    let second = insert_test_track(&db, &old_b, "Twin", "Artist A", "Album One", "Rock").await?;
    queries::track::set_rating(&db, &[first], 3).await?;
    queries::track::set_rating(&db, &[second], 5).await?;
    let meta = make_test_metadata("Twin");
    let mut moved = MoveCandidates::default();
    moved.tracks.insert(meta.file_hash.clone(), vec![(first, old_a), (second, old_b)]);
    let mut batch = Batch { moved, ..Batch::default() };
    let (new_a, new_b) = (tmp.path().join("a.mp3"), tmp.path().join("b.mp3"));

    db.transaction({
        let (new_a, new_b) = (new_a.clone(), new_b.clone());
        move |tx| {
            handle_written(tx, &new_b, &meta, &mut batch)?;
            handle_written(tx, &new_a, &meta, &mut batch)
        }
    })
    .await?;

    let ratings = (rating_at(&db, &new_a).await?, rating_at(&db, &new_b).await?);
    assert_eq!(ratings, (3, 5), "(a, b)");
    Ok(())
}

/// A move can land somewhere the library does not watch, and the candidate has to survive that:
/// one batch can carry several `Created` events for the same bytes, and refusing the first is
/// not a reason to import the second as a stranger.
#[tokio::test]
async fn a_move_out_of_the_watched_tree_leaves_the_candidate_alone() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let music = tmp.path().join("music");
    let (db, id) = seed_folder_with_track(&music).await?;

    let meta = make_test_metadata("Before");
    let mut batch = batch_with_candidate(&meta.file_hash, id, &music.join("from.mp3"));

    let outside = tmp.path().join("outside.mp3");
    let inside = music.join("moved.mp3");

    let (refused, still_a_candidate, repointed) = db
        .transaction({
            let inside = inside.clone();
            move |tx| {
                let refused = handle_written(tx, &outside, &meta, &mut batch)?;
                let still_a_candidate = batch.moved.tracks.contains_key(&meta.file_hash);
                let repointed = handle_written(tx, &inside, &meta, &mut batch)?;
                Ok((refused, still_a_candidate, repointed))
            }
        })
        .await?;

    assert!(!refused);
    assert!(
        still_a_candidate,
        "refusing a path outside the library must not spend the row's one chance to be found"
    );
    assert!(repointed);
    assert_eq!(track_id_at(&db, &inside).await?, Some(id));
    assert_eq!(track_count(&db).await?, 1);
    Ok(())
}

#[tokio::test]
async fn a_rename_from_outside_the_library_lands_as_a_new_row() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;

    let from = tmp.path().join("unknown.mp3");
    let to = tmp.path().join("landed.mp3");
    let meta = make_test_metadata("Fresh");

    let changed = db
        .transaction({
            let to = to.clone();
            move |tx| {
                handle_renamed(
                    tx,
                    &from,
                    &to,
                    Some(&meta),
                    meta.date_modified.as_deref(),
                    &mut Batch::default(),
                )
            }
        })
        .await?;

    assert!(changed);
    assert!(track_id_at(&db, &to).await?.is_some(), "a rename in from outside is an import");
    Ok(())
}

/// A rename out of the library is not a delete. The row is left pointing at a path that no
/// longer exists, and the folder-removal path is what retires it.
#[tokio::test]
async fn a_rename_out_of_the_library_writes_nothing() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let music = tmp.path().join("music");
    let (db, id) = seed_folder_with_track(&music).await?;

    let from = music.join("from.mp3");
    let to = tmp.path().join("outside.mp3");
    let meta = make_test_metadata("Before");

    let changed = db
        .transaction({
            let from = from.clone();
            move |tx| {
                handle_renamed(
                    tx,
                    &from,
                    &to,
                    Some(&meta),
                    meta.date_modified.as_deref(),
                    &mut Batch::default(),
                )
            }
        })
        .await?;

    assert!(!changed);
    let (path, _) = track_location(&db, id).await?;
    assert_eq!(
        path,
        from.to_string_lossy(),
        "the row stays put rather than following the file out"
    );
    Ok(())
}

#[tokio::test]
async fn a_rename_with_neither_a_row_nor_metadata_writes_nothing() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;

    let from = tmp.path().join("unknown.mp3");
    let to = tmp.path().join("gone.mp3");
    let changed = db
        .transaction(move |tx| handle_renamed(tx, &from, &to, None, None, &mut Batch::default()))
        .await?;

    assert!(!changed);
    assert_eq!(track_count(&db).await?, 0);
    Ok(())
}

/// A modify that changes the hash is a re-tag, not a move: the row keeps its identity and takes
/// the new hash, which is what stops the next scan reading it as a stranger with familiar bytes.
#[tokio::test]
async fn a_modify_rewrites_the_hash_in_place() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, id) = seed_folder_with_track(tmp.path()).await?;

    let retagged = make_test_metadata("After");
    let from = tmp.path().join("from.mp3");
    let changed = db
        .transaction({
            let retagged = retagged.clone();
            move |tx| handle_written(tx, &from, &retagged, &mut Batch::default())
        })
        .await?;

    assert!(changed);
    assert_eq!(track_count(&db).await?, 1, "a re-tag must not fork the row");
    assert_eq!(track_hash(&db, id).await?, Some(retagged.file_hash));
    Ok(())
}

/// The watcher can report a write to a file that was never scanned, so a modify owes the same
/// answer a create would have given.
#[tokio::test]
async fn a_modify_of_a_path_the_library_does_not_know_inserts_it() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let path = tmp.path().join("unscanned.mp3");
    let modified = WatchedChange::Modified { path: path.clone(), meta: make_test_metadata("Late") };

    apply_watch_batch(&db, vec![modified]).await?;

    assert!(track_id_at(&db, &path).await?.is_some());
    Ok(())
}

/// Dedup reports the two as one rename, so a re-point alone would leave the old tags.
#[tokio::test]
async fn a_track_edited_and_renamed_in_one_go_takes_its_new_tags() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let (from, to) = (tmp.path().join("from.mp3"), tmp.path().join("to.mp3"));
    seed_rated(&db, &from, "Before", 4).await?;

    apply_watch_batch(&db, vec![renamed(&from, &to, "After")]).await?;

    assert_eq!(row_at(&db, &to).await?, (4, bytes_of("After")));
    Ok(())
}

/// A twin's row already holds the bytes landing on it, yet the row at the old name has to go.
#[tokio::test]
async fn a_track_renamed_over_another_leaves_one_row_with_that_ones_history() -> Result<(), AppError>
{
    let tmp = TempDir::new()?;
    let (from, to) = (tmp.path().join("from.mp3"), tmp.path().join("to.mp3"));

    for (replaced, title) in [("another song", "Other"), ("its twin", "Moved")] {
        let db = seed_folder(tmp.path()).await?;
        seed_rated(&db, &from, "Moved", 2).await?;
        seed_rated(&db, &to, title, 5).await?;

        apply_watch_batch(&db, vec![renamed(&from, &to, "Moved")]).await?;

        assert_eq!(row_at(&db, &to).await?, (5, bytes_of("Moved")), "{replaced}");
        assert_eq!(track_id_at(&db, &from).await?, None, "{replaced}");
    }
    Ok(())
}

/// In the worst order dedup can emit: all but the last land on a row that has yet to move.
#[tokio::test]
async fn renumbered_tracks_each_keep_their_history() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let [one, two, three, four] =
        ["1.mp3", "2.mp3", "3.mp3", "4.mp3"].map(|name| tmp.path().join(name));
    seed_rated(&db, &one, "One", 1).await?;
    seed_rated(&db, &two, "Two", 2).await?;
    seed_rated(&db, &three, "Three", 3).await?;
    let renumbered = vec![
        renamed(&one, &two, "One"),
        renamed(&two, &three, "Two"),
        renamed(&three, &four, "Three"),
    ];

    apply_watch_batch(&db, renumbered).await?;

    let ratings =
        (rating_at(&db, &two).await?, rating_at(&db, &three).await?, rating_at(&db, &four).await?);
    assert_eq!(ratings, (1, 2, 3), "(2.mp3, 3.mp3, 4.mp3)");
    Ok(())
}

/// Written first, the new file would land on the row the rename has yet to carry away.
#[tokio::test]
async fn a_file_saved_where_a_renamed_track_was_gets_its_own_row() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let (song, backup) = (tmp.path().join("song.mp3"), tmp.path().join("backup.mp3"));
    seed_rated(&db, &song, "Old", 4).await?;
    let saved = WatchedChange::Created { path: song.clone(), meta: make_test_metadata("New") };

    apply_watch_batch(&db, vec![saved, renamed(&song, &backup, "Old")]).await?;

    assert_eq!(row_at(&db, &backup).await?, (4, bytes_of("Old")));
    assert_eq!(row_at(&db, &song).await?, (0, bytes_of("New")));
    Ok(())
}

/// Every path holds a file again, so no order of renames is right and no row moves.
#[tokio::test]
async fn tracks_trading_names_keep_their_rows_and_take_what_is_there() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let [one, two, three] = ["1.mp3", "2.mp3", "3.mp3"].map(|name| tmp.path().join(name));
    seed_rated(&db, &one, "One", 1).await?;
    seed_rated(&db, &two, "Two", 2).await?;
    seed_rated(&db, &three, "Three", 3).await?;
    let traded = vec![
        renamed(&one, &two, "One"),
        renamed(&two, &three, "Two"),
        renamed(&three, &one, "Three"),
    ];

    apply_watch_batch(&db, traded).await?;

    assert_eq!(row_at(&db, &one).await?, (1, bytes_of("Three")));
    assert_eq!(row_at(&db, &two).await?, (2, bytes_of("One")));
    assert_eq!(row_at(&db, &three).await?, (3, bytes_of("Two")));
    Ok(())
}

// The kept-out files go through `apply_watch_batch`, since the lift of a gone file and the read of
// the move candidates both happen there, around the handlers.

fn spelled(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

async fn kept_out_paths(db: &DbPool) -> Result<Vec<String>, AppError> {
    queries::excluded_files::paths(db).await
}

/// [`seed_folder`] with `<dir>/spare.mp3` kept out, carrying `make_test_metadata("Spare")`'s bytes.
async fn seed_kept_out(dir: &Path) -> Result<(DbPool, PathBuf), AppError> {
    let db = seed_folder(dir).await?;
    let spare = dir.join("spare.mp3");
    keep_out(&db, &spelled(&spare), &make_test_metadata("Spare").file_hash).await?;
    Ok((db, spare))
}

/// On disk, as a created file is, so it can't pass for its own move.
#[tokio::test]
async fn a_file_created_on_a_kept_out_path_stays_out() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;
    std::fs::write(&spare, b"audio")?;
    let created = WatchedChange::Created { path: spare, meta: make_test_metadata("Spare") };

    apply_watch_batch(&db, vec![created]).await?;

    assert_eq!(track_count(&db).await?, 0);
    Ok(())
}

#[tokio::test]
async fn a_kept_out_file_written_to_takes_its_new_hash() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;
    let retagged = make_test_metadata("Retagged");
    let new_hash = retagged.file_hash.clone();

    apply_watch_batch(&db, vec![WatchedChange::Modified { path: spare, meta: retagged }]).await?;

    let hashes: Vec<Option<String>> =
        db.read(|conn| sql::fetch_all(conn, "SELECT file_hash FROM excluded_files", ())).await?;
    assert_eq!(hashes, [Some(new_hash)]);
    Ok(())
}

#[tokio::test]
async fn a_kept_out_file_renamed_within_the_library_carries_its_exclusion() -> Result<(), AppError>
{
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;
    let to = tmp.path().join("renamed.mp3");
    let renamed = WatchedChange::Renamed {
        from: spare,
        to: to.clone(),
        meta: Some(make_test_metadata("Spare")),
        date_modified: None,
    };

    apply_watch_batch(&db, vec![renamed]).await?;

    assert_eq!(kept_out_paths(&db).await?, [spelled(&to)]);
    Ok(())
}

#[tokio::test]
async fn a_kept_out_file_renamed_out_of_every_library_folder_is_lifted() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(&tmp.path().join("music")).await?;
    let renamed = WatchedChange::Renamed {
        from: spare,
        to: tmp.path().join("elsewhere.mp3"),
        meta: None,
        date_modified: None,
    };

    apply_watch_batch(&db, vec![renamed]).await?;

    assert_eq!(kept_out_paths(&db).await?, [] as [String; 0]);
    Ok(())
}

#[tokio::test]
async fn a_kept_out_file_gone_from_disk_leaves_the_list() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;

    apply_watch_batch(&db, vec![WatchedChange::Removed { path: spare, gone: true }]).await?;

    assert_eq!(kept_out_paths(&db).await?, [] as [String; 0]);
    Ok(())
}

#[tokio::test]
async fn a_removal_the_kept_out_file_outlived_keeps_it_out() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;
    let removed = WatchedChange::Removed { path: spare.clone(), gone: false };

    apply_watch_batch(&db, vec![removed]).await?;

    assert_eq!(kept_out_paths(&db).await?, [spelled(&spare)]);
    Ok(())
}

#[tokio::test]
async fn a_track_renamed_onto_a_kept_out_path_lifts_the_exclusion() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, _) = seed_folder_with_track(tmp.path()).await?;
    let spare = tmp.path().join("spare.mp3");
    keep_out(&db, &spelled(&spare), "spare-bytes").await?;
    let renamed = WatchedChange::Renamed {
        from: tmp.path().join("from.mp3"),
        to: spare,
        meta: None,
        date_modified: Some(SENTINEL_MTIME.to_owned()),
    };

    apply_watch_batch(&db, vec![renamed]).await?;

    assert_eq!(kept_out_paths(&db).await?, [] as [String; 0]);
    Ok(())
}

#[tokio::test]
async fn a_kept_out_file_renamed_onto_a_tracks_path_is_lifted() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let (db, _) = seed_folder_with_track(tmp.path()).await?;
    let spare = tmp.path().join("spare.mp3");
    keep_out(&db, &spelled(&spare), "spare-bytes").await?;
    let renamed = WatchedChange::Renamed {
        from: spare,
        to: tmp.path().join("from.mp3"),
        meta: Some(make_test_metadata("Spare")),
        date_modified: None,
    };

    apply_watch_batch(&db, vec![renamed]).await?;

    assert_eq!(kept_out_paths(&db).await?, [] as [String; 0]);
    Ok(())
}

#[tokio::test]
async fn a_track_and_a_kept_out_file_swapping_names_each_stay_at_their_path() -> Result<(), AppError>
{
    let tmp = TempDir::new()?;
    let (db, spare) = seed_kept_out(tmp.path()).await?;
    let song = tmp.path().join("song.mp3");
    seed_rated(&db, &song, "Song", 4).await?;
    let swapped = vec![renamed(&song, &spare, "Song"), renamed(&spare, &song, "Spare")];

    apply_watch_batch(&db, swapped).await?;

    assert_eq!(row_at(&db, &song).await?, (4, bytes_of("Spare")));
    assert_eq!(kept_out_paths(&db).await?, [spelled(&spare)]);
    Ok(())
}

/// A folder reorganised in the file manager reaches the watcher as a create at the new path, its
/// bytes the only link to the exclusion left at the old one.
#[tokio::test]
async fn a_kept_out_file_moved_to_a_new_path_carries_its_exclusion() -> Result<(), AppError> {
    let tmp = TempDir::new()?;
    let db = seed_folder(tmp.path()).await?;
    let bytes = make_test_metadata("Spare");
    keep_out(&db, &spelled(&tmp.path().join("old").join("spare.mp3")), &bytes.file_hash).await?;
    let moved = tmp.path().join("new").join("spare.mp3");

    apply_watch_batch(&db, vec![WatchedChange::Created { path: moved.clone(), meta: bytes }])
        .await?;

    assert_eq!(kept_out_paths(&db).await?, [spelled(&moved)]);
    Ok(())
}
