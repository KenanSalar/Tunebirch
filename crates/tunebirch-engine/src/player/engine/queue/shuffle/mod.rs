//! Turning the queue's shuffle on and off, and where the current row lands.

mod spread;

use rand::Rng;
use rand::seq::SliceRandom;

use tunebirch_core::player::status::ShuffleMode;

use super::QueueState;

pub use spread::TrackArtists;

/// A [`ShuffleMode`] with what it has to know about the queued songs, so none is applied without
/// its read.
#[derive(Debug, Clone)]
pub enum ShuffleOrder {
    AnyOrder,
    SpreadArtists(TrackArtists),
}

impl ShuffleOrder {
    pub fn mode(&self) -> ShuffleMode {
        match self {
            Self::AnyOrder => ShuffleMode::AnyOrder,
            Self::SpreadArtists(_) => ShuffleMode::SpreadArtists,
        }
    }
}

impl QueueState {
    /// The mode shuffle is on in, `None` while it is off.
    pub fn shuffled_in(&self) -> Option<ShuffleMode> {
        self.shuffle_enabled.then_some(self.shuffle_mode)
    }

    /// Shuffles the whole queue, the current row leading so playback carries on from it. An empty
    /// queue turns on too, for the next play to come shuffled.
    pub fn shuffle<R: Rng + ?Sized>(&mut self, order: &ShuffleOrder, rng: &mut R) {
        match order {
            ShuffleOrder::AnyOrder => self.shuffle_at_random(rng),
            ShuffleOrder::SpreadArtists(artists) => {
                self.play_order = spread::play_order(self, artists, rng);
            }
        }
        self.shuffle_mode = order.mode();
        self.shuffled();
    }

    fn shuffle_at_random<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        let current = self.current_slot();
        self.play_order.shuffle(rng);
        if let Some(landed) = current.and_then(|slot| self.play_index_of_slot(slot)) {
            self.play_order.swap(0, landed);
        }
    }

    /// Shuffles into an order the caller names: `indices` permutes positions in `play_order`, not
    /// in `tracks`, the current track first.
    pub fn apply_shuffle_order(&mut self, indices: &[usize]) {
        self.play_order = indices.iter().filter_map(|&i| self.play_order.get(i).copied()).collect();
        self.shuffled();
    }

    /// The current row leads a fresh shuffle. None stays none: the playing track can be in no row,
    /// its queue cleared or its gap at the end, and a first row made current would be skipped.
    fn shuffled(&mut self) {
        if self.current_index.is_some() {
            self.current_index = Some(0);
        }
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
