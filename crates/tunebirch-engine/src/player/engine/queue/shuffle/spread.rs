//! The order that keeps an artist's songs apart. They are laid evenly over the list, then walked so
//! that no two in a row share an artist while a place is left for one of them. For songs by one
//! artist each that leaves the fewest repeats the list allows; one with guests may still land beside
//! another of theirs.

use std::collections::{HashMap, VecDeque};

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::player::engine::queue::QueueState;

/// How far a song lands off its even step, as a share of the step. Under a half, so an artist's
/// songs keep their distance.
const STEP_JITTER: f64 = 0.25;

/// The artists each track credits. A track with none here, untagged or queued since the read, is
/// kept apart from nothing.
#[derive(Debug, Clone, Default)]
pub struct TrackArtists {
    /// `(track, artist)`, sorted and each once, so a track's artists are one slice.
    credits: Vec<Credit>,
}

type Credit = (i64, i64);

impl TrackArtists {
    /// `credits` as `(track, artist)` in any order.
    pub fn new(mut credits: Vec<(i64, i64)>) -> Self {
        credits.sort_unstable();
        credits.dedup();
        Self { credits }
    }

    fn of(&self, track_id: i64) -> &[Credit] {
        let from = self.credits.partition_point(|&(track, _)| track < track_id);
        let credits = &self.credits[from..];
        &credits[..credits.partition_point(|&(track, _)| track == track_id)]
    }
}

/// A queued song by its slot in `tracks`.
#[derive(Clone, Copy)]
struct Song<'a> {
    slot: usize,
    credits: &'a [Credit],
}

impl Song<'_> {
    fn artists(&self) -> impl Iterator<Item = i64> {
        self.credits.iter().map(|&(_, artist)| artist)
    }

    fn is_by(&self, artist: i64) -> bool {
        self.artists().any(|credited| credited == artist)
    }

    fn shares_artist(&self, other: &Song<'_>) -> bool {
        self.artists().any(|artist| other.is_by(artist))
    }
}

/// `queue`'s slots in the new order, its current row first.
pub(super) fn play_order<R: Rng + ?Sized>(
    queue: &QueueState,
    artists: &TrackArtists,
    rng: &mut R,
) -> Vec<usize> {
    let song = |slot: usize| Song { slot, credits: artists.of(queue.tracks[slot]) };
    let current = queue.current_slot();
    let others =
        queue.play_order.iter().copied().filter(|&slot| Some(slot) != current).map(song).collect();

    let mut walk = Walk::behind(current.map(song));
    for (song, artist) in laid_evenly(others, rng) {
        walk.step(song, artist);
    }
    walk.finish(rng)
}

/// Lays each artist's songs at even steps over the list, from a random start and a little off each
/// step, and hands every song back with the artist it was laid by. A song by several goes by the one
/// with the most songs here, whose songs are the hardest to keep apart.
fn laid_evenly<'a, R: Rng + ?Sized>(
    mut songs: Vec<Song<'a>>,
    rng: &mut R,
) -> Vec<(Song<'a>, Option<i64>)> {
    let mut credited: HashMap<i64, usize> = HashMap::new();
    for artist in songs.iter().flat_map(Song::artists) {
        *credited.entry(artist).or_default() += 1;
    }
    let laid_by = |song: &Song<'_>| song.artists().max_by_key(|artist| credited[artist]);

    let mut song_count: HashMap<i64, usize> = HashMap::new();
    for artist in songs.iter().filter_map(laid_by) {
        *song_count.entry(artist).or_default() += 1;
    }

    songs.shuffle(rng);
    // Each artist's next step, counted in steps of their own.
    let mut next_step: HashMap<i64, f64> = HashMap::with_capacity(song_count.len());
    let mut laid: Vec<(f64, Song<'a>, Option<i64>)> = Vec::with_capacity(songs.len());
    for song in songs {
        let artist = laid_by(&song);
        let place = match artist {
            None => rng.random::<f64>(),
            Some(artist) => {
                let step = next_step.entry(artist).or_insert_with(|| rng.random::<f64>());
                let place = *step + rng.random_range(-STEP_JITTER..STEP_JITTER);
                *step += 1.0;
                place / count_as_f64(song_count[&artist])
            }
        };
        laid.push((place, song, artist));
    }
    laid.sort_unstable_by(|(a, ..), (b, ..)| a.total_cmp(b));
    laid.into_iter().map(|(_, song, artist)| (song, artist)).collect()
}

#[expect(clippy::cast_precision_loss, reason = "no queue nears 2^53 songs")]
fn count_as_f64(count: usize) -> f64 {
    count as f64
}

/// The order as far as it is walked, and the songs held back for a later place. After every step
/// each held song shares an artist with the last one walked.
struct Walk<'a> {
    order: Vec<Song<'a>>,
    held: HeldSongs<'a>,
    /// The first gap a song may be put in, past the current one where that leads.
    first_gap: usize,
}

impl<'a> Walk<'a> {
    fn behind(current: Option<Song<'a>>) -> Self {
        Self {
            first_gap: usize::from(current.is_some()),
            order: current.into_iter().collect(),
            held: HeldSongs::default(),
        }
    }

    fn step(&mut self, song: Song<'a>, artist: Option<i64>) {
        let last = self.order.last();
        if let Some(artist) = artist
            && last.is_some_and(|last| last.shares_artist(&song))
        {
            self.held.push(song, artist);
            return;
        }
        self.order.push(song);
        while let Some(song) = self.held.take_fitting([self.order.last(), None]) {
            self.order.push(song);
        }
    }

    /// Puts what is still held into random gaps, first those where it fits and then any, so a
    /// dominant artist's rest doesn't pile up at the end.
    fn finish<R: Rng + ?Sized>(mut self, rng: &mut R) -> Vec<usize> {
        let mut filled = self.fill_fitting_gaps(rng);
        let end = self.order.len();
        for song in self.held.into_songs() {
            filled.push((rng.random_range(self.first_gap..=end), song));
        }
        with_gaps_filled(&self.order, filled)
    }

    /// Takes the held songs that fit a gap, each with its gap and no gap twice.
    fn fill_fitting_gaps<R: Rng + ?Sized>(&mut self, rng: &mut R) -> Vec<(usize, Song<'a>)> {
        if self.held.is_empty() {
            return Vec::new();
        }
        let mut gaps: Vec<usize> = (self.first_gap..=self.order.len()).collect();
        gaps.shuffle(rng);
        gaps.into_iter()
            .filter_map(|gap| {
                let before = gap.checked_sub(1).and_then(|at| self.order.get(at));
                let song = self.held.take_fitting([before, self.order.get(gap)])?;
                Some((gap, song))
            })
            .collect()
    }
}

/// The slots of `order` with each of `filled` put in ahead of the song its gap names.
fn with_gaps_filled(order: &[Song<'_>], mut filled: Vec<(usize, Song<'_>)>) -> Vec<usize> {
    filled.sort_by_key(|&(gap, _)| gap);
    let mut slots = Vec::with_capacity(order.len() + filled.len());
    let mut filled = filled.into_iter().peekable();
    for gap in 0..=order.len() {
        while let Some((_, song)) = filled.next_if(|&(at, _)| at == gap) {
            slots.push(song.slot);
        }
        slots.extend(order.get(gap).map(|song| song.slot));
    }
    slots
}

/// Songs waiting for a place, under the artist each was laid by, so one look rules out all of a
/// dominant artist's.
#[derive(Default)]
struct HeldSongs<'a> {
    by_artist: Vec<(i64, VecDeque<Song<'a>>)>,
}

impl<'a> HeldSongs<'a> {
    fn is_empty(&self) -> bool {
        self.by_artist.is_empty()
    }

    fn push(&mut self, song: Song<'a>, artist: i64) {
        match self.by_artist.iter_mut().find(|(held, _)| *held == artist) {
            Some((_, songs)) => songs.push_back(song),
            None => self.by_artist.push((artist, VecDeque::from([song]))),
        }
    }

    /// Takes the first song that shares no artist with either neighbour.
    fn take_fitting(&mut self, neighbours: [Option<&Song<'a>>; 2]) -> Option<Song<'a>> {
        let beside = neighbours.into_iter().flatten();
        for at in 0..self.by_artist.len() {
            let (artist, songs) = &mut self.by_artist[at];
            if beside.clone().any(|neighbour| neighbour.is_by(*artist)) {
                continue;
            }
            let fits = |song: &Song<'a>| !beside.clone().any(|other| other.shares_artist(song));
            let Some(fitting) = songs.iter().position(fits) else { continue };
            let song = songs.remove(fitting);
            if songs.is_empty() {
                self.by_artist.remove(at);
            }
            return song;
        }
        None
    }

    fn into_songs(self) -> impl Iterator<Item = Song<'a>> {
        self.by_artist.into_iter().flat_map(|(_, songs)| songs)
    }
}
