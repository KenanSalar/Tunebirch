//! The seek bar's shape of the playing track as everything outside its task sees it: the switch, and
//! the envelope to draw.

use std::mem::discriminant;
use std::sync::Arc;

use tokio::sync::watch;

use tunebirch_core::entities::envelope::TrackEnvelope;

/// What there is to draw of the playing track.
#[derive(Clone, Default)]
pub enum PlayingEnvelope {
    /// Switched off, no track playing, or one that won't read.
    #[default]
    Unavailable,
    /// Or waiting for another track's read to stop.
    Reading,
    Read(Arc<TrackEnvelope>),
}

impl PlayingEnvelope {
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Read(held), Self::Read(envelope)) => Arc::ptr_eq(held, envelope),
            _ => discriminant(self) == discriminant(other),
        }
    }
}

pub struct SeekBarsControl {
    /// A channel rather than a flag, so flipping it is what wakes the task.
    enabled: watch::Sender<bool>,
    playing: watch::Sender<PlayingEnvelope>,
}

impl SeekBarsControl {
    pub fn new(enabled: bool) -> Self {
        Self { enabled: watch::Sender::new(enabled), playing: watch::Sender::default() }
    }

    /// Takes effect at once, ahead of the persist.
    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.send_replace(enabled);
    }

    pub fn subscribe_playing(&self) -> watch::Receiver<PlayingEnvelope> {
        self.playing.subscribe()
    }

    pub(crate) fn subscribe_enabled(&self) -> watch::Receiver<bool> {
        self.enabled.subscribe()
    }

    /// Wakes a subscriber only for something else to draw, the task publishing on every wake.
    pub(crate) fn publish(&self, playing: PlayingEnvelope) {
        self.playing.send_if_modified(|held| {
            let changed = !held.is_same(&playing);
            if changed {
                *held = playing;
            }
            changed
        });
    }
}

#[cfg(test)]
#[path = "tests/seek_bars_tests.rs"]
mod tests;
