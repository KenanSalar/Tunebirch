//! Where the music starts and ends, over stereo fixtures built of stretches at set levels.

use std::time::Duration;

use tempfile::TempDir;

use super::{Floor, music_end, music_start};
use crate::blocks::Stopped;
use crate::player::source::tests::helpers::{
    Channels, Stretch, cue_span, gone, stretches_wav, unreadable,
};
use tunebirch_core::entities::track::TrackAudio;
use tunebirch_core::error::AppError;

/// Far above every floor under test.
const MUSIC_DB: f64 = -20.0;

/// Under the absolute floor, so a stretch of it is silence that isn't zero.
const HISS_DB: f64 = -70.0;

/// Over the absolute floor by less than the 3 dB averaging one channel with a silent one takes off.
const NEAR_FLOOR_DB: f64 = -53.0;

fn music(ms: u64) -> Stretch {
    Stretch::at(MUSIC_DB, ms)
}

fn hiss(ms: u64) -> Stretch {
    Stretch::at(HISS_DB, ms)
}

fn untagged() -> Floor {
    Floor::for_track(None)
}

fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

#[test]
fn a_tail_counts_as_silence_from_half_a_second() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows = [
        ("no tail", 3_000, 0, None),
        ("a step short of the minimum", 3_000, 499, None),
        ("the minimum", 3_000, 500, Some(ms(3_000))),
        ("a step past it", 3_000, 501, Some(ms(3_000))),
        ("music a millisecond into the next block", 3_001, 999, Some(ms(3_100))),
    ];
    for (what, music_ms, tail_ms, expected) in rows {
        let track = stretches_wav(&dir, what, &[music(music_ms), hiss(tail_ms)])?;

        assert_eq!(music_end(&track, untagged(), || false), Ok(expected), "{what}");
    }
    Ok(())
}

#[test]
fn a_lead_counts_as_silence_from_half_a_second() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows = [
        ("no lead", 0, None),
        ("a step short of the minimum", 499, None),
        ("the minimum", 500, Some(ms(500))),
        ("a step past it, music starting a millisecond into the block", 501, Some(ms(500))),
    ];
    for (what, lead_ms, expected) in rows {
        let track = stretches_wav(&dir, what, &[hiss(lead_ms), music(2_000)])?;

        assert_eq!(music_start(&track, untagged(), || false), Ok(expected), "{what}");
    }
    Ok(())
}

/// Each row's floor is the lower of −55 dBFS and 42 dB under −18 LUFS less the track's gain.
#[test]
fn a_tail_is_silence_only_under_the_lower_of_the_two_floors() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows = [
        ("untagged, under the absolute floor", None, -60.0, Some(ms(3_000))),
        ("untagged, over it", None, -50.0, None),
        ("a quiet track, over its own floor of -75", Some(15.0), -65.0, None),
        ("a quiet track, under it", Some(15.0), -80.0, Some(ms(3_000))),
        ("a loud track, between its own -50 and the absolute floor", Some(-10.0), -52.0, None),
    ];
    for (what, track_gain_db, tail_db, expected) in rows {
        let track = stretches_wav(&dir, what, &[music(3_000), Stretch::at(tail_db, 1_000)])?;

        let end = music_end(&track, Floor::for_track(track_gain_db), || false);

        assert_eq!(end, Ok(expected), "{what}");
    }
    Ok(())
}

/// The end found sits on the file's clock, past where the scan started.
#[test]
fn a_tail_is_found_only_inside_the_scanned_span() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows =
        [("a block short of the span", 29_900, Some(ms(10_000))), ("filling it", 30_000, None)];
    for (what, tail_ms, expected) in rows {
        let track = stretches_wav(&dir, what, &[music(10_000), hiss(tail_ms)])?;

        assert_eq!(music_end(&track, untagged(), || false), Ok(expected), "{what}");
    }
    Ok(())
}

#[test]
fn a_lead_is_found_only_inside_the_scanned_span() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows =
        [("a block short of the span", 29_900, Some(ms(29_900))), ("filling it", 30_000, None)];
    for (what, lead_ms, expected) in rows {
        let track = stretches_wav(&dir, what, &[hiss(lead_ms), music(1_000)])?;

        assert_eq!(music_start(&track, untagged(), || false), Ok(expected), "{what}");
    }
    Ok(())
}

#[test]
fn music_on_any_channel_is_music() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows =
        [("in opposite phase", Channels::Opposed), ("on the left alone", Channels::LeftAlone)];
    for (what, channels) in rows {
        let stretch = Stretch { level_db: NEAR_FLOOR_DB, ms: 1_000, channels };
        let track = stretches_wav(&dir, what, &[music(3_000), stretch, hiss(1_000)])?;

        assert_eq!(music_end(&track, untagged(), || false), Ok(Some(ms(4_000))), "{what}");
    }
    Ok(())
}

#[test]
fn a_file_that_wont_open_has_no_edge_to_find() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let rows = [("there but unreadable", unreadable(&dir)?), ("gone", gone(&dir))];
    for (what, track) in rows {
        let edges =
            (music_start(&track, untagged(), || false), music_end(&track, untagged(), || false));

        assert_eq!(edges, (Ok(None), Ok(None)), "{what}");
    }
    Ok(())
}

#[test]
fn a_stopped_scan_answers_stopped() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let track = stretches_wav(&dir, "framed.wav", &[hiss(1_000), music(2_000), hiss(1_000)])?;

    let edges = (music_start(&track, untagged(), || true), music_end(&track, untagged(), || true));

    assert_eq!(edges, (Err(Stopped), Err(Stopped)));
    Ok(())
}

#[test]
fn a_cue_track_is_scanned_over_its_span_on_its_own_clock() -> Result<(), AppError> {
    let dir = TempDir::new()?;
    let image = stretches_wav(
        &dir,
        "image.wav",
        &[music(3_000), hiss(1_000), hiss(2_000), music(1_000), hiss(1_000)],
    )?;
    let first = TrackAudio { span: Some(cue_span(0, Some(4))?), ..image.clone() };
    let second = TrackAudio { span: Some(cue_span(4, None)?), ..image };

    let edges = [
        music_end(&first, untagged(), || false),
        music_start(&second, untagged(), || false),
        music_end(&second, untagged(), || false),
    ];

    assert_eq!(edges, [Ok(Some(ms(3_000))), Ok(Some(ms(2_000))), Ok(Some(ms(3_000)))]);
    Ok(())
}
