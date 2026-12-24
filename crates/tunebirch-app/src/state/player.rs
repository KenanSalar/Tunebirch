//! What the views and the binary may do with the player beside asking `library` to drive it: read
//! it, follow it, and close its output on the way out.

use std::sync::Arc;

use tokio::sync::watch;

use super::AppState;
use tunebirch_core::player::view_model::{PlayerViewModel, PositionTick, QueueViewModel};
use tunebirch_engine::player::engine::signal_path::SignalPath;
use tunebirch_engine::player::engine::state::{PlayerStateGuard, lock_state, republish};
use tunebirch_playback::player::playback::visualizer::VisualizerShared;

impl AppState {
    /// The guard has to drop before any `library::playback` call, which takes the same lock.
    pub fn player(&self) -> PlayerStateGuard<'_> {
        lock_state(&self.player_state)
    }

    pub fn subscribe_player(&self) -> watch::Receiver<Option<PlayerViewModel>> {
        self.sinks.view_model.subscribe()
    }

    /// Hears only a change to the queue, where [`Self::subscribe_player`] hears every one.
    pub fn subscribe_queue(&self) -> watch::Receiver<Option<QueueViewModel>> {
        self.sinks.queue.subscribe()
    }

    pub fn subscribe_position(&self) -> watch::Receiver<Option<PositionTick>> {
        self.position_tx.subscribe()
    }

    /// What the playing source goes through on its way to the device, `None` while stopped.
    pub fn subscribe_signal_path(&self) -> watch::Receiver<Option<SignalPath>> {
        self.signal_path_tx.subscribe()
    }

    /// [`republish`] over this state's handles.
    pub fn republish_player(&self) {
        republish(&self.player_state, &self.sinks);
    }

    /// What the visualizer draws from, and the switch that arms it.
    pub fn visualizer(&self) -> Arc<VisualizerShared> {
        self.engine.visualizer()
    }

    /// For the exit path alone, the output closing for good.
    pub fn close_output(&self) {
        self.engine.close_output();
    }
}
