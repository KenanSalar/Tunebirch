//! What an envelope keeps of a track, and the bars it gives a seek bar. A stretch is a mean square,
//! so one of 0.25 is half as tall as one of 1.

use std::f32::consts::FRAC_1_SQRT_2;

use super::{MAX_STRETCHES, TrackEnvelope};

const TOLERANCE: f32 = 1e-4;

fn bar_levels(stretches: &[f32], count: usize) -> Option<Vec<f32>> {
    TrackEnvelope::new(stretches.to_vec()).map(|envelope| envelope.bar_levels(count))
}

fn assert_levels(what: &str, actual: Option<&[f32]>, expected: &[f32]) {
    let near = actual.is_some_and(|actual| {
        actual.len() == expected.len()
            && actual.iter().zip(expected).all(|(a, b)| (a - b).abs() <= TOLERANCE)
    });
    assert!(near, "{what}: {actual:?}, expected {expected:?} ±{TOLERANCE}");
}

#[test]
fn a_track_with_nothing_in_it_has_no_envelope() {
    assert_eq!(TrackEnvelope::new(Vec::new()), None);
}

#[test]
fn a_bar_is_as_tall_as_its_part_of_the_track_is_loud_beside_the_loudest() {
    let rows: [(&str, &[f32], usize, &[f32]); 8] = [
        ("one stretch a bar", &[0.04, 0.01, 0.0, 0.0025], 4, &[1.0, 0.5, 0.0, 0.25]),
        ("power averaged over a bar", &[1.0, 0.0, 0.25, 0.25], 2, &[1.0, FRAC_1_SQRT_2]),
        ("fewer stretches than bars", &[1.0, 0.25], 4, &[1.0, 1.0, 0.5, 0.5]),
        ("stretches that don't divide by the bars", &[1.0, 0.25, 0.25], 2, &[1.0, 0.5]),
        ("a lone bar", &[0.04, 0.01], 1, &[1.0]),
        ("one stretch", &[0.04], 3, &[1.0, 1.0, 1.0]),
        ("silence", &[0.0, 0.0], 2, &[0.0, 0.0]),
        ("a strip that seats no bar", &[0.04, 0.01], 0, &[]),
    ];
    for (what, stretches, count, expected) in rows {
        assert_levels(what, bar_levels(stretches, count).as_deref(), expected);
    }
}

/// A float file can hold any bit pattern, and an infinite one left in would be the loudest every
/// other bar is measured against.
#[test]
fn a_stretch_that_isnt_finite_counts_as_silence() {
    for stretch in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let levels = bar_levels(&[0.04, stretch, 0.04], 3);

        assert_levels(&format!("{stretch}"), levels.as_deref(), &[1.0, 0.0, 1.0]);
    }
}

fn held(stretches: Vec<f32>) -> Option<Box<[f32]>> {
    TrackEnvelope::new(stretches).map(|envelope| envelope.mean_squares)
}

#[test]
fn an_envelope_holds_no_more_stretches_than_its_cap() {
    let rows = [
        (MAX_STRETCHES - 1, MAX_STRETCHES - 1),
        (MAX_STRETCHES, MAX_STRETCHES),
        (MAX_STRETCHES + 1, MAX_STRETCHES),
        (2 * MAX_STRETCHES, MAX_STRETCHES),
    ];
    for (stretches, expected) in rows {
        let held = held(vec![0.25; stretches]).map(|held| held.len());

        assert_eq!(held, Some(expected), "{stretches} stretches");
    }
}

/// Silence and full scale alternate, so a stretch dropped rather than averaged in leaves one of
/// the two.
#[test]
fn a_track_past_the_cap_is_averaged_down_to_it() {
    let held = held([0.0, 1.0].repeat(MAX_STRETCHES));

    assert_eq!(held, Some(vec![0.5; MAX_STRETCHES].into_boxed_slice()));
}
