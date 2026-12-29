//! Home's pins: their order and their limit, and what becomes of one when what it names is deleted,
//! renamed in the tags or brought back by an undo.

use crate::database::DbPool;
use crate::database::queries::fixtures::{execute, fetch_one, insert_tagged_track, quoted};
use crate::database::queries::scan::{
    CuePlacement, NameCache, Retag, RetaggedFile, TrackFolder, resolve_track_context,
    update_cue_track,
};
use crate::database::queries::{self, home_pins};
use tunebirch_core::entities::artist::ArtistCredit;
use tunebirch_core::entities::credits::{CreditRole, RoleCredit, RoleCredits};
use tunebirch_core::entities::cue::{CueFrames, CueSpan, CueTrack};
use tunebirch_core::entities::home::{HomePin, PinOutcome};
use tunebirch_core::entities::scan::ExtractedMetadata;
use tunebirch_core::error::AppError;
use tunebirch_media::fixtures::make_test_metadata;

/// As many pins as the page takes.
const FULL_PAGE: usize = 8;

async fn library() -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    Ok(db)
}

/// Titles name the file and seed its hash, so no two songs of one test may share one.
fn song(title: &str, artist: &str, album: &str) -> ExtractedMetadata {
    let mut meta = make_test_metadata(title);
    meta.artist = ArtistCredit::from_name(artist);
    meta.album = Some(album.to_owned());
    meta
}

fn untagged_artist(title: &str, album: &str) -> ExtractedMetadata {
    ExtractedMetadata { artist: ArtistCredit::default(), ..song(title, "", album) }
}

/// A song of Bob's with Alice as its guest.
fn alice_guesting(title: &str, album: &str) -> ExtractedMetadata {
    let credit =
        ArtistCredit::from_tags("Bob feat. Alice", &["Bob".to_owned(), "Alice".to_owned()]);
    ExtractedMetadata { artist: credit, ..song(title, "", album) }
}

fn path_of(meta: &ExtractedMetadata) -> String {
    format!("/music/{}.mp3", meta.title)
}

async fn add(db: &DbPool, meta: &ExtractedMetadata) -> Result<i64, AppError> {
    insert_tagged_track(db, &path_of(meta), meta).await
}

/// Files `track` under the tags `meta` holds now and prunes what that empties, as a tag edit does.
async fn retag(db: &DbPool, track: i64, meta: ExtractedMetadata) -> Result<(), AppError> {
    let file = RetaggedFile { id: track, path: path_of(&meta), meta };
    let outcomes = queries::scan::commit_reread(db, vec![file]).await?;
    assert_eq!(outcomes, [Retag::Updated], "test setup: the row takes the new tags");
    Ok(())
}

async fn album(db: &DbPool, name: &str) -> Result<HomePin, AppError> {
    let id = fetch_one(db, &format!("SELECT id FROM albums WHERE name = {}", quoted(name))).await?;
    Ok(HomePin::Album(id))
}

async fn artist(db: &DbPool, name: &str) -> Result<HomePin, AppError> {
    let id =
        fetch_one(db, &format!("SELECT id FROM artists WHERE name = {}", quoted(name))).await?;
    Ok(HomePin::Artist(id))
}

/// `count` albums of a song each.
async fn albums(db: &DbPool, count: usize) -> Result<Vec<HomePin>, AppError> {
    let mut pins = Vec::with_capacity(count);
    for n in 1..=count {
        let name = format!("Album {n}");
        add(db, &song(&format!("Song {n}"), "Alice", &name)).await?;
        pins.push(album(db, &name).await?);
    }
    Ok(pins)
}

async fn pin_all(db: &DbPool, pins: &[HomePin]) -> Result<(), AppError> {
    for &pin in pins {
        assert_eq!(home_pins::pin(db, pin).await?, PinOutcome::Pinned, "test setup: {pin:?}");
    }
    Ok(())
}

#[tokio::test]
async fn pins_are_listed_in_the_order_they_were_made() -> Result<(), AppError> {
    let db = library().await?;
    add(&db, &song("One", "Alice", "First")).await?;
    let playlist = queries::playlist::create_playlist(&db, "Mix", None).await?.id;
    let made =
        [HomePin::Playlist(playlist), artist(&db, "Alice").await?, album(&db, "First").await?];

    pin_all(&db, &made).await?;

    assert_eq!(home_pins::list(&db).await?, made);
    Ok(())
}

/// Albums, artists and playlists count their ids apart, so one number can name all three.
#[tokio::test]
async fn unpinning_leaves_another_kind_under_the_same_id() -> Result<(), AppError> {
    let db = library().await?;
    add(&db, &song("One", "Alice", "First")).await?;
    add(&db, &song("Two", "Alice", "Second")).await?;
    queries::playlist::create_playlist(&db, "Mix", None).await?;
    let playlist = queries::playlist::create_playlist(&db, "Second mix", None).await?.id;
    let (second, alice) = (album(&db, "Second").await?, artist(&db, "Alice").await?);
    assert_eq!(
        (second, alice, playlist),
        (HomePin::Album(2), HomePin::Artist(2), 2),
        "test setup: the three share an id"
    );
    pin_all(&db, &[second, alice, HomePin::Playlist(2)]).await?;

    home_pins::unpin(&db, alice).await?;

    assert_eq!(home_pins::list(&db).await?, [second, HomePin::Playlist(2)]);
    Ok(())
}

// === The limit ===

#[tokio::test]
async fn the_last_place_takes_a_pin_and_a_full_page_refuses_one() -> Result<(), AppError> {
    let db = library().await?;
    let pins = albums(&db, FULL_PAGE + 1).await?;
    pin_all(&db, &pins[..FULL_PAGE - 1]).await?;

    let last_place = home_pins::pin(&db, pins[FULL_PAGE - 1]).await?;
    let past_it = home_pins::pin(&db, pins[FULL_PAGE]).await?;

    assert_eq!((last_place, past_it), (PinOutcome::Pinned, PinOutcome::Full));
    assert_eq!(home_pins::list(&db).await?, pins[..FULL_PAGE]);
    Ok(())
}

#[tokio::test]
async fn pinning_again_on_a_full_page_keeps_the_pin_where_it_is() -> Result<(), AppError> {
    let db = library().await?;
    let pins = albums(&db, FULL_PAGE).await?;
    pin_all(&db, &pins).await?;

    let again = home_pins::pin(&db, pins[0]).await?;

    assert_eq!(again, PinOutcome::Pinned);
    assert_eq!(home_pins::list(&db).await?, pins);
    Ok(())
}

/// The page draws no tile for an artist left with a composer's credit alone, so counting the pin
/// would hold a place nobody can free.
#[tokio::test]
async fn a_pin_that_shows_nowhere_takes_no_place() -> Result<(), AppError> {
    let db = library().await?;
    let pins = albums(&db, FULL_PAGE + 1).await?;
    let composer =
        RoleCredit { role: CreditRole::Composer, name: "Ghost".to_owned(), detail: String::new() };
    let mut composed = song("Composed", "Alice", "Album 1");
    composed.credits = RoleCredits::new(vec![composer]);
    add(&db, &composed).await?;
    pin_all(&db, &[artist(&db, "Ghost").await?]).await?;
    pin_all(&db, &pins[..FULL_PAGE - 1]).await?;

    let last_place = home_pins::pin(&db, pins[FULL_PAGE - 1]).await?;
    let past_it = home_pins::pin(&db, pins[FULL_PAGE]).await?;

    assert_eq!((last_place, past_it), (PinOutcome::Pinned, PinOutcome::Full));
    Ok(())
}

// === What it names is deleted ===

/// A scan can prune an album between its menu opening and the click.
#[tokio::test]
async fn pinning_what_is_gone_already_adds_nothing() -> Result<(), AppError> {
    let db = library().await?;

    home_pins::pin(&db, HomePin::Album(99)).await?;

    assert_eq!(home_pins::list(&db).await?, [] as [HomePin; 0]);
    Ok(())
}

/// A pin holding on to its row would fail the prune, and the scan or the edit that runs it.
#[tokio::test]
async fn a_pin_goes_with_what_it_names() -> Result<(), AppError> {
    let db = library().await?;
    let only_song = song("One", "Alice", "First");
    add(&db, &only_song).await?;
    let playlist = queries::playlist::create_playlist(&db, "Mix", None).await?.id;
    let pins =
        [album(&db, "First").await?, artist(&db, "Alice").await?, HomePin::Playlist(playlist)];
    pin_all(&db, &pins).await?;

    queries::playlist_delete::delete_playlists(&db, vec![playlist]).await?;
    db.transaction(move |tx| {
        queries::scan::delete_track_by_path(tx, &path_of(&only_song))?;
        queries::scan::prune_orphans(tx)
    })
    .await?;

    assert_eq!(home_pins::list(&db).await?, [] as [HomePin; 0]);
    Ok(())
}

// === A rename in the tags ===

/// An artist's rename files their albums anew too, an album being one name by one artist.
#[tokio::test]
async fn a_rename_carries_the_artists_and_the_albums_pin_along() -> Result<(), AppError> {
    let db = library().await?;
    let track = add(&db, &song("One", "Alice", "First")).await?;
    pin_all(&db, &[album(&db, "First").await?, artist(&db, "Alice").await?]).await?;

    retag(&db, track, song("One", "Alicia", "First")).await?;

    let renamed = [album(&db, "First").await?, artist(&db, "Alicia").await?];
    assert_eq!(home_pins::list(&db).await?, renamed);
    Ok(())
}

#[tokio::test]
async fn an_album_keeps_its_pin_until_its_last_song_leaves() -> Result<(), AppError> {
    let db = library().await?;
    let one = add(&db, &song("One", "Alice", "First")).await?;
    let two = add(&db, &song("Two", "Alice", "First")).await?;
    let first = album(&db, "First").await?;
    pin_all(&db, &[first]).await?;

    retag(&db, one, song("One", "Alice", "Second")).await?;
    let with_a_song_left = home_pins::list(&db).await?;
    retag(&db, two, song("Two", "Alice", "Second")).await?;
    let with_none_left = home_pins::list(&db).await?;

    assert_eq!(with_a_song_left, [first]);
    assert_eq!(with_none_left, [album(&db, "Second").await?]);
    Ok(())
}

/// A guest's credit counts: `tracks.artist_id` names only the first artist, so asked alone it reads
/// the retag of their one song of their own as a rename.
#[tokio::test]
async fn an_artist_credited_on_another_song_keeps_their_pin() -> Result<(), AppError> {
    let db = library().await?;
    let own = add(&db, &song("Own", "Alice", "First")).await?;
    add(&db, &alice_guesting("Shared", "Second")).await?;
    let alice = artist(&db, "Alice").await?;
    pin_all(&db, &[alice]).await?;

    retag(&db, own, song("Own", "Carol", "First")).await?;

    assert_eq!(home_pins::list(&db).await?, [alice]);
    Ok(())
}

#[tokio::test]
async fn an_artist_made_a_guest_on_their_only_song_keeps_their_pin() -> Result<(), AppError> {
    let db = library().await?;
    let only_song = add(&db, &song("One", "Alice", "First")).await?;
    let alice = artist(&db, "Alice").await?;
    pin_all(&db, &[alice]).await?;

    retag(&db, only_song, alice_guesting("One", "First")).await?;

    assert_eq!(home_pins::list(&db).await?, [alice]);
    Ok(())
}

/// A sheet's track has an update of its own. Run ahead of the credits, it would find them naming the
/// old artist still, and leave the pin behind.
#[tokio::test]
async fn a_rename_of_a_sheets_track_carries_the_pin_along() -> Result<(), AppError> {
    let db = library().await?;
    let only_track = add(&db, &song("One", "Alice", "First")).await?;
    execute(
        &db,
        &format!("UPDATE tracks SET cue_track = 1, cue_start = 0 WHERE id = {only_track}"),
    )
    .await?;
    pin_all(&db, &[artist(&db, "Alice").await?]).await?;
    let track = CueTrack::try_from(1).map_err(|e| AppError::validation("cue track", e))?;
    let start = CueFrames::try_from(0).map_err(|e| AppError::validation("cue start", e))?;
    let span = CueSpan::new(start, None).map_err(|e| AppError::validation("cue span", e))?;
    let placement = CuePlacement { track, span, sheet_id: None };
    let renamed = song("One", "Alicia", "First");

    db.transaction(move |tx| {
        let mut names = NameCache::default();
        let ids = resolve_track_context(tx, TrackFolder::Library(1), &renamed, &mut names)?;
        update_cue_track(tx, only_track, placement, &renamed, &ids, &mut names)
    })
    .await?;

    assert_eq!(home_pins::list(&db).await?, [artist(&db, "Alicia").await?]);
    Ok(())
}

/// Moving the pin onto one that is there already would break the table's `UNIQUE`, and with it the
/// whole edit.
#[tokio::test]
async fn a_rename_onto_what_is_pinned_already_leaves_one_pin_of_each() -> Result<(), AppError> {
    let db = library().await?;
    let misspelled = add(&db, &song("One", "Alise", "Frist")).await?;
    add(&db, &song("Two", "Alice", "First")).await?;
    let kept = [album(&db, "First").await?, artist(&db, "Alice").await?];
    pin_all(&db, &[album(&db, "Frist").await?, artist(&db, "Alise").await?]).await?;
    pin_all(&db, &kept).await?;

    retag(&db, misspelled, song("One", "Alice", "First")).await?;

    assert_eq!(home_pins::list(&db).await?, kept);
    Ok(())
}

#[tokio::test]
async fn a_song_losing_its_artist_tag_leaves_unknown_artist_unpinned() -> Result<(), AppError> {
    let db = library().await?;
    let track = add(&db, &song("One", "Alice", "First")).await?;
    pin_all(&db, &[artist(&db, "Alice").await?]).await?;

    retag(&db, track, untagged_artist("One", "First")).await?;

    assert_eq!(home_pins::list(&db).await?, [] as [HomePin; 0]);
    Ok(())
}

#[tokio::test]
async fn unknown_artist_keeps_its_pin_once_its_last_song_is_tagged() -> Result<(), AppError> {
    let db = library().await?;
    let track = add(&db, &untagged_artist("One", "First")).await?;
    let unknown = HomePin::Artist(queries::artist::UNKNOWN_ARTIST_ID);
    pin_all(&db, &[unknown]).await?;

    retag(&db, track, song("One", "Alice", "First")).await?;

    assert_eq!(home_pins::list(&db).await?, [unknown]);
    Ok(())
}

// === Undoing a playlist's delete ===

/// The deleted pin held the highest id, the one SQLite would hand the next pin made. The restore
/// writes the playlist and its pin in one transaction, so a taken id would lose both.
#[tokio::test]
async fn an_undone_delete_puts_the_pin_back_ahead_of_one_made_since() -> Result<(), AppError> {
    let db = library().await?;
    let albums = albums(&db, 2).await?;
    let playlist = queries::playlist::create_playlist(&db, "Mix", None).await?.id;
    pin_all(&db, &[albums[0], HomePin::Playlist(playlist)]).await?;
    let deleted = queries::playlist_delete::delete_playlists_held(&db, vec![playlist]).await?;
    pin_all(&db, &[albums[1]]).await?;

    queries::playlist_restore::restore_playlists(&db, deleted).await?;

    assert_eq!(home_pins::list(&db).await?, [albums[0], HomePin::Playlist(playlist), albums[1]]);
    Ok(())
}

#[tokio::test]
async fn an_undone_delete_onto_a_page_filled_since_brings_back_the_playlist_alone()
-> Result<(), AppError> {
    let db = library().await?;
    let albums = albums(&db, FULL_PAGE).await?;
    let playlist = queries::playlist::create_playlist(&db, "Mix", None).await?.id;
    pin_all(&db, &[HomePin::Playlist(playlist)]).await?;
    let deleted = queries::playlist_delete::delete_playlists_held(&db, vec![playlist]).await?;
    pin_all(&db, &albums).await?;

    queries::playlist_restore::restore_playlists(&db, deleted).await?;

    assert_eq!(home_pins::list(&db).await?, albums);
    assert_eq!(queries::playlist::get_playlist_by_id(&db, playlist).await?.name, "Mix");
    Ok(())
}

/// The restored playlist takes a fresh id where one created since holds its own.
#[tokio::test]
async fn an_undone_delete_pins_the_playlist_and_not_the_one_that_took_its_id()
-> Result<(), AppError> {
    let db = library().await?;
    let playlist = queries::playlist::create_playlist(&db, "Mix", None).await?.id;
    pin_all(&db, &[HomePin::Playlist(playlist)]).await?;
    let deleted = queries::playlist_delete::delete_playlists_held(&db, vec![playlist]).await?;
    let newcomer = queries::playlist::create_playlist(&db, "Newcomer", None).await?.id;
    assert_eq!(newcomer, playlist, "test setup: the newcomer takes the freed id");

    queries::playlist_restore::restore_playlists(&db, deleted).await?;

    let restored = fetch_one(&db, "SELECT id FROM playlists WHERE name = 'Mix'").await?;
    assert_eq!(home_pins::list(&db).await?, [HomePin::Playlist(restored)]);
    Ok(())
}
