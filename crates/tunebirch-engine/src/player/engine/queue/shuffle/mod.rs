//! Turning the queue's shuffle on and off, and where the current row lands.

mod albums;
mod spread;

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use tunebirch_core::player::status::ShuffleMode;

use super::QueueState;

pub use albums::TrackAlbums;
pub use spread::TrackArtists;

/// A [`ShuffleMode`] with what it has to know about the queued songs, so none is applied without
/// its read.
#[derive(Debug, Clone)]
pub enum ShuffleOrder {
    AnyOrder,
    SpreadArtists(TrackArtists),
    Albums(TrackAlbums),
}

impl ShuffleOrder {
    pub fn mode(&self) -> ShuffleMode {
        match self {
            Self::AnyOrder => ShuffleMode::AnyOrder,
            Self::SpreadArtists(_) => ShuffleMode::SpreadArtists,
            Self::Albums(_) => ShuffleMode::Albums,
        }
    }

    /// The index in `ids` a list shuffled from scratch starts at, `None` for an empty one. The song
    /// there leads the shuffle, so a fixed one would open every shuffle of a list.
    pub fn random_start<R: Rng + ?Sized>(&self, ids: &[i64], rng: &mut R) -> Option<usize> {
        match self {
            Self::AnyOrder | Self::SpreadArtists(_) => {
                (!ids.is_empty()).then(|| rng.random_range(..ids.len()))
            }
            Self::Albums(albums) => albums::random_first_song(ids, albums, rng),
        }
    }
}

impl QueueState {
    /// The mode shuffle is on in, `None` while it is off.
    pub fn shuffled_in(&self) -> Option<ShuffleMode> {
        self.shuffle_enabled.then_some(self.shuffle_mode)
    }

    /// Shuffles the whole queue, the current row leading, or its album, so playback carries on from
    /// it. An empty queue turns on too, for the next play to come shuffled.
    pub fn shuffle<R: Rng + ?Sized>(&mut self, order: &ShuffleOrder, rng: &mut R) {
        let current = self.current_slot();
        match order {
            ShuffleOrder::AnyOrder => self.shuffle_at_random(current, rng),
            ShuffleOrder::SpreadArtists(artists) => {
                self.play_order = spread::play_order(self, artists, rng);
            }
            ShuffleOrder::Albums(albums) => {
                self.play_order = albums::play_order(self, albums, rng);
            }
        }
        self.shuffle_mode = order.mode();
        self.shuffled_from(current);
    }

    fn shuffle_at_random<R: Rng + ?Sized>(&mut self, current: Option<usize>, rng: &mut R) {
        self.play_order.shuffle(rng);
        if let Some(landed) = current.and_then(|slot| self.play_index_of_slot(slot)) {
            self.play_order.swap(0, landed);
        }
    }

    /// Takes the order and the mode `arranged` was shuffled into, for a caller that needs the order
    /// before it locks this queue, which holds the same ids, not shuffled yet.
    pub fn shuffle_as(&mut self, arranged: &Self) {
        self.shuffle_mode = arranged.shuffle_mode;
        self.apply_shuffle_order(&arranged.play_order);
    }

    /// Shuffles into an order the caller names: `indices` permutes positions in `play_order`, not
    /// in `tracks`.
    pub fn apply_shuffle_order(&mut self, indices: &[usize]) {
        let current = self.current_slot();
        self.play_order = indices.iter().filter_map(|&i| self.play_order.get(i).copied()).collect();
        self.shuffled_from(current);
    }

    /// Keeps the row in the slot `current` current. None stays none: the playing track can be in no
    /// row, its queue cleared or its gap at the end, and a first row made current would be skipped.
    fn shuffled_from(&mut self, current: Option<usize>) {
        self.current_index = current.and_then(|slot| self.play_index_of_slot(slot));
        self.shuffle_enabled = true;
        self.order_changed();
    }

    pub fn unshuffle(&mut self) {
        let current = self.current_slot();
        self.play_order.clone_from(&self.original_order);

        if let Some(pos) = current.and_then(|slot| self.play_index_of_slot(slot)) {
            self.current_index = Some(pos);
        }
        self.shuffle_enabled = false;
        self.order_changed();
    }
}

#[cfg(test)]
#[path = "../../tests/shuffle_tests.rs"]
mod tests;
