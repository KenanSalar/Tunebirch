//! The bars' heights on their way from one track's to the next's. The strip says how far they have
//! to go: one generation as a track change lands, nothing once they are there.

use std::sync::Arc;

use super::*;
use tunebirch_core::entities::envelope::TrackEnvelope;
use tunebirch_core::error::AppError;

const TOLERANCE: f32 = 1e-4;

/// Strips of 3 px bars, 2 px apart.
const FOUR_BARS: StripGeometry =
    StripGeometry { x: 0.0, y: 0.0, width: 18.0, height: 28.0, scale: 1.0 };
const EIGHT_BARS: StripGeometry = StripGeometry { width: 38.0, ..FOUR_BARS };

/// Mean squares, and the heights four bars take from each. From the first track to the second one
/// bar rises and the rest fall.
const FIRST: [f32; 4] = [0.25, 1.0, 1.0, 1.0];
const FIRST_HEIGHTS: [f32; 4] = [0.5, 1.0, 1.0, 1.0];
const SECOND: [f32; 4] = [1.0, 0.25, 0.25, 0.0];
const SECOND_HEIGHTS: [f32; 4] = [1.0, 0.5, 0.5, 0.0];
const THIRD: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const THIRD_HEIGHTS: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

fn read(mean_squares: [f32; 4]) -> Result<PlayingEnvelope, AppError> {
    TrackEnvelope::new(mean_squares.to_vec())
        .map(|envelope| PlayingEnvelope::Read(Arc::new(envelope)))
        .ok_or_else(|| AppError::validation_msg("four stretches made no envelope"))
}

/// Heights that stand at [`FIRST_HEIGHTS`] in generation 1, with `next` shown from here on.
fn standing_before(next: PlayingEnvelope) -> Result<BarHeights, AppError> {
    let shown: Shown = Rc::new(RefCell::new(read(FIRST)?));
    let mut heights = BarHeights::of(&shown);
    heights.on_strip(FOUR_BARS, 1, 0.0);
    shown.replace(next);
    Ok(heights)
}

fn assert_heights(what: &str, actual: &[f32], expected: &[f32]) {
    let near = actual.len() == expected.len()
        && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() <= TOLERANCE);
    assert!(near, "{what}: {actual:?}, expected {expected:?} ±{TOLERANCE}");
}

#[test]
fn bars_move_from_their_old_heights_to_the_new_ones() -> Result<(), AppError> {
    let mut heights = standing_before(read(SECOND)?)?;
    let rows = [
        ("as it begins", 1.0, FIRST_HEIGHTS),
        ("a quarter left", 0.25, [0.875, 0.625, 0.625, 0.25]),
        ("there", 0.0, SECOND_HEIGHTS),
    ];
    for (what, to_go, expected) in rows {
        assert_heights(what, heights.on_strip(FOUR_BARS, 2, to_go), &expected);
    }
    Ok(())
}

/// A quick skip lands while the bars are still moving, with more than one generation to go.
#[test]
fn a_change_that_cuts_another_short_goes_on_from_where_the_bars_stood() -> Result<(), AppError> {
    let mut heights = standing_before(read(SECOND)?)?;
    heights.on_strip(FOUR_BARS, 2, 1.0);
    heights.on_strip(FOUR_BARS, 2, 0.5);
    heights.shown.replace(read(THIRD)?);
    let rows = [
        ("as it begins", 1.5, [0.75, 0.75, 0.75, 0.5]),
        ("halfway", 0.75, [0.375, 0.375, 0.375, 0.75]),
        ("there", 0.0, THIRD_HEIGHTS),
    ];
    for (what, to_go, expected) in rows {
        assert_heights(what, heights.on_strip(FOUR_BARS, 3, to_go), &expected);
    }
    Ok(())
}

/// The figure and the bar playing are asked for apart in one frame, and drawn over each other.
#[test]
fn whichever_asks_second_in_a_frame_gets_the_same_heights() -> Result<(), AppError> {
    let mut heights = standing_before(read(SECOND)?)?;
    for (what, to_go) in [("as a change begins", 1.0), ("on its way", 0.5)] {
        let first = heights.on_strip(FOUR_BARS, 2, to_go).to_vec();

        assert_heights(what, heights.on_strip(FOUR_BARS, 2, to_go), &first);
    }
    Ok(())
}

/// Switching the bars on, or opening the miniplayer, mounts a strip on a track long read.
#[test]
fn a_strip_that_mounts_has_its_bars_at_once() -> Result<(), AppError> {
    let mut heights = BarHeights::of(&Rc::new(RefCell::new(read(SECOND)?)));

    assert_heights("mounted", heights.on_strip(FOUR_BARS, 5, 0.0), &SECOND_HEIGHTS);
    Ok(())
}

#[test]
fn bars_resized_on_their_way_keep_moving_from_the_heights_at_their_places() -> Result<(), AppError>
{
    let mut heights = standing_before(read(SECOND)?)?;
    heights.on_strip(FOUR_BARS, 2, 1.0);

    let resized = heights.on_strip(EIGHT_BARS, 2, 0.5);

    assert_heights("halfway", resized, &[0.75, 0.75, 0.75, 0.75, 0.75, 0.75, 0.5, 0.5]);
    Ok(())
}

#[test]
fn bars_rest_while_there_is_no_envelope_to_draw() -> Result<(), AppError> {
    let rows =
        [("reading", PlayingEnvelope::Reading), ("unavailable", PlayingEnvelope::Unavailable)];
    for (what, next) in rows {
        let mut heights = standing_before(next)?;
        heights.on_strip(FOUR_BARS, 2, 1.0);

        assert_heights(what, heights.on_strip(FOUR_BARS, 2, 0.0), &[0.0; 4]);
    }
    Ok(())
}
