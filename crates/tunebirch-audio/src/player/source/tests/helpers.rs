//! Fixtures for this tier's tests.
//!
//! A `#[cfg(test)]` module cannot be reached across a crate boundary, so what used to be one
//! shared file under `player/` is now one per tier. The three constructors are the cheap half:
//! the tier's own public vocabulary spelled from plain integers, rather than any tier growing a
//! production export that exists only for tests. [`asset`] is here for the plainer reason that
//! three suites were spelling it identically.

use std::num::NonZero;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::player::source::audio::{ChannelCount, SampleRate, Shape};
use tunebirch_core::entities::cue::{CueFrames, CueSpan};
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_core::error::AppError;
use tunebirch_testkit::ASSETS_DIR;

pub(crate) fn nz_u16(v: u16) -> ChannelCount {
    match NonZero::new(v) {
        Some(n) => n,
        None => NonZero::<u16>::MIN,
    }
}

pub(crate) fn nz_u32(v: u32) -> SampleRate {
    match NonZero::new(v) {
        Some(n) => n,
        None => NonZero::<u32>::MIN,
    }
}

/// A [`Shape`] from the plain integers a test spells, over the two above.
pub(crate) fn shape(channels: u16, rate: u32) -> Shape {
    Shape { channels: nz_u16(channels), rate: nz_u32(rate) }
}

/// A fixture in `test-assets/` by name.
pub(crate) fn asset(name: &str) -> PathBuf {
    Path::new(ASSETS_DIR).join(name)
}

/// The rate of [`frame_indexed_wav`], at which a cue frame is 640 samples.
pub(crate) const INDEXED_RATE: u32 = 48_000;

/// Writes a mono 16-bit PCM WAV of `frames` frames at [`INDEXED_RATE`], each sample holding its own
/// frame index, so a decoded sample says which frame of the file it is.
pub(crate) fn frame_indexed_wav(path: &Path, frames: i16) -> std::io::Result<()> {
    let samples: Vec<i16> = (0..frames).collect();
    pcm_wav(path, 1, INDEXED_RATE, &samples)
}

/// Writes `samples`, interleaved over `channels`, as a 16-bit PCM WAV at `rate`.
pub(crate) fn pcm_wav(
    path: &Path,
    channels: u16,
    rate: u32,
    samples: &[i16],
) -> std::io::Result<()> {
    let data_len = u32::try_from(samples.len() * 2).map_err(std::io::Error::other)?;
    let block_align = channels * 2;
    let mut bytes = Vec::with_capacity(44 + samples.len() * 2);
    bytes.extend(b"RIFF");
    bytes.extend((36 + data_len).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(channels.to_le_bytes());
    bytes.extend(rate.to_le_bytes());
    bytes.extend((rate * u32::from(block_align)).to_le_bytes());
    bytes.extend(block_align.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(data_len.to_le_bytes());
    for sample in samples {
        bytes.extend(sample.to_le_bytes());
    }
    std::fs::write(path, bytes)
}

/// Whether `sample` is what [`frame_indexed_wav`] holds at `frame`, to within a quarter of a 16-bit
/// step: the decoder scales a sample to `[-1, 1)` by 32,768.
pub(crate) fn is_frame(sample: Option<&f32>, frame: i16) -> bool {
    sample.is_some_and(|sample| (sample - f32::from(frame) / 32_768.0).abs() < 0.25 / 32_768.0)
}

/// The rate of [`stretches_wav`]: low enough that a 40 s fixture writes and decodes at once, and a
/// whole number of frames a millisecond.
pub(crate) const STRETCHES_RATE: u32 = 8_000;

#[derive(Clone, Copy)]
pub(crate) enum Channels {
    Both,
    Opposed,
    LeftAlone,
}

/// A square wave of ±A for `ms`, whose mean square is A², so its level reads straight against a
/// floor or another stretch.
#[derive(Clone, Copy)]
pub(crate) struct Stretch {
    pub(crate) level_db: f64,
    pub(crate) ms: u64,
    pub(crate) channels: Channels,
}

impl Stretch {
    /// On both channels alike.
    pub(crate) fn at(level_db: f64, ms: u64) -> Self {
        Self { level_db, ms, channels: Channels::Both }
    }
}

/// Writes `stretches` one after another as a stereo WAV called `name`.
pub(crate) fn stretches_wav(
    dir: &TempDir,
    name: &str,
    stretches: &[Stretch],
) -> Result<TrackAudio, AppError> {
    let mut samples = Vec::new();
    for stretch in stretches {
        let amplitude = sixteen_bit(10_f64.powf(stretch.level_db / 20.0));
        for frame in 0..stretch.ms * u64::from(STRETCHES_RATE) / 1_000 {
            let sample = if frame % 2 == 0 { amplitude } else { -amplitude };
            let pair = match stretch.channels {
                Channels::Both => [sample, sample],
                Channels::Opposed => [sample, -sample],
                Channels::LeftAlone => [sample, 0],
            };
            samples.extend(pair);
        }
    }
    let path = dir.path().join(name);
    pcm_wav(&path, 2, STRETCHES_RATE, &samples)?;
    Ok(whole(&path))
}

#[expect(clippy::cast_possible_truncation, reason = "a fixture's sample sits inside full scale")]
pub(crate) fn sixteen_bit(sample: f64) -> i16 {
    (sample * f64::from(i16::MAX)).round() as i16
}

pub(crate) fn whole(path: &Path) -> TrackAudio {
    TrackAudio { path: path.to_string_lossy().into_owned(), span: None }
}

/// A file that is there and holds no audio.
pub(crate) fn unreadable(dir: &TempDir) -> Result<TrackAudio, AppError> {
    let path = dir.path().join("unreadable.wav");
    std::fs::write(&path, b"not audio")?;
    Ok(whole(&path))
}

pub(crate) fn gone(dir: &TempDir) -> TrackAudio {
    whole(&dir.path().join("gone.wav"))
}

/// The cue span from `start` to `end`, in seconds.
pub(crate) fn cue_span(start: u32, end: Option<u32>) -> Result<CueSpan, AppError> {
    let frames = |seconds: u32| CueFrames::try_from(75 * i64::from(seconds));
    frames(start)
        .and_then(|start| CueSpan::new(start, end.map(frames).transpose()?))
        .map_err(|e| AppError::player("the test's cue span", e))
}
