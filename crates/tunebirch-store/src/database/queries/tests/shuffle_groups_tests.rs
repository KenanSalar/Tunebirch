//! Which songs a shuffle keeps apart as one artist's, and which it keeps together as one album,
//! for tracks in the library and for files opened from outside it.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::database::queries;
use crate::database::queries::scan::{NameCache, TrackFolder, insert_track, resolve_track_context};
use tunebirch_core::entities::artist::ArtistCredit;
use tunebirch_core::entities::scan::ExtractedMetadata;
use tunebirch_core::utils::now_rfc3339;
use tunebirch_media::fixtures::make_test_metadata;

const LIBRARY: TrackFolder = TrackFolder::Library(1);
const DOWNLOADS: TrackFolder = TrackFolder::Outside(2);
const USB_STICK: TrackFolder = TrackFolder::Outside(3);

/// An empty library beside the two outside folders.
async fn folders() -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    queries::folder::insert_folder(&db, "/downloads", false).await?;
    queries::folder::insert_folder(&db, "/usb", false).await?;
    Ok(db)
}

/// Files a track as an ingest does, linked to its artists and album only inside the library.
async fn add(db: &DbPool, folder: TrackFolder, meta: ExtractedMetadata) -> Result<i64, AppError> {
    db.transaction(move |tx| {
        let mut names = NameCache::default();
        let ids = resolve_track_context(tx, folder, &meta, &mut names)?;
        let file_name = format!("{}.flac", meta.title);
        let path = format!("/{}/{file_name}", folder.id());
        insert_track(tx, &path, &file_name, &meta, &ids, &now_rfc3339(), &mut names)
    })
    .await
}

fn by(title: &str, artist: &str) -> ExtractedMetadata {
    ExtractedMetadata { artist: ArtistCredit::from_name(artist), ..make_test_metadata(title) }
}

/// A song on `album`, credited to `artist`, the album itself to `album_artist`, empty for none.
fn on(album: &str, album_artist: &str, title: &str, artist: &str) -> ExtractedMetadata {
    ExtractedMetadata {
        album: Some(album.to_owned()).filter(|album| !album.is_empty()),
        album_artist: ArtistCredit::from_name(album_artist),
        ..by(title, artist)
    }
}

// --- credited_artists ---

/// The tracks each credited artist has among `ids`.
async fn songs_by_artist(db: &DbPool, ids: &[i64]) -> Result<BTreeSet<BTreeSet<i64>>, AppError> {
    let mut songs: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    for (track, artist) in credited_artists(db, ids).await? {
        songs.entry(artist).or_default().insert(track);
    }
    Ok(songs.into_values().collect())
}

/// By its album artist, a compilation would count as one artist's and be spread over the list.
#[tokio::test]
async fn a_song_is_credited_to_each_of_its_own_artists_and_not_its_albums() -> Result<(), AppError>
{
    let db = folders().await?;
    let duet = ExtractedMetadata {
        artist: ArtistCredit::from_tags("Lead feat. Guest", &["Lead".into(), "Guest".into()]),
        ..on("Hits", "Various Artists", "Duet", "")
    };
    let lead = add(&db, LIBRARY, on("Hits", "Various Artists", "Lead's", "Lead")).await?;
    let both = add(&db, LIBRARY, duet).await?;
    let guest = add(&db, LIBRARY, on("Hits", "Various Artists", "Guest's", "Guest")).await?;

    let songs = songs_by_artist(&db, &[lead, both, guest]).await?;

    assert_eq!(
        songs,
        BTreeSet::from([BTreeSet::from([lead, both]), BTreeSet::from([both, guest])])
    );
    Ok(())
}

/// Unknown Artist is one row every untagged song links to, so credited to it they would all be kept
/// apart as if one person sang them.
#[tokio::test]
async fn a_song_without_an_artist_is_credited_to_nobody() -> Result<(), AppError> {
    let db = folders().await?;
    let ids = [
        add(&db, LIBRARY, by("Untagged", "")).await?,
        add(&db, DOWNLOADS, by("Untagged outside", "")).await?,
        add(&db, DOWNLOADS, by("Tagged as unknown", "Unknown Artist")).await?,
    ];

    assert_eq!(credited_artists(&db, &ids).await?, [] as [(i64, i64); 0]);
    Ok(())
}

/// Such a file links to no artist, so its tag is all that says whose it is.
#[tokio::test]
async fn an_outside_file_counts_as_the_artist_its_tag_names() -> Result<(), AppError> {
    let db = folders().await?;
    let in_library = add(&db, LIBRARY, by("In the library", "Known")).await?;
    let outside = add(&db, DOWNLOADS, by("Outside", "Known")).await?;
    let stranger = add(&db, DOWNLOADS, by("Stranger's", "Stranger")).await?;
    let shouted = add(&db, USB_STICK, by("Stranger's too", "STRANGER")).await?;
    let another = add(&db, USB_STICK, by("Another's", "Another")).await?;

    let songs = songs_by_artist(&db, &[in_library, outside, stranger, shouted, another]).await?;

    assert_eq!(
        songs,
        BTreeSet::from([
            BTreeSet::from([in_library, outside]),
            BTreeSet::from([stranger, shouted]),
            BTreeSet::from([another]),
        ])
    );
    Ok(())
}

// --- albums_in_order ---

/// The albums `ids` are on, each its tracks in the order they play.
async fn albums(db: &DbPool, ids: &[i64]) -> Result<BTreeSet<Vec<i64>>, AppError> {
    let tracks = albums_in_order(db, ids).await?;
    let albums = tracks.chunk_by(|(album, _), (next, _)| album == next);
    Ok(albums.map(|album| album.iter().map(|&(_, track)| track).collect()).collect())
}

/// An untagged disc counts as the first and an untagged number goes last on its disc, as the album
/// page lists them.
#[tokio::test]
async fn an_albums_songs_come_disc_by_disc_and_an_unnumbered_one_last() -> Result<(), AppError> {
    let db = folders().await?;
    let numbered = |title: &str, disc_number, track_number| ExtractedMetadata {
        disc_number,
        track_number,
        ..on("Double", "Artist", title, "Artist")
    };
    let second_disc = add(&db, LIBRARY, numbered("a", Some(2), Some(1))).await?;
    let unnumbered = add(&db, LIBRARY, numbered("b", None, None)).await?;
    let second = add(&db, LIBRARY, numbered("c", Some(1), Some(2))).await?;
    let first = add(&db, LIBRARY, numbered("d", None, Some(1))).await?;

    let albums = albums(&db, &[second_disc, unnumbered, second, first]).await?;

    assert_eq!(albums, BTreeSet::from([vec![first, second, unnumbered, second_disc]]));
    Ok(())
}

#[tokio::test]
async fn albums_are_told_apart_as_their_pages_are() -> Result<(), AppError> {
    let db = folders().await?;
    let hers = add(&db, LIBRARY, on("Greatest Hits", "Her", "a", "Her")).await?;
    let his = add(&db, LIBRARY, on("Greatest Hits", "Him", "b", "Him")).await?;
    let opener = add(&db, LIBRARY, on("Sampler", "Various Artists", "c", "Her")).await?;
    let closer = add(&db, LIBRARY, on("Sampler", "Various Artists", "d", "Him")).await?;
    let on_no_album = add(&db, LIBRARY, on("", "", "e", "Her")).await?;

    let albums = albums(&db, &[hers, his, opener, closer, on_no_album]).await?;

    assert_eq!(albums, BTreeSet::from([vec![hers], vec![his], vec![opener, closer]]));
    Ok(())
}

/// The track's own artist would split an album at each guest, so without an album artist the folder
/// stands in.
#[tokio::test]
async fn an_outside_album_goes_by_its_album_artist_or_else_its_folder() -> Result<(), AppError> {
    let db = folders().await?;
    let disc_one = add(&db, DOWNLOADS, on("Mix", "Host", "a", "Host")).await?;
    let disc_two = add(&db, USB_STICK, on("MIX", "HOST", "b", "Host feat. Guest")).await?;
    let opener = add(&db, DOWNLOADS, on("Mix", "", "c", "Host")).await?;
    let with_guest = add(&db, DOWNLOADS, on("Mix", "", "d", "Host feat. Guest")).await?;
    let elsewhere = add(&db, USB_STICK, on("Mix", "", "e", "Host")).await?;
    let on_no_album = add(&db, DOWNLOADS, on("", "", "f", "Host")).await?;

    let ids = [disc_one, disc_two, opener, with_guest, elsewhere, on_no_album];
    let albums = albums(&db, &ids).await?;

    assert_eq!(
        albums,
        BTreeSet::from([vec![disc_one, disc_two], vec![opener, with_guest], vec![elsewhere]])
    );
    Ok(())
}
