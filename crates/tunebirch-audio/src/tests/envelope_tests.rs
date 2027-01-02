//! The shape read off a file, over stereo fixtures built of stretches at set levels. Read through
//! the bars it gives, each as tall as its amplitude is beside the loudest: 20 dB less is a tenth.

use std::cell::Cell;
use std::f32::consts::FRAC_1_SQRT_2;

use tempfile::TempDir;

use super::read_envelope;
use crate::blocks::Stopped;
use crate::player::source::tests::helpers::{
    Channels, Stretch, cue_span, gone, stretches_wav, unreadable,
};
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_core::error::AppError;

const LOUD_DB: f64 = -20.0;

/// 20 dB under [`LOUD_DB`].
const QUIET_DB: f64 = -40.0;

/// Well past what rounding to 16 bits moves a sample at [`QUIET_DB`].
const TOLERANCE: f32 = 2e-3;

fn loud(ms: u64) -> Stretch {
    Stretch::at(LOUD_DB, ms)
}

fn quiet(ms: u64) -> Stretch {
    Stretch::at(QUIET_DB, ms)
}

fn silent(ms: u64) -> Stretch {
    Stretch::at(f64::NEG_INFINITY, ms)
}

/// The heights of `count` bars across `track`, or `None` where it has no envelope.
fn bars(track: &TrackAudio, count: usize) -> Result<Option<Vec<f32>>, AppError> {
    let envelope = read_envelope(track, || false)
        .map_err(|Stopped| AppError::validation_msg("a read nothing stopped answered Stopped"))?;
    Ok(envelope.map(|envelope| envelope.bar_levels(count)))
}

fn assert_bars(what: &str, actual: Option<&[f32]>, expected: &[f32]) {
    let near = actual.is_some_and(|actual| {
        actual.len() == expected.len()
            && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() <= TOLERANCE)
    });
    assert!(near, "{what}: {actual:?}, expected {expected:?} ±{TOLERANCE}");
}

#[test]
fn a_bar_is_as_tall_as_its_part_of_the_track_is_loud() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let track = stretches_wav(&dir, "track.wav", &[quiet(300), loud(300), silent(300)])?;

    let bars = bars(&track, 3)?;

    assert_bars("quiet, loud, silent", bars.as_deref(), &[0.1, 1.0, 0.0]);
    Ok(())
}

/// What changes inside a stretch is averaged over it, and a short last one over what there is of it.
#[test]
fn a_stretch_is_a_tenth_of_a_second_and_the_last_may_be_shorter() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows: [(&str, &[Stretch], &[f32]); 5] = [
        ("a change between two", &[loud(100), silent(100)], &[1.0, 0.0]),
        ("a change halfway into the second", &[loud(150), silent(50)], &[1.0, FRAC_1_SQRT_2]),
        ("a change inside a lone one", &[loud(50), silent(50)], &[1.0, 1.0]),
        ("a last one of half the length", &[loud(150)], &[1.0, 1.0]),
        ("a track shorter than one", &[loud(50)], &[1.0, 1.0]),
    ];
    for (what, stretches, expected) in rows {
        let track = stretches_wav(&dir, what, stretches)?;

        assert_bars(what, bars(&track, 2)?.as_deref(), expected);
    }
    Ok(())
}

/// Mixed down to mono first, the out-of-phase stretch would cancel and draw as silence.
#[test]
fn a_stretch_counts_every_channels_energy_whatever_their_phase() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let on = |channels| Stretch { level_db: LOUD_DB, ms: 100, channels };
    let stretches = [on(Channels::Both), on(Channels::Opposed), on(Channels::LeftAlone)];
    let track = stretches_wav(&dir, "phases.wav", &stretches)?;

    let bars = bars(&track, 3)?;

    assert_bars("both, opposed, left alone", bars.as_deref(), &[1.0, 1.0, FRAC_1_SQRT_2]);
    Ok(())
}

#[test]
fn a_cue_track_gives_its_own_part_of_the_file() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let image = stretches_wav(
        &dir,
        "image.wav",
        &[loud(1_000), silent(1_000), loud(1_000), silent(1_000), loud(1_000)],
    )?;
    let rows = [
        ("the first", cue_span(0, Some(2))?, [1.0, 0.0]),
        ("one in the middle", cue_span(1, Some(3))?, [0.0, 1.0]),
        ("the last", cue_span(3, None)?, [0.0, 1.0]),
    ];
    for (what, span, expected) in rows {
        let track = TrackAudio { span: Some(span), ..image.clone() };

        assert_bars(what, bars(&track, 2)?.as_deref(), &expected);
    }
    Ok(())
}

/// A shape read short would be stretched over the whole bar, putting every part of the track in the
/// wrong place.
#[test]
fn a_file_that_wont_read_to_its_end_has_no_envelope() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let cut_short = stretches_wav(&dir, "cut short.wav", &[loud(1_000)])?;
    let whole_length = std::fs::metadata(&cut_short.path)?.len();
    std::fs::File::options().write(true).open(&cut_short.path)?.set_len(whole_length / 2)?;
    let rows = [
        ("there but unreadable", unreadable(&dir)?),
        ("gone", gone(&dir)),
        ("with nothing in it", stretches_wav(&dir, "empty.wav", &[])?),
        ("cut short", cut_short),
    ];
    for (what, track) in rows {
        assert_eq!(read_envelope(&track, || false), Ok(None), "{what}");
    }
    Ok(())
}

#[test]
fn a_stopped_read_answers_stopped_however_far_it_got() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let track = stretches_wav(&dir, "track.wav", &[loud(1_000)])?;
    for stretches_read in [0, 1, 9] {
        let asked = Cell::new(0);

        let outcome = read_envelope(&track, || asked.replace(asked.get() + 1) == stretches_read);

        assert_eq!(outcome, Err(Stopped), "{stretches_read} stretches in");
    }
    Ok(())
}
