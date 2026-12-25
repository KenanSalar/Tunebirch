use std::sync::Arc;

use crate::library::queue::save_playback;
use crate::state::AppState;
use crate::tasks::TaskSpawner;
use tunebirch_engine::player::engine::handlers::{
    PlaybackMonitorContext, SnapshotSink, spawn_playback_monitor,
};

pub fn spawn(spawner: &TaskSpawner, state: &AppState) {
    let db = state.db.clone();
    let paths = Arc::clone(&state.paths);
    let save: SnapshotSink = Arc::new(move |snapshot| {
        let db = db.clone();
        let paths = Arc::clone(&paths);
        Box::pin(async move { save_playback(&db, &paths, snapshot).await })
    });

    spawn_playback_monitor(
        &spawner.tracker,
        PlaybackMonitorContext {
            shutdown_token: spawner.shutdown.clone(),
            player_state: state.player_state.clone(),
            engine: state.engine.clone(),
            sinks: state.sinks.clone(),
            position_tx: state.position_tx.clone(),
            signal_path_tx: state.signal_path_tx.clone(),
            save,
        },
    );
    log::info!("Playback monitor started");
}
