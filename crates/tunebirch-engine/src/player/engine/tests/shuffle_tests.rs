//! What each shuffle promises whatever the generator draws, so every promise is checked over
//! [`DRAWS`] seeds.

use std::collections::{BTreeSet, HashMap};

use rand::SeedableRng;
use rand::rngs::StdRng;

use super::*;
use crate::player::engine::fixtures::queue_of;

const DRAWS: u64 = 200;

/// A song without an artist tag, in a list spelled by its artists.
const UNTAGGED: char = '-';

/// The ids in play order, and the current row.
type Shown = (Vec<i64>, Option<usize>);

fn seeds() -> impl Iterator<Item = StdRng> {
    (0..DRAWS).map(StdRng::seed_from_u64)
}

/// `ids` shuffled from the row at `current`, once per seed.
fn shuffles(ids: &[i64], current: Option<usize>, order: &ShuffleOrder) -> Vec<Shown> {
    seeds()
        .map(|mut rng| {
            let mut q = queue_of(ids);
            q.current_index = current;
            q.shuffle(order, &mut rng);
            (q.play_ids().to_vec(), q.current_index)
        })
        .collect()
}

// ── Spread out artists ──────────────────────────────────────────────

/// `artists` names each song's artist by a letter, and each shuffle comes back spelled the same way.
fn spreads(artists: &str, current: Option<usize>) -> Vec<String> {
    let artist_of: HashMap<i64, char> = (1..).zip(artists.chars()).collect();
    let credits = artist_of
        .iter()
        .filter(|&(_, &artist)| artist != UNTAGGED)
        .map(|(&track, &artist)| (track, i64::from(u32::from(artist))))
        .collect();
    let ids: Vec<i64> = (1..).zip(artists.chars()).map(|(track, _)| track).collect();

    shuffles(&ids, current, &ShuffleOrder::SpreadArtists(TrackArtists::new(credits)))
        .into_iter()
        .map(|(played, _)| played.iter().map(|track| artist_of[track]).collect())
        .collect()
}

/// How often an artist follows themselves.
fn repeats(played: &str) -> usize {
    let songs: Vec<char> = played.chars().collect();
    songs.array_windows().filter(|[song, next]| song == next && *song != UNTAGGED).count()
}

/// The playing song can't move, so it can cost a repeat the same list wouldn't have from the top.
#[test]
fn an_artist_plays_twice_in_a_row_only_as_often_as_the_list_forces() {
    let thirty_of_fifty = "A".repeat(30) + &"B".repeat(20);
    let rows = [
        ("two artists with half each", "AAAABBBB", None, 0),
        ("one with a song over half", "AAAAABBBB", None, 0),
        ("one with two over half", "AAAAAABBBB", None, 1),
        ("a song over half, one of theirs playing", "AAAAABBBB", Some(0), 0),
        ("a song over half, another's playing", "AAAAABBBB", Some(5), 1),
        ("untagged songs between", "AAA--", None, 0),
        ("one artist alone", "AAA", None, 2),
        ("thirty songs of fifty", &thirty_of_fifty, None, 9),
    ];
    for (what, artists, current, forced) in rows {
        let counts: BTreeSet<usize> =
            spreads(artists, current).iter().map(|played| repeats(played)).collect();

        assert_eq!(counts, BTreeSet::from([forced]), "{what}");
    }
}

/// Three songs leave one order that keeps the pair apart.
#[test]
fn a_song_with_a_guest_stays_apart_from_both_artists_songs() {
    const LEAD: i64 = 10;
    const GUEST: i64 = 20;
    const OTHER: i64 = 30;
    let rows = [
        ("the guest's song after a duet", [(1, LEAD), (1, GUEST), (2, GUEST), (3, OTHER)]),
        ("the lead's song after a duet", [(1, LEAD), (1, GUEST), (2, LEAD), (3, OTHER)]),
        ("a duet after the guest's song", [(1, GUEST), (2, LEAD), (2, GUEST), (3, OTHER)]),
    ];
    for (what, credits) in rows {
        let order = ShuffleOrder::SpreadArtists(TrackArtists::new(credits.to_vec()));

        let shown: BTreeSet<Shown> = shuffles(&[1, 2, 3], Some(0), &order).into_iter().collect();

        assert_eq!(shown, BTreeSet::from([(vec![1, 3, 2], Some(0))]), "{what}");
    }
}

/// A list one artist dominates goes through every step of the order: held back, put in where it
/// fits, then put in anywhere.
#[test]
fn a_spread_plays_each_song_once_from_the_playing_one_on() {
    const PLAYING: i64 = 4;
    let ids: Vec<i64> = (1..=10).collect();
    let credits = (1..=7).map(|track| (track, 1)).chain([(8, 2), (9, 2)]).collect();
    let order = ShuffleOrder::SpreadArtists(TrackArtists::new(credits));

    for (played, current) in shuffles(&ids, Some(3), &order) {
        let first = played.first().copied();
        let mut songs = played;
        songs.sort_unstable();

        assert_eq!((first, current, songs), (Some(PLAYING), Some(0), ids.clone()));
    }
}

/// Five artists of twenty songs each. Even steps give each artist nine to eleven songs in either
/// half, give or take one held back, where chance alone allows any number.
#[test]
fn an_artists_songs_are_spread_over_the_whole_list() {
    let first_halves: BTreeSet<usize> = spreads(&"ABCDE".repeat(20), None)
        .iter()
        .flat_map(|played| {
            ['A', 'B', 'C', 'D', 'E'].map(|artist| played[..50].matches(artist).count())
        })
        .collect();

    assert!(
        first_halves.iter().all(|songs| (8..=12).contains(songs)),
        "songs of one artist in the first half: {first_halves:?}"
    );
}

/// Thirty songs against twenty leave nine with no place of their own, which would end the list on a
/// run of ten.
#[test]
fn what_is_left_of_a_dominant_artist_is_not_kept_for_the_end() {
    let artists = "A".repeat(30) + &"B".repeat(20);

    let piled_up =
        spreads(&artists, None).iter().filter(|played| played.ends_with(&"A".repeat(10))).count();

    assert_eq!(piled_up, 0);
}

// ── Albums ──────────────────────────────────────────────────────────

/// The order over `albums`, each its tracks as they play.
fn on_albums(albums: &[&[i64]]) -> ShuffleOrder {
    let tracks = (1..)
        .zip(albums)
        .flat_map(|(album, tracks)| tracks.iter().map(move |&track| (album, track)))
        .collect();
    ShuffleOrder::Albums(TrackAlbums::new(tracks))
}

#[test]
fn albums_play_whole_in_random_order_behind_the_playing_one() {
    type Row<'a> =
        (&'a str, &'a [i64], Option<usize>, ShuffleOrder, &'a [(&'a [i64], Option<usize>)]);
    let rows: [Row; 4] = [
        (
            "from the middle of an album",
            &[5, 2, 6, 1, 4, 3],
            Some(1),
            on_albums(&[&[1, 2], &[3, 4], &[5, 6]]),
            &[(&[1, 2, 3, 4, 5, 6], Some(1)), (&[1, 2, 5, 6, 3, 4], Some(1))],
        ),
        (
            "with nothing playing",
            &[4, 1, 3, 2],
            None,
            on_albums(&[&[1, 2], &[3, 4]]),
            &[(&[1, 2, 3, 4], None), (&[3, 4, 1, 2], None)],
        ),
        (
            "from one of two songs on no album",
            &[9, 1, 8, 2],
            Some(0),
            on_albums(&[&[1, 2]]),
            &[(&[9, 1, 2, 8], Some(0)), (&[9, 8, 1, 2], Some(0))],
        ),
        (
            "from the second copy of an album queued twice",
            &[1, 2, 1, 2],
            Some(2),
            on_albums(&[&[1, 2]]),
            &[(&[1, 2, 1, 2], Some(0))],
        ),
    ];
    for (what, ids, current, order, expected) in rows {
        let shown: BTreeSet<Shown> = shuffles(ids, current, &order).into_iter().collect();

        let expected = expected.iter().map(|&(ids, current)| (ids.to_vec(), current)).collect();
        assert_eq!(shown, expected, "{what}");
    }
}

// ── Where a shuffled list starts ────────────────────────────────────

fn starts(order: &ShuffleOrder, ids: &[i64]) -> Vec<Option<usize>> {
    seeds().map(|mut rng| order.random_start(ids, &mut rng)).collect()
}

#[test]
fn a_list_starts_on_any_song_or_on_the_first_of_any_album() {
    let any_song = [Some(0), Some(1), Some(2), Some(3), Some(4)];
    let rows: [(&str, ShuffleOrder, &[Option<usize>]); 3] = [
        ("any order", ShuffleOrder::AnyOrder, &any_song),
        ("spread out artists", ShuffleOrder::SpreadArtists(TrackArtists::default()), &any_song),
        ("albums", on_albums(&[&[1, 2], &[3, 4, 5]]), &[Some(1), Some(4)]),
    ];
    for (what, order, expected) in rows {
        let started: BTreeSet<Option<usize>> =
            starts(&order, &[2, 1, 5, 4, 3]).into_iter().collect();

        assert_eq!(started, expected.iter().copied().collect(), "{what}");
    }
}

#[test]
fn an_empty_list_has_nowhere_to_start() {
    let orders = [
        ShuffleOrder::AnyOrder,
        ShuffleOrder::SpreadArtists(TrackArtists::default()),
        ShuffleOrder::Albums(TrackAlbums::default()),
    ];

    assert_eq!(orders.map(|order| order.random_start(&[], &mut rand::rng())), [None; 3]);
}

/// Drawn by song, the single would start one shuffle in a hundred. The bounds are past five standard
/// deviations of an even chance.
#[test]
fn a_single_starts_a_shuffle_as_often_as_a_long_album() {
    const SINGLE: i64 = 100;
    let ids: Vec<i64> = (1..=SINGLE).collect();
    let album: Vec<i64> = (1..SINGLE).collect();

    let on_the_single =
        starts(&on_albums(&[&album, &[SINGLE]]), &ids).iter().filter(|&&at| at == Some(99)).count();

    assert!((60..=140).contains(&on_the_single), "{on_the_single} of {DRAWS}");
}
