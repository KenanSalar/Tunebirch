//! Fixtures for the transport suites. `#[doc(hidden)] pub` rather than `#[cfg(test)]` because
//! suites in other crates read them, as `DbPool::test_pool` is.

use crate::player::engine::backend::TrackStart;
use crate::player::engine::queue::{QueueCut, QueueEntry, QueueState};
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_playback::player::playback::replaygain::TrackReplayGain;

/// The whole file at `path`, as a track no cue sheet claims plays.
pub fn whole_file(path: &str) -> TrackAudio {
    TrackAudio { path: path.to_owned(), span: None }
}

/// `audio` from its top at unity volume and speed, so a suite spells only what it varies.
pub fn test_start(audio: TrackAudio, replaygain: TrackReplayGain) -> TrackStart {
    TrackStart { audio, replaygain, volume: 1.0, speed: 1.0, start_position_ms: None }
}

/// A queue of `ids` in their own order, nothing playing.
pub fn queue_of(ids: &[i64]) -> QueueState {
    let mut q = QueueState::default();
    q.add_tracks(ids);
    q
}

/// Cuts the rows at play-order indices `rows`, resolved to entries as the panel resolves a click.
pub fn cut_rows(queue: &mut QueueState, rows: &[usize]) -> Option<QueueCut> {
    let entries: Vec<QueueEntry> = rows.iter().filter_map(|&row| queue.entry_at(row)).collect();
    queue.cut(&entries)
}
