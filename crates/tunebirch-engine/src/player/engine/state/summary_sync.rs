//! Library edits reaching the track records the live state holds: a list-row edit patches the
//! playing track at once, and the app's window task re-reads every record after each queue move
//! and library change.

use std::sync::Arc;

use super::{PlayerStateHandle, lock_state, lock_state_mut, with_state_emit};
use crate::player::engine::sinks::PlayerSinks;
use tunebirch_core::entities::track::{TrackAudio, TrackSummary};

/// Applies a list-row edit (a heart, the stars) to the playing track where it is one of `ids`,
/// skipping the emit in the common case where it isn't.
pub fn sync_current_track_if_in(
    state: &PlayerStateHandle,
    sinks: &PlayerSinks,
    ids: &[i64],
    apply: impl FnOnce(&mut TrackSummary),
) {
    if !is_playing_one_of(state, ids) {
        return;
    }
    with_state_emit(state, sinks, |s| {
        // Re-checked under the emit lock: the track may have advanced since.
        if let Some(track) = s.current_track_mut()
            && ids.contains(&track.id)
        {
            apply(Arc::make_mut(track));
        }
    });
}

/// Whether `ids` holds the playing track, an answer a write re-checks under its own lock.
pub fn is_playing_one_of(state: &PlayerStateHandle, ids: &[i64]) -> bool {
    lock_state(state).current_track().is_some_and(|track| ids.contains(&track.id))
}

/// Which records [`window_wanted`] asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowFill {
    /// The ones the window lacks, after the queue moved.
    Missing,
    /// Every one the state holds, after a library change that may have rewritten any of them.
    All,
}

/// `All` adds the playing track where the window doesn't name it, as a queue cleared under it
/// leaves it.
pub fn window_wanted(state: &PlayerStateHandle, fill: WindowFill) -> Vec<i64> {
    let s = lock_state(state);
    let wanted = s.queue.window_ids();
    match fill {
        WindowFill::Missing => s.window.missing(&wanted),
        WindowFill::All => {
            let mut ids = wanted;
            if let Some(playing) = s.current_track().map(|track| track.id)
                && !ids.contains(&playing)
            {
                ids.push(playing);
            }
            ids
        }
    }
}

/// The window's tracks no gain reaches, for a loudness pass to measure ahead of its backlog: the
/// playing one, the two behind and those about to play.
pub fn window_ungained(state: &PlayerStateHandle) -> Vec<i64> {
    lock_state(state).window.ungained()
}

/// The audio of the track on the deck and of the one the queue moves onto after it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayingAndNext {
    pub playing: Option<TrackAudio>,
    /// `None` at the queue's end and while the window has yet to hold its record. The playing one
    /// again under `RepeatMode::One`.
    pub next: Option<TrackAudio>,
}

/// Neither for a station or an empty deck, whatever the queue underneath holds.
pub fn playing_and_next(state: &PlayerStateHandle) -> PlayingAndNext {
    let s = lock_state(state);
    let Some(playing) = s.current_track() else {
        return PlayingAndNext::default();
    };
    PlayingAndNext {
        playing: Some(playing.audio()),
        next: s.next_record().map(|record| record.audio()),
    }
}

/// Seats what the window task fetched against the queue as it stands now. Only a changed playing
/// track emits, which is how a retag reaches Now Playing.
pub fn seat_window_records(
    state: &PlayerStateHandle,
    sinks: &PlayerSinks,
    fresh: Vec<TrackSummary>,
) {
    let fresh: Vec<Arc<TrackSummary>> = fresh.into_iter().map(Arc::new).collect();
    let playing_moved = {
        let mut s = lock_state_mut(state);
        let wanted = s.queue.window_ids();
        s.window.seat(&wanted, fresh.iter().cloned());
        s.current_track().and_then(|track| {
            fresh
                .iter()
                .find(|&record| record.id == track.id && differs_beyond_position(record, track))
                .cloned()
        })
    };
    let Some(record) = playing_moved else {
        return;
    };
    with_state_emit(state, sinks, |s| {
        // Re-checked under the emit lock: the track may have changed since the read above.
        if let Some(track) = s.current_track_mut()
            && track.id == record.id
        {
            *track = record;
        }
    });
}

/// Whether `fresh` reads differently from `held` in anything but `last_position`, which the
/// periodic save rewrites as the track plays and so says nothing about an edit.
fn differs_beyond_position(fresh: &TrackSummary, held: &TrackSummary) -> bool {
    TrackSummary { last_position: held.last_position, ..fresh.clone() } != *held
}
