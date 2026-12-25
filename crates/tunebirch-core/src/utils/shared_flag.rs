//! A bool the UI sets and a worker reads.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A settings toggle's mirror, or a hold the UI lifts, that a worker reads without the disk.
///
/// The UI writes the mirror **synchronously before** spawning the persist, so a task that fires in
/// the gap sees the new value. `Relaxed`, nothing being published alongside it.
#[derive(Clone)]
pub struct SharedFlag(Arc<AtomicBool>);

impl SharedFlag {
    pub fn new(value: bool) -> Self {
        Self(Arc::new(AtomicBool::new(value)))
    }

    pub fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn set(&self, value: bool) {
        self.0.store(value, Ordering::Relaxed);
    }
}
