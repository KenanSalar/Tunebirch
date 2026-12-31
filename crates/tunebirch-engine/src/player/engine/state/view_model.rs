//! The projections `with_state_emit` publishes, and the derived fields they share.

use super::PlayerState;
use crate::player::engine::queue::current_index_to_i32;
use crate::player::engine::types::PlaybackSource;
use tunebirch_core::player::view_model::{PlayerViewModel, QueueViewModel};

impl PlayerState {
    fn progress_percent(&self) -> f64 {
        if self.duration_ms > 0 {
            (ms_to_f64(self.position_ms) / ms_to_f64(self.duration_ms)) * 100.0
        } else {
            0.0
        }
    }

    fn has_next(&self) -> bool {
        self.source_allows(PlaybackSource::advances_queue) && self.queue.has_next()
    }

    fn has_previous(&self) -> bool {
        self.source_allows(PlaybackSource::advances_queue) && self.queue.has_previous()
    }

    pub fn to_view_model(&self) -> PlayerViewModel {
        PlayerViewModel {
            status: self.status,
            current_track: self.current_track().cloned(),
            position_ms: self.position_ms,
            duration_ms: self.duration_ms,
            position_stamp: self.position_stamp,
            progress_percent: self.progress_percent(),
            volume: self.volume,
            is_muted: self.is_muted,
            playback_speed: self.playback_speed,
            gapless_enabled: self.gapless_enabled,
            sleep_at_track_end: self.track_end_stop.sleep_timer,
            radio: self.station().cloned(),
            has_next: self.has_next(),
            has_previous: self.has_previous(),
            shuffle_enabled: self.queue.shuffle_enabled,
            repeat_mode: self.queue.repeat_mode,
        }
    }

    pub fn to_queue_view_model(&self) -> QueueViewModel {
        QueueViewModel {
            ids: self.queue.play_ids(),
            queue_index: current_index_to_i32(self.queue.playing_index()),
            upcoming_from: self.queue.upcoming_from(),
            shuffle_enabled: self.queue.shuffle_enabled,
            shuffle_mode: self.queue.shuffle_mode,
            repeat_mode: self.queue.repeat_mode,
            has_next: self.has_next(),
            has_previous: self.has_previous(),
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "ms positions are < 2^53; widening to f64 is lossless for any real audio duration"
)]
fn ms_to_f64(ms: u64) -> f64 {
    ms as f64
}
