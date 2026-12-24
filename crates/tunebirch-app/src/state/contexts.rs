//! [`PlaybackContext`], the one dependency slice of [`AppState`], taken by `library::playback::*`.
//!
//! No second context exists: elsewhere in `library` a function takes the one field it reads or the
//! whole state, and a struct between the two would only rename one of them. The context owns its
//! `Arc`s rather than borrowing from `AppState`, so building one is a clone per field and it moves
//! into an `async move` without a lifetime to satisfy.

use std::sync::{Arc, OnceLock};

use tunebirch_core::config::Paths;
use tunebirch_core::utils::online_switch::{OnlineSwitch, Radio};
use tunebirch_engine::player::engine::backend::PlaybackEngine;
use tunebirch_engine::player::engine::event_sink::PlayerSinks;
use tunebirch_engine::player::engine::state::{PlayerAction, PlayerState, PlayerStateHandle};
use tunebirch_store::database::DbPool;

use super::{AppState, Signal};

/// Dependency slice consumed by `library::playback::*`.
#[derive(Clone)]
pub struct PlaybackContext {
    pub player_state: Arc<PlayerStateHandle>,
    pub sinks: Arc<PlayerSinks>,
    pub engine: Arc<PlaybackEngine>,
    pub db: DbPool,
    pub paths: Arc<Paths>,
    /// [`AppState::http_client_cell`], so a station opens on the one pool with its User-Agent.
    /// Carried rather than passed per call, resuming a paused station being a transport command
    /// like any other and `player_play` having only this.
    pub http: Arc<OnceLock<reqwest::Client>>,
    /// [`AppState::radio_enabled`], which a station's client is handed out against.
    pub radio_enabled: OnlineSwitch<Radio>,
    /// [`AppState::output_changed`], carried so the one function that aims the engine bumps it.
    pub output_changed: Signal,
}

impl PlaybackContext {
    /// [`tunebirch_engine::player::engine::actions::emit_and_execute`] over this context's handles,
    /// so the call sites stay one-liners through the shared execution lock.
    pub fn emit_and_execute<F>(&self, f: F)
    where
        F: FnOnce(&mut PlayerState) -> Vec<PlayerAction>,
    {
        tunebirch_engine::player::engine::actions::emit_and_execute(
            &*self.engine,
            &self.player_state,
            &self.sinks,
            f,
        );
    }
}

impl AppState {
    /// Snapshot a [`PlaybackContext`] from the live state.
    pub fn playback_ctx(&self) -> PlaybackContext {
        PlaybackContext {
            player_state: self.player_state.clone(),
            sinks: self.sinks.clone(),
            engine: self.engine.clone(),
            db: self.db.clone(),
            paths: self.paths.clone(),
            http: self.http_client_cell(),
            radio_enabled: self.radio_enabled.clone(),
            output_changed: self.output_changed.clone(),
        }
    }
}
