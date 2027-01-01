//! The seek bar's shape of the playing track as everything outside its task sees it: the switch, and
//! the envelope to draw.

use std::sync::Arc;

use tokio::sync::watch;

use tunebirch_core::entities::envelope::TrackEnvelope;

pub struct SeekBarsControl {
    /// A channel rather than a flag, so flipping it is what wakes the task.
    enabled: watch::Sender<bool>,
    playing: watch::Sender<Option<Arc<TrackEnvelope>>>,
}

impl SeekBarsControl {
    pub fn new(enabled: bool) -> Self {
        Self { enabled: watch::Sender::new(enabled), playing: watch::Sender::new(None) }
    }

    /// Takes effect at once, ahead of the persist.
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.send_replace(enabled);
    }

    /// The playing track's envelope, `None` while it is read, where it can't be, and switched off.
    pub fn subscribe_playing(&self) -> watch::Receiver<Option<Arc<TrackEnvelope>>> {
        self.playing.subscribe()
    }

    pub(crate) fn subscribe_enabled(&self) -> watch::Receiver<bool> {
        self.enabled.subscribe()
    }

    /// Wakes a subscriber only for another envelope, the task asking on every player publish.
    pub(crate) fn publish(&self, envelope: Option<Arc<TrackEnvelope>>) {
        self.playing.send_if_modified(|held| {
            let same = match (&*held, &envelope) {
                (Some(held), Some(envelope)) => Arc::ptr_eq(held, envelope),
                (None, None) => true,
                _ => false,
            };
            if !same {
                *held = envelope;
            }
            !same
        });
    }
}
