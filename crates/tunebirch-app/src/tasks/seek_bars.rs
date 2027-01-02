//! Reads how loud the playing track and the one after it are along their length, for the seek bar to
//! draw, and keeps the last few. Switched off, it holds nothing and ignores the player.
//!
//! What to read is asked of the player on each of its publishes rather than taken from the queue's:
//! a start that waited for its record and a return from a station change what plays and leave the
//! queue as it was.

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Instant;

use lru::LruCache;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use crate::state::{AppState, PlayingEnvelope};
use crate::tasks::TaskSpawner;
use tunebirch_audio::blocks::Stopped;
use tunebirch_audio::envelope::read_envelope;
use tunebirch_core::entities::envelope::TrackEnvelope;
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_core::error::describe;
use tunebirch_engine::player::engine::state::{PlayingAndNext, playing_and_next};
use tunebirch_platform::services::platform::background_priority;

/// How many tracks stay held, so going back to one draws it at once.
const HELD_TRACKS: NonZeroUsize = match NonZeroUsize::new(8) {
    Some(n) => n,
    None => panic!("HELD_TRACKS > 0"),
};

pub fn spawn(spawner: &TaskSpawner, state: &AppState) {
    let player_state = state.player_state.clone();
    let seek_bars = state.seek_bars.clone();
    let mut enabled_rx = state.seek_bars.subscribe_enabled();
    let mut player_rx = state.subscribe_player();
    let mut filled_rx = state.queue_window_filled.subscribe();

    spawner.spawn_cancellable(move |shutdown| async move {
        let mut envelopes = Envelopes::new(shutdown.clone());
        loop {
            let enabled = *enabled_rx.borrow_and_update();
            if enabled {
                let wanted = playing_and_next(&player_state);
                let playing = wanted.playing.clone();
                // Ahead of the publish: a read that can't start is held as one that failed, and
                // nothing wakes the task again to say so.
                envelopes.read_missing(wanted);
                seek_bars.publish(playing.map_or_default(|audio| envelopes.state_of(&audio)));
            } else {
                envelopes.clear();
                seek_bars.publish(PlayingEnvelope::Unavailable);
            }

            let changed = tokio::select! {
                biased;
                () = shutdown.cancelled() => break,
                changed = enabled_rx.changed() => changed,
                changed = player_rx.changed(), if enabled => changed,
                changed = filled_rx.changed(), if enabled => changed,
                () = envelopes.finish_read() => Ok(()),
            };
            if changed.is_err() {
                break;
            }
        }
        log::info!("Seek bars task stopped");
    });

    log::info!("Seek bars task started");
}

type Outcome = Result<Option<TrackEnvelope>, Stopped>;

/// The envelopes held, and the one read filling them.
struct Envelopes {
    /// `None` for a track that wouldn't read, so it isn't tried again on every wake.
    held: LruCache<TrackAudio, Option<Arc<TrackEnvelope>>>,
    /// Kept until its thread ends, a stopped one included. An open can't be stopped, so starting
    /// the next one regardless would pile up threads behind a slow drive.
    reading: Option<Reading>,
    shutdown: CancellationToken,
}

struct Reading {
    audio: TrackAudio,
    stop: CancellationToken,
    outcome: oneshot::Receiver<Outcome>,
}

impl Envelopes {
    fn new(shutdown: CancellationToken) -> Self {
        Self { held: LruCache::new(HELD_TRACKS), reading: None, shutdown }
    }

    fn state_of(&mut self, audio: &TrackAudio) -> PlayingEnvelope {
        match self.held.get(audio) {
            Some(Some(envelope)) => PlayingEnvelope::Read(Arc::clone(envelope)),
            Some(None) => PlayingEnvelope::Unavailable,
            None => PlayingEnvelope::Reading,
        }
    }

    fn clear(&mut self) {
        self.held.clear();
        if let Some(reading) = &self.reading {
            reading.stop.cancel();
        }
    }

    /// Reads the first of `wanted` not held, the playing track ahead of the next. A read under way
    /// for any other track is stopped, and its end wakes the task to start this one.
    fn read_missing(&mut self, wanted: PlayingAndNext) {
        let wanted = [wanted.playing, wanted.next];
        // Or holding the playing track's read could drop the next one's, only to read it again.
        for audio in wanted.iter().flatten() {
            self.held.promote(audio);
        }
        let missing = wanted.into_iter().flatten().find(|audio| !self.held.contains(audio));
        if let Some(reading) = &self.reading {
            if missing.as_ref() != Some(&reading.audio) {
                reading.stop.cancel();
            }
            return;
        }
        if let Some(audio) = missing {
            self.start(audio);
        }
    }

    fn start(&mut self, audio: TrackAudio) {
        let stop = self.shutdown.child_token();
        let (done, outcome) = oneshot::channel();
        let job = {
            let audio = audio.clone();
            let stop = stop.clone();
            move || {
                background_priority::lower_current_thread();
                // Nobody is left to hear it once the task has ended.
                let _ = done.send(read(&audio, &stop));
            }
        };
        match std::thread::Builder::new().name("seek-bars".to_owned()).spawn(job) {
            Ok(_detached) => self.reading = Some(Reading { audio, stop, outcome }),
            Err(e) => {
                log::warn!("Cannot start reading the seek bar's shape: {}", describe(&e));
                self.held.put(audio, None);
            }
        }
    }

    /// Waits for the read under way and holds what it found. Pending while there is none.
    async fn finish_read(&mut self) {
        let Some(reading) = &mut self.reading else {
            return std::future::pending().await;
        };
        // Dropped unsent only by a panicked thread, which counts as a file that won't read.
        let outcome = (&mut reading.outcome).await.unwrap_or(Ok(None));
        if let Ok(envelope) = outcome {
            self.held.put(reading.audio.clone(), envelope.map(Arc::new));
        }
        self.reading = None;
    }
}

fn read(audio: &TrackAudio, stop: &CancellationToken) -> Outcome {
    let started = Instant::now();
    let outcome = read_envelope(audio, || stop.is_cancelled());
    let took = started.elapsed();
    match &outcome {
        Ok(Some(_)) => log::debug!("Seek bars: read {audio} ({took:?})"),
        // `read_envelope` has logged any failure to open or finish it.
        Ok(None) => {}
        Err(Stopped) => log::debug!("Seek bars: stopped reading {audio} ({took:?})"),
    }
    outcome
}

#[cfg(test)]
#[path = "tests/seek_bars_tests.rs"]
mod tests;
