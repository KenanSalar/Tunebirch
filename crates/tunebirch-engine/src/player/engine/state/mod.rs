use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{MutexGuard, TryLockError};

use super::queue::{ClearedQueue, QueueCut, QueueEntry, QueueState, ShuffleOrder};
use super::queue_window::TrackWindow;
use super::sinks::PlayerSinks;
use super::types::PlaybackSource;
use transport::SeatedStart;
use tunebirch_core::entities::track::TrackSummary;
use tunebirch_core::player::now_playing::RadioNowPlaying;
use tunebirch_core::player::status::PlaybackStatus;

mod action;
mod persistence;
mod replaced;
mod station;
mod summary_sync;
mod transport;
mod view_model;

pub use action::{AwaitedStart, PlayerAction};
pub use persistence::{PlaybackSnapshot, restore_queue, restore_station};
pub use replaced::ReplacedQueue;
pub use summary_sync::{
    PlayingAndNext, WindowFill, is_playing_one_of, playing_and_next, seat_window_records,
    sync_current_track_if_in, window_ungained, window_wanted,
};
pub use transport::{
    ReleaseDecision, StagedTrack, play_track_inner, resume_from_stopped, stop_end_of_queue,
};

/// Restart-from-beginning threshold for Previous command (ms).
pub const RESTART_THRESHOLD_MS: u64 = 3000;

fn duration_ms_of(track: &TrackSummary) -> u64 {
    u64::try_from(track.duration_ms.max(0)).unwrap_or(0)
}

pub struct PlayerState {
    pub status: PlaybackStatus,
    pub source: Option<PlaybackSource>,
    pub(crate) seated: SeatedStart,
    pub position_ms: u64,
    pub duration_ms: u64,
    /// Orders every published position across the two channels it travels on, so
    /// `ui::shell::bridge::ShownPosition` can drop the older of two arriving out of order.
    pub position_stamp: u64,
    pub volume: u32,
    pub is_muted: bool,
    pub pre_mute_volume: u32,
    pub playback_speed: f64,
    pub gapless_enabled: bool,
    pub track_end_stop: TrackEndStop,
    /// Bumped by every transition that starts or ends a station session, so a connect finishing
    /// after the user moved on is refused rather than played late.
    pub radio_generation: u64,
    pub queue: QueueState,
    /// The records around the queue's current slot, all a transition reads beyond the ids.
    pub window: TrackWindow,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            status: PlaybackStatus::Stopped,
            source: None,
            seated: SeatedStart::default(),
            position_ms: 0,
            duration_ms: 0,
            position_stamp: 0,
            volume: 100,
            is_muted: false,
            pre_mute_volume: 100,
            playback_speed: 1.0,
            gapless_enabled: true,
            track_end_stop: TrackEndStop::default(),
            radio_generation: 0,
            queue: QueueState::default(),
            window: TrackWindow::default(),
        }
    }
}

/// Who has asked the monitor to stop at the next end of stream instead of advancing. Session-only.
/// Armed once the next track has staged, it stops at that track's end instead, the gapless advance
/// never reading it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackEndStop {
    /// The sleep timer's end-of-track mode, disarmed by the stop it causes.
    pub sleep_timer: bool,
    /// The lyrics timing editor, held for as long as it is open, so a replay stops again.
    pub timing_editor: bool,
}

impl TrackEndStop {
    pub fn armed(self) -> bool {
        self.sleep_timer || self.timing_editor
    }
}

/// `PlayerState` behind its mutex, with a status mirror so an idle monitor skips the lock.
pub struct PlayerStateHandle {
    mutex: std::sync::Mutex<PlayerState>,
    pub(crate) status_atomic: AtomicU8,
    /// Held across a mutation and its side effects, so mutation order is side-effect order across
    /// tasks, and across the monitor's read and publish. Never held across an `.await`.
    exec_lock: std::sync::Mutex<()>,
    /// The newest seek not yet applied. Recorded where requests still arrive in order and taken
    /// under `exec_lock`, so a burst lands on its last request whatever order its tasks reach the
    /// transport in.
    seek_target: parking_lot::Mutex<Option<u64>>,
}

impl Default for PlayerStateHandle {
    fn default() -> Self {
        Self::new(PlayerState::default())
    }
}

impl PlayerStateHandle {
    /// The status mirror starts at `state`'s status, and only an emit moves it from there.
    pub fn new(state: PlayerState) -> Self {
        Self {
            status_atomic: AtomicU8::new(state.status as u8),
            mutex: std::sync::Mutex::new(state),
            exec_lock: std::sync::Mutex::new(()),
            seek_target: parking_lot::Mutex::new(None),
        }
    }

    /// Off the status mirror, so a caller asking on a timer takes no lock.
    pub fn is_playing(&self) -> bool {
        self.status_atomic.load(Ordering::Relaxed) == PlaybackStatus::Playing as u8
    }

    /// Recovers from poison: the guard carries no data, only the order.
    pub(crate) fn lock_exec(&self) -> MutexGuard<'_, ()> {
        self.exec_lock.lock().unwrap_or_else(|poisoned| {
            log::error!("PlayerState exec lock was poisoned, recovering");
            poisoned.into_inner()
        })
    }

    /// [`Self::lock_exec`] for a caller that would rather skip than wait behind a transport op,
    /// `None` while one holds it.
    pub(crate) fn try_lock_exec(&self) -> Option<MutexGuard<'_, ()>> {
        match self.exec_lock.try_lock() {
            Ok(guard) => Some(guard),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(poisoned)) => {
                log::error!("PlayerState exec lock was poisoned, recovering");
                Some(poisoned.into_inner())
            }
        }
    }

    /// Supersedes any seek not yet applied.
    pub fn request_seek(&self, position_ms: u64) {
        *self.seek_target.lock() = Some(position_ms);
    }

    /// Called inside `emit_and_execute`; `None` once an earlier call applied the newest.
    pub fn take_seek(&self) -> Option<u64> {
        self.seek_target.lock().take()
    }
}

impl PlayerState {
    /// The track on the deck, or `None` when the source is a live one or there is none.
    pub fn current_track(&self) -> Option<&Arc<TrackSummary>> {
        self.source.as_ref().and_then(PlaybackSource::track)
    }

    /// The track on the deck, for the two writers that mutate it in place.
    pub fn current_track_mut(&mut self) -> Option<&mut Arc<TrackSummary>> {
        self.source.as_mut().and_then(PlaybackSource::track_mut)
    }

    /// Shuffles the queue. With no track seated and no row current, the first row becomes current,
    /// for Play to start.
    pub fn shuffle_queue<R: rand::Rng + ?Sized>(&mut self, order: &ShuffleOrder, rng: &mut R) {
        self.queue.shuffle(order, rng);
        let nothing_to_play = self.current_track().is_none() && self.queue.current_index.is_none();
        if nothing_to_play && !self.queue.is_empty() {
            self.queue.current_index = Some(0);
        }
    }

    /// Takes the queue rows `entries` name. A seated track whose row goes plays on, the row that
    /// took its place next.
    pub fn cut_queue(&mut self, entries: &[QueueEntry]) -> Option<QueueCut> {
        let cut = self.queue.cut(entries);
        self.close_gap_unless_seated();
        cut
    }

    pub fn restore_queue_cuts<R: rand::Rng + ?Sized>(
        &mut self,
        cuts: Vec<QueueCut>,
        order: Option<&ShuffleOrder>,
        rng: &mut R,
    ) {
        self.queue.restore_cuts(cuts, order, rng);
        self.close_gap_unless_seated();
    }

    pub fn restore_cleared_queue<R: rand::Rng + ?Sized>(
        &mut self,
        cleared: Vec<ClearedQueue>,
        order: Option<&ShuffleOrder>,
        rng: &mut R,
    ) {
        self.queue.restore_cleared(cleared, order, rng);
        self.close_gap_unless_seated();
    }

    /// With no track seated nothing plays on to leave a gap for, so a removal or a restore that
    /// opened one closes it.
    fn close_gap_unless_seated(&mut self) {
        if self.current_track().is_none() {
            self.queue.close_gap();
        }
    }

    /// The record for queued track `id`, from the window or, where it is the one playing, the deck.
    pub fn record(&self, id: i64) -> Option<Arc<TrackSummary>> {
        self.window.get(id).or_else(|| self.current_track().filter(|track| track.id == id)).cloned()
    }

    /// [`Self::record`] for the queue's next track.
    pub fn next_record(&self) -> Option<Arc<TrackSummary>> {
        self.queue.peek_next().and_then(|id| self.record(id))
    }

    /// The station on the deck, including through the stretch where it is still connecting.
    pub fn station(&self) -> Option<&Arc<RadioNowPlaying>> {
        self.source.as_ref().and_then(PlaybackSource::station)
    }

    pub fn station_mut(&mut self) -> Option<&mut Arc<RadioNowPlaying>> {
        self.source.as_mut().and_then(PlaybackSource::station_mut)
    }

    /// Only for questions about a station itself; everything else asks [`Self::source_allows`],
    /// so a third kind of source isn't taken for a file.
    fn is_radio(&self) -> bool {
        self.station().is_some()
    }

    /// An empty deck permits everything: a loaded queue with nothing on the deck still offers
    /// Next.
    pub fn source_allows(&self, capability: fn(&PlaybackSource) -> bool) -> bool {
        self.source.as_ref().is_none_or(capability)
    }

    /// Advance [`Self::position_stamp`] for a publish carrying `position_ms`.
    pub fn stamp_position(&mut self) {
        self.position_stamp += 1;
    }
}

/// The player state, locked and read-only: a change goes through [`with_state_emit`], which
/// publishes it.
#[must_use = "the state unlocks as soon as this drops"]
pub struct PlayerStateGuard<'a>(MutexGuard<'a, PlayerState>);

impl Deref for PlayerStateGuard<'_> {
    type Target = PlayerState;

    fn deref(&self) -> &PlayerState {
        &self.0
    }
}

pub fn lock_state(handle: &PlayerStateHandle) -> PlayerStateGuard<'_> {
    PlayerStateGuard(lock_state_mut(handle))
}

/// For a writer that publishes its own change, or changes nothing a view model carries.
///
/// Recovers from poison: a possibly inconsistent state beats a media player that crashes.
pub(crate) fn lock_state_mut(handle: &PlayerStateHandle) -> MutexGuard<'_, PlayerState> {
    handle.mutex.lock().unwrap_or_else(|poisoned| {
        log::error!("PlayerState mutex was poisoned, recovering");
        poisoned.into_inner()
    })
}

/// Mutates the state and publishes its view model after dropping the lock, so no mutation can
/// forget to; the queue's only when its version moved. A caller running the actions `f` returns
/// holds `exec_lock` across this call and their run, as `emit_and_execute` does.
pub fn with_state_emit<F, R>(state: &PlayerStateHandle, sinks: &PlayerSinks, f: F) -> R
where
    F: FnOnce(&mut PlayerState) -> R,
{
    let mut guard = lock_state_mut(state);
    let queue_version_before = guard.queue.version;
    let result = f(&mut guard);
    guard.stamp_position();
    state.status_atomic.store(guard.status as u8, Ordering::Relaxed);
    let vm = guard.to_view_model();
    let queue_vm = if guard.queue.version == queue_version_before {
        None
    } else {
        Some(guard.to_queue_view_model())
    };
    drop(guard);

    if let Some(qvm) = queue_vm {
        let _ = sinks.queue.send(Some(qvm));
    }
    if let Some(mc) = sinks.media_controls.as_ref() {
        mc.sync(&vm);
    }
    let _ = sinks.view_model.send(Some(vm));

    result
}

/// Publishes the state as it stands, for a listener that ignored the last publish and won't see
/// another until something moves.
pub fn republish(state: &PlayerStateHandle, sinks: &PlayerSinks) {
    with_state_emit(state, sinks, |_| {});
}

#[cfg(test)]
#[path = "../tests/state_tests.rs"]
mod tests;
