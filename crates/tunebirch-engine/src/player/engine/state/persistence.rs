//! Both directions of `queue.json`: the snapshot a save writes, and the restore that seats it back
//! at boot.

use std::sync::Arc;

use super::{PlayerAction, PlayerState, duration_ms_of};
use crate::player::engine::queue::QueueState;
use crate::player::engine::types::{PersistedPlayback, PlaybackSource};
use tunebirch_core::entities::track::TrackSummary;
use tunebirch_core::player::now_playing::RadioNowPlaying;
use tunebirch_core::player::status::PlaybackStatus;

/// What a save writes down, in two halves for the two places that hold them.
pub struct PlaybackSnapshot {
    /// The track a restart resumes and the milliseconds into it, kept on its row.
    pub track: Option<(i64, u64)>,
    /// What `queue.json` holds.
    pub playback: PersistedPlayback,
}

impl PlayerState {
    pub fn playback_snapshot(&self) -> PlaybackSnapshot {
        PlaybackSnapshot { track: self.resume_point(), playback: self.to_persisted() }
    }

    /// Takes the whole state, a station riding beside the queue rather than in it.
    pub(super) fn to_persisted(&self) -> PersistedPlayback {
        PersistedPlayback {
            queue: self.queue.to_persistable(),
            // A station with no row cannot be looked back up, so there is nothing to write down.
            station_id: self.station().map(|s| s.station_id).filter(|id| *id != 0),
        }
    }

    /// The track a restart seats and how far into it. With the playing track gone from the queue
    /// that is the row which took its place, from the top, the position being the gone track's.
    pub(super) fn resume_point(&self) -> Option<(i64, u64)> {
        if self.queue.playing_left() {
            return self.queue.current_id().map(|id| (id, 0));
        }
        self.current_track().map(|track| (track.id, self.position_ms))
    }
}

/// Seats a restored queue and its window's records, the current track where it was left.
/// `library::queue::restore_persisted_playback` has already dropped the ids whose rows are gone.
pub fn restore_queue(state: &mut PlayerState, queue: QueueState, records: Vec<Arc<TrackSummary>>) {
    state.queue = queue;
    state.window.seat(&state.queue.window_ids(), records);

    if let Some(track) = state.queue.current_id().and_then(|id| state.record(id)) {
        state.duration_ms = duration_ms_of(&track);
        state.position_ms = u64::try_from(track.last_position.max(0)).unwrap_or(0);
        state.source = Some(PlaybackSource::Track(track));
    }
}

/// Puts a station back over the queue, `Paused` with its session ended: the one status holding a
/// station with no connection, which `player_play` reopens from. The caller owes an
/// `emit_and_execute` for the speed pin, boot restoring a rate from `settings.json`.
pub fn restore_station(
    state: &mut PlayerState,
    station: Arc<RadioNowPlaying>,
) -> Vec<PlayerAction> {
    state.source = Some(PlaybackSource::Station(station));
    state.end_stream_session();
    state.status = PlaybackStatus::Paused;
    state.duration_ms = 0;
    state.position_ms = 0;
    state.pin_speed_for_station().into_iter().collect()
}
