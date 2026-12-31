//! The order that plays whole albums: the playing song's first, the others at random, each as far
//! as the queue holds it.

use std::collections::HashMap;

use rand::Rng;
use rand::seq::{IndexedRandom, SliceRandom};

use crate::player::engine::queue::QueueState;

/// The album each track is on and its place there. A track with none here, untagged or queued since
/// the read, counts as an album of its own.
#[derive(Debug, Clone, Default)]
pub struct TrackAlbums {
    /// Sorted by track.
    places: Vec<AlbumPlace>,
}

#[derive(Debug, Clone, Copy)]
struct AlbumPlace {
    track_id: i64,
    album_id: i64,
    place: usize,
}

impl TrackAlbums {
    /// `tracks` as `(album, track)`, each track once and an album's in the order it plays.
    pub fn new(tracks: Vec<(i64, i64)>) -> Self {
        let mut places: Vec<AlbumPlace> = tracks
            .into_iter()
            .enumerate()
            .map(|(place, (album_id, track_id))| AlbumPlace { track_id, album_id, place })
            .collect();
        places.sort_unstable_by_key(|place| place.track_id);
        Self { places }
    }

    fn of(&self, track_id: i64) -> Option<&AlbumPlace> {
        let at = self.places.binary_search_by_key(&track_id, |place| place.track_id).ok()?;
        self.places.get(at)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Album {
    Known(i64),
    /// The slot of the one song on it.
    Single(usize),
}

/// A queued song by its slot in `tracks`.
struct Song {
    slot: usize,
    album: Album,
    /// How many copies of the track come before this one, so an album queued twice plays through
    /// twice rather than each song twice in a row.
    copy: usize,
    place: usize,
}

/// `queue`'s slots in the new order. The current row stays among its album's songs, so Previous
/// reaches the ones before it.
pub(super) fn play_order<R: Rng + ?Sized>(
    queue: &QueueState,
    albums: &TrackAlbums,
    rng: &mut R,
) -> Vec<usize> {
    let current = queue.current_slot();
    let others = queue.play_order.iter().copied().filter(|&slot| Some(slot) != current);
    // Counted first, the current row is its track's first copy, so the rest of its album follows.
    let queued = current.into_iter().chain(others).map(|slot| (slot, queue.tracks[slot]));

    let songs = by_album(queued, albums);
    let mut runs = album_runs(&songs);
    runs.shuffle(rng);
    let playing = runs.iter().position(|run| run.iter().any(|song| Some(song.slot) == current));
    if let Some(playing) = playing {
        runs.swap(0, playing);
    }
    runs.into_iter().flatten().map(|song| song.slot).collect()
}

/// The index in `ids` of the first song of a random album, each album having the same chance.
pub(super) fn random_first_song<R: Rng + ?Sized>(
    ids: &[i64],
    albums: &TrackAlbums,
    rng: &mut R,
) -> Option<usize> {
    let songs = by_album(ids.iter().copied().enumerate(), albums);
    let run = *album_runs(&songs).choose(rng)?;
    run.first().map(|song| song.slot)
}

/// The songs of `queued`, `(slot, track)` each, album by album, each album in the order it plays.
fn by_album(queued: impl Iterator<Item = (usize, i64)>, albums: &TrackAlbums) -> Vec<Song> {
    let mut copies: HashMap<i64, usize> = HashMap::new();
    let mut songs: Vec<Song> = queued
        .map(|(slot, track_id)| {
            let seen = copies.entry(track_id).or_default();
            let copy = *seen;
            *seen += 1;
            match albums.of(track_id) {
                Some(on) => Song { slot, album: Album::Known(on.album_id), copy, place: on.place },
                None => Song { slot, album: Album::Single(slot), copy, place: 0 },
            }
        })
        .collect();
    songs.sort_unstable_by_key(|song| (song.album, song.copy, song.place));
    songs
}

fn album_runs(songs: &[Song]) -> Vec<&[Song]> {
    songs.chunk_by(|a, b| a.album == b.album).collect()
}
