use std::sync::Arc;

use tokio::sync::watch;

use super::state::AwaitedStart;
use tunebirch_core::player::events::MediaControlsSync;
use tunebirch_core::player::view_model::{PlayerViewModel, QueueViewModel};

/// What `with_state_emit` publishes into, `Option` payloads because there is no meaningful view
/// model at startup.
pub struct PlayerSinks {
    pub view_model: watch::Sender<Option<PlayerViewModel>>,
    pub queue: watch::Sender<Option<QueueViewModel>>,
    pub media_controls: Option<Arc<dyn MediaControlsSync>>,
    /// The newest track start owed to a record the window lacked, for the app's window task to
    /// fetch and run. Only the newest matters: a later transition supersedes an earlier one.
    pub awaited_start: watch::Sender<Option<AwaitedStart>>,
}
