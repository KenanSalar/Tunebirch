//! What each row of the Home page holds of one library, the day's pick behind Rediscover, what an
//! empty page blames, and the pins that have no tile.

use super::*;
use tunebirch_core::entities::credits::{CreditRole, RoleCredit, RoleCredits};
use tunebirch_media::fixtures::make_test_metadata;
use tunebirch_store::database::queries::fixtures::{
    execute, fetch_one, insert_tagged_track, insert_test_track, quoted,
};

const TODAY: civil::Date = civil::date(2026, 12, 29);

fn due(count: i64) -> Vec<i64> {
    (1..=count).collect()
}

// === The day's pick ===

/// The query answers the albums due in no set order.
#[test]
fn the_days_albums_do_not_hang_on_the_order_they_come_in() {
    let backwards: Vec<i64> = due(40).into_iter().rev().collect();

    assert_eq!(pick_of_day(backwards, TODAY), pick_of_day(due(40), TODAY));
}

#[test]
fn an_album_played_leaves_the_rest_of_the_day_in_place() {
    let morning = pick_of_day(due(40), TODAY);
    let still_due: Vec<i64> = due(40).into_iter().filter(|&id| id != morning[0]).collect();

    let evening = pick_of_day(still_due, TODAY);

    assert_eq!(evening[..14], morning[1..], "only the last place is a new album's");
}

#[test]
fn another_day_brings_other_albums() {
    let days = [
        ("the next day", civil::date(2026, 12, 30)),
        ("the same day next year", civil::date(2027, 12, 29)),
    ];
    for (what, day) in days {
        assert_ne!(pick_of_day(due(40), day), pick_of_day(due(40), TODAY), "{what}");
    }
}

#[test]
fn a_day_picks_at_most_fifteen_albums() {
    for (albums_due, picked) in [(0, 0), (14, 14), (15, 15), (16, 15)] {
        assert_eq!(pick_of_day(due(albums_due), TODAY).len(), picked, "of {albums_due} due");
    }
}

// === What each row holds ===

/// One song of the library below, on an album of its own name.
struct Song {
    title: &'static str,
    plays: i64,
    /// Days since its last play, a day or more off every cutoff, Rediscover counting from midnight.
    played: Option<i64>,
    added: i64,
    is_favorite: bool,
}

/// Each row takes different songs of these, or the same in another order.
const SONGS: [Song; 5] = [
    Song { title: "Fresh", plays: 1, played: Some(29), added: 30, is_favorite: true },
    Song { title: "Stale", plays: 2, played: Some(31), added: 50, is_favorite: true },
    Song { title: "Resting", plays: 1, played: Some(179), added: 40, is_favorite: false },
    Song { title: "Dusty", plays: 3, played: Some(182), added: 20, is_favorite: false },
    Song { title: "Unheard", plays: 0, played: None, added: 10, is_favorite: true },
];

async fn library() -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    let now = Timestamp::now();
    let ago = |days| quoted(&rfc3339(days_before(now, days)));
    for Song { title, plays, played, added, is_favorite } in SONGS {
        let path = format!("/music/{title}.mp3");
        let id = insert_test_track(&db, &path, title, "Artist", title, "Rock").await?;
        let last_played = played.map_or_else(|| "NULL".to_owned(), ago);
        let date_added = ago(added);
        execute(
            &db,
            &format!(
                "UPDATE tracks SET play_count = {plays}, last_played = {last_played}, \
                 date_added = {date_added}, is_favorite = {is_favorite} WHERE id = {id}"
            ),
        )
        .await?;
    }
    Ok(db)
}

/// A row's cards by name, and whether they are albums.
fn named(cards: HomeCards) -> (bool, Vec<String>) {
    match cards {
        HomeCards::Albums(albums) => (true, albums.into_iter().map(|album| album.name).collect()),
        HomeCards::Tracks(tracks) => (false, tracks.into_iter().map(|track| track.title).collect()),
    }
}

#[tokio::test]
async fn each_row_holds_what_its_heading_says() -> Result<(), AppError> {
    let db = library().await?;
    let rows: [(HomeRow, &[&str]); 4] = [
        (HomeRow::JumpBackIn, &["Fresh", "Stale", "Resting", "Dusty"]),
        (HomeRow::RecentlyAdded, &["Unheard", "Dusty", "Fresh", "Resting", "Stale"]),
        (HomeRow::MostPlayed, &["Dusty", "Stale"]),
        (HomeRow::ForgottenFavorites, &["Stale"]),
    ];

    for (row, expected) in rows {
        let (are_albums, names) = named(cards(&db, row).await?);

        assert_eq!(names, expected, "{row:?}");
        assert_eq!(are_albums, row.holds_albums(), "{row:?} is drawn as what it doesn't hold");
    }
    Ok(())
}

/// Apart from the other rows, today's date setting its order.
#[tokio::test]
async fn rediscover_holds_the_albums_unplayed_for_half_a_year() -> Result<(), AppError> {
    let db = library().await?;

    let (are_albums, mut names) = named(cards(&db, HomeRow::Rediscover).await?);

    names.sort_unstable();
    assert_eq!((are_albums, names), (true, vec!["Dusty".to_owned(), "Unheard".to_owned()]));
    Ok(())
}

// === Why the page is empty ===

/// A library of one song played `plays` times, or of none. The song is on no album, so a play of it
/// leaves every row as empty as before.
async fn library_played(plays: Option<i64>) -> Result<DbPool, AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    if let Some(plays) = plays {
        insert_test_track(&db, "/music/one.mp3", "One", "Artist", "", "Rock").await?;
        execute(&db, &format!("UPDATE tracks SET play_count = {plays}")).await?;
    }
    Ok(db)
}

/// Playing something is the answer only while Jump back in is on, the one row a first play fills.
#[tokio::test]
async fn an_empty_page_blames_only_what_would_fill_it() -> Result<(), AppError> {
    const WITH_JUMP_BACK_IN: &[HomeRow] = &[HomeRow::JumpBackIn, HomeRow::MostPlayed];
    const WITHOUT_IT: &[HomeRow] = &[HomeRow::MostPlayed];
    let cases = [
        ("no songs", None, WITH_JUMP_BACK_IN, EmptyReason::NoLibrary),
        ("no songs, every row hidden", None, &[], EmptyReason::NoRows),
        ("nothing played", Some(0), WITH_JUMP_BACK_IN, EmptyReason::NothingPlayed),
        ("nothing played, Jump back in hidden", Some(0), WITHOUT_IT, EmptyReason::NoRows),
        ("something played", Some(1), WITH_JUMP_BACK_IN, EmptyReason::NoRows),
    ];
    for (page, plays, rows, expected) in cases {
        let db = library_played(plays).await?;

        assert_eq!(why_empty(&db, rows).await?, expected, "{page}");
    }
    Ok(())
}

// === The pins ===

/// The store leaves such a pin out of its count, so a tile here would be one past the limit.
#[tokio::test]
async fn an_artist_left_with_a_composers_credit_has_no_tile() -> Result<(), AppError> {
    let db = DbPool::test_pool().await?;
    queries::folder::insert_folder(&db, "/music", true).await?;
    let mut meta = make_test_metadata("One");
    meta.credits = RoleCredits::new(vec![RoleCredit {
        role: CreditRole::Composer,
        name: "Ghost".to_owned(),
        detail: String::new(),
    }]);
    insert_tagged_track(&db, "/music/one.mp3", &meta).await?;
    for name in ["Ghost", "Test Artist"] {
        let find = format!("SELECT id FROM artists WHERE name = {}", quoted(name));
        queries::home_pins::pin(&db, HomePin::Artist(fetch_one(&db, &find).await?)).await?;
    }

    let tiles = pins(&db).await?;

    let names: Vec<&str> = tiles
        .iter()
        .map(|tile| match tile {
            PinnedCard::Album(album) => album.name.as_str(),
            PinnedCard::Artist(artist) => artist.name.as_str(),
            PinnedCard::Playlist(playlist) => playlist.name.as_str(),
        })
        .collect();
    assert_eq!(names, ["Test Artist"]);
    Ok(())
}
