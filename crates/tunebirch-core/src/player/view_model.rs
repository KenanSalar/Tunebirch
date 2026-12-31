//! What the player publishes, built by the engine from its state.

use std::sync::Arc;

use super::now_playing::RadioNowPlaying;
use super::status::{PlaybackStatus, RepeatMode, ShuffleMode};
use crate::entities::track::TrackSummary;

/// The position tick, on its own channel so a tick doesn't republish the view model.
#[derive(Debug, Clone)]
pub struct PositionTick {
    pub position_ms: u64,
    pub duration_ms: u64,
    /// The player's position stamp at the read, for ordering against the view model.
    pub stamp: u64,
}

/// Published on every state change, the queue's order left to [`QueueViewModel`].
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate fact a surface shows, and no two make up one state"
)]
#[derive(Debug, Clone)]
pub struct PlayerViewModel {
    pub status: PlaybackStatus,
    pub current_track: Option<Arc<TrackSummary>>,
    pub position_ms: u64,
    pub duration_ms: u64,
    /// The player's position stamp at the emit, for ordering against the position ticks.
    pub position_stamp: u64,
    pub progress_percent: f64,
    pub volume: u32,
    pub is_muted: bool,
    pub playback_speed: f64,
    pub gapless_enabled: bool,
    pub sleep_at_track_end: bool,
    /// The station playing, when the source is a live one. `current_track` is `None` throughout,
    /// so a surface reads whichever of the two is `Some` rather than a flag saying which to trust.
    /// Its `buffering` is where the spinner comes from.
    pub radio: Option<Arc<RadioNowPlaying>>,
    pub has_next: bool,
    pub has_previous: bool,
    /// Copied from the queue, as `has_next` is, so an OS media panel reads them off the model it
    /// is already synced with rather than waiting on a queue emit.
    pub shuffle_enabled: bool,
    pub repeat_mode: RepeatMode,
}

/// Emitted only when the queue changes. It carries ids and no queue entries: the latest one stays
/// alive for every install, so the panel asks the queue for its entries while it is shown.
#[derive(Debug, Clone)]
pub struct QueueViewModel {
    /// The queue in play order, shared with the state until the order moves: an advance publishes
    /// the same allocation it published last.
    pub ids: Arc<[i64]>,
    /// The row shown as playing, `-1` with none.
    pub queue_index: i32,
    /// Where Up Next starts: the row after `queue_index`, or with the playing track gone from the
    /// queue, the row that took its place.
    pub upcoming_from: usize,
    pub shuffle_enabled: bool,
    /// The mode picked last, whether shuffle is on or off.
    pub shuffle_mode: ShuffleMode,
    pub repeat_mode: RepeatMode,
    pub has_next: bool,
    pub has_previous: bool,
}
