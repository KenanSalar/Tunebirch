//! How loud a track is along its length. Decoded through [`FileDecoder::open_track`], the decoder a
//! deck plays from, so a cue track gives its own part of the file and nothing around it.

use std::time::Duration;

use tunebirch_core::entities::envelope::TrackEnvelope;
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_core::error::describe;

use crate::blocks::{Blocks, Stopped};
use crate::player::source::audio::Sample;
use crate::player::source::decode::Ended;
use crate::player::source::file_decode::FileDecoder;

/// What one level is taken over: finer than a bar on all but the shortest tracks.
const STRETCH: Duration = Duration::from_millis(100);

/// Reads `track` through. `None` for an empty one, or where the file won't open or read to its end,
/// a shape cut short putting every bar in the wrong place. `stop` is asked between stretches.
pub fn read_envelope(
    track: &TrackAudio,
    stop: impl Fn() -> bool,
) -> Result<Option<TrackEnvelope>, Stopped> {
    let decoder = match FileDecoder::open_track(track) {
        Ok(decoder) => decoder,
        Err(e) => {
            log::debug!("No envelope of {track}: {}", describe(&e));
            return Ok(None);
        }
    };

    let mut blocks = Blocks::lasting(decoder, STRETCH);
    let mut mean_squares = Vec::new();
    while let Some(block) = blocks.next_block(&stop)? {
        mean_squares.push(mean_square(block));
    }

    let ended = blocks.ended();
    if ended != Some(Ended::Finished) {
        log::debug!("No envelope of {track}: it stopped short ({ended:?})");
        return Ok(None);
    }
    Ok(TrackEnvelope::new(mean_squares))
}

/// Over every channel's samples rather than a mono mix, which would cancel out-of-phase stereo and
/// draw it silent.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a block holds a tenth of a second of samples, and a bar needs no more than an f32"
)]
fn mean_square(block: &[Sample]) -> f32 {
    let energy: f64 = block.iter().map(|&sample| f64::from(sample) * f64::from(sample)).sum();
    (energy / block.len() as f64) as f32
}

#[cfg(test)]
#[path = "tests/envelope_tests.rs"]
mod tests;
