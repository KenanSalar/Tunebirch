use std::sync::Arc;

use serde::{Deserialize, Serialize};

use tunebirch_core::entities::track::TrackSummary;
use tunebirch_core::player::now_playing::RadioNowPlaying;

/// What is on the deck, and what may be done with it.
///
/// Callers ask a capability rather than the variant, so a third kind of source (a podcast sits far
/// closer to a file than to a station) states its answers once instead of being audited into
/// every branch.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaybackSource {
    Track(Arc<TrackSummary>),
    Station(Arc<RadioNowPlaying>),
}

impl PlaybackSource {
    pub fn track(&self) -> Option<&Arc<TrackSummary>> {
        match self {
            Self::Track(track) => Some(track),
            Self::Station(_) => None,
        }
    }

    pub fn track_mut(&mut self) -> Option<&mut Arc<TrackSummary>> {
        match self {
            Self::Track(track) => Some(track),
            Self::Station(_) => None,
        }
    }

    pub fn station(&self) -> Option<&Arc<RadioNowPlaying>> {
        match self {
            Self::Station(station) => Some(station),
            Self::Track(_) => None,
        }
    }

    pub fn station_mut(&mut self) -> Option<&mut Arc<RadioNowPlaying>> {
        match self {
            Self::Station(station) => Some(station),
            Self::Track(_) => None,
        }
    }

    /// Whether the queue says what follows. A station's queue stays seated underneath, and one
    /// going off air stops rather than advancing into it.
    pub fn advances_queue(&self) -> bool {
        matches!(self, Self::Track(_))
    }

    pub fn is_seekable(&self) -> bool {
        matches!(self, Self::Track(_))
    }

    /// What a progress bar, a crossfade and an end-of-track sleep timer each need.
    pub fn has_known_duration(&self) -> bool {
        matches!(self, Self::Track(_))
    }

    /// A live mount arrives at exactly real time, so a station is pinned to 1.0 or its ring
    /// starves or overruns.
    pub fn has_variable_speed(&self) -> bool {
        matches!(self, Self::Track(_))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistableQueue {
    pub track_ids: Vec<i64>,
    pub current_index: i32,
}

/// What `queue.json` holds: the queue and the station tuned over it, which leaves the queue
/// untouched, so a restart puts back both. Flattened, so a file from before the station rode
/// along still parses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersistedPlayback {
    #[serde(flatten)]
    pub queue: PersistableQueue,
    /// `None` for a track, and for a station with no row of its own.
    #[serde(default)]
    pub station_id: Option<i64>,
}

#[cfg(test)]
#[path = "tests/types_tests.rs"]
mod tests;
