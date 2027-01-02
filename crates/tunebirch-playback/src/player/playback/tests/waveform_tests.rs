//! Tests for the visualizer's oscilloscope trace.

use super::*;
use crate::player::playback::tests::helpers::assert_approx as approx;
use tunebirch_testkit::UNBOUNDED;

const RATE: u32 = 44_100;
/// `0` is how a pause asks for the next frame.
const PAUSED: u32 = 0;
/// A window generous enough for any rate these tests use, matching the ring the
/// production analyzer is sized to.
const WINDOW_CAP: usize = 16_384;

// --- helpers -----------------------------------------------------------------

/// Fill a buffer with a full-scale sine of `periods` whole cycles. Expressed
/// against the buffer's own length, so it needs no rate.
fn fill_sine(buf: &mut [f32], periods: f32) {
    let len = index_to_f32(buf.len());
    crate::player::playback::tests::helpers::fill_sine(buf, periods, len, 1.0);
}

/// The furthest any point reaches from the centre line.
fn peak(levels: &[f32]) -> f32 {
    levels.iter().fold(0.0_f32, |peak, level| peak.max(level.abs()))
}

/// A strip anchored on the window's origin at scale 1, so a device pixel is a
/// logical one.
fn strip(width: f32, height: f32) -> StripGeometry {
    StripGeometry { x: 0.0, y: 0.0, width, height, scale: 1.0 }
}

fn trace_path(levels: &[f32], strip: StripGeometry) -> String {
    let mut out = String::new();
    write_trace_path(levels, strip, &mut out);
    out
}

// --- average_into ------------------------------------------------------------

#[test]
fn every_sample_reaches_some_point() {
    // No sample may be skipped: that is the property that makes aliasing
    // impossible, and the one a decimating reducer cannot offer.
    let mut src = vec![0.0; 1000];
    src[377] = -1.0;
    src[911] = 1.0;
    let mut out = [0.0; 97];

    average_into(&src, &mut out);

    assert!(out.iter().any(|&average| average < -0.05), "the trough was dropped");
    assert!(out.iter().any(|&average| average > 0.05), "the peak was dropped");
}

#[test]
fn points_hold_the_nearest_sample_when_asked_for_more_than_there_are() {
    let mut out = [0.0; 6];

    average_into(&[1.0, -1.0, 0.5], &mut out);

    for (average, expected) in out.into_iter().zip([1.0, 1.0, -1.0, -1.0, 0.5, 0.5]) {
        approx(average, expected);
    }
}

#[test]
fn averaging_into_no_points_is_a_no_op() {
    average_into(&[1.0, 2.0], &mut []);
}

// --- points_across -----------------------------------------------------------

#[test]
fn the_point_count_follows_the_strip_width() {
    // Three pixels from one point to the next, and one more to close the last.
    assert_eq!(points_across(strip(600.0, 56.0)), 201);
    assert_eq!(points_across(strip(400.0, 56.0)), 134);
}

#[test]
fn a_nonsense_width_has_no_points() {
    // The width crosses the language boundary as a float, and the strip is
    // briefly zero-sized before its first layout.
    for width in [0.0, -50.0, f32::NAN, UNBOUNDED] {
        assert_eq!(points_across(strip(width, 56.0)), 0, "width {width}");
    }
}

// --- write_trace_path --------------------------------------------------------

#[test]
fn the_path_is_one_open_line_through_every_point() {
    let path = trace_path(&[0.5, -0.25, 1.0], strip(30.0, 56.0));

    assert!(path.starts_with('M'), "path did not start with a move: {path}");
    assert_eq!(path.matches('M').count(), 1);
    assert_eq!(path.matches('l').count(), 10);
    assert!(!path.contains('Z'), "a closed line doubles back along the strip: {path}");
}

#[test]
fn the_path_points_peaks_upward() {
    // Screen y grows downward, so a positive level has to come out above the
    // centre line or the whole trace draws upside down.
    assert_eq!(trace_path(&[1.0, -0.5], strip(3.0, 40.0)), "M0 0.0l3 30.0");
}

#[test]
fn no_levels_draw_a_flat_line() {
    assert_eq!(trace_path(&[], strip(6.0, 40.0)), "M0 20.0l3 0.0l3 0.0");
}

#[test]
fn an_unmeasured_strip_empties_a_path_it_was_handed() {
    // The tick hands the same buffer back every frame, so a figure it isn't
    // cleared of stays on screen.
    let mut out = String::from("stale");
    write_trace_path(&[0.5], strip(0.0, 56.0), &mut out);
    assert_eq!(out, "");
}

// --- WaveformAnalyzer --------------------------------------------------------

#[test]
fn the_window_spans_the_same_time_at_any_rate() {
    // A fixed sample count would show a 96 kHz file half as much music as a
    // 44.1 kHz one. Time, not samples.
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    let ms = u64::from(WAVE_SPAN_MS + MATCH_SLACK_MS);

    for rate in [44_100_u32, 48_000, 96_000] {
        let want = usize::try_from(u64::from(rate) * ms / 1000).unwrap_or(usize::MAX);
        assert_eq!(analyzer.window_mut(rate).len(), want, "rate {rate}");
    }
}

#[test]
fn the_window_never_outruns_the_ring() {
    // A rate high enough to want more than the ring holds narrows the trace in
    // time rather than padding it with silence.
    assert_eq!(WaveformAnalyzer::new(512).window_mut(192_000).len(), 512);
}

#[test]
fn a_zero_sized_analyzer_still_averages_something() {
    // Nothing in the app asks for one, but the constructor is public, and a cap
    // of zero reaches a `clamp` whose `min` is one, which panics.
    let mut analyzer = WaveformAnalyzer::new(0);

    assert_eq!(analyzer.window_mut(RATE).len(), 1);
    // A strip not laid out yet asks for no points.
    assert_eq!(analyzer.analyze(RATE, 0), [] as [f32; 0]);
}

#[test]
fn the_analyzer_traces_the_window_it_was_given() {
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    fill_sine(analyzer.window_mut(RATE), 16.0);

    let levels = analyzer.analyze(RATE, 256);

    assert_eq!(levels.len(), 256);
    assert!(
        peak(levels) > 0.9,
        "a full-scale sine should reach the top of the trace, got {}",
        peak(levels)
    );
}

#[test]
fn the_analyzer_draws_as_many_points_as_asked_for() {
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    fill_sine(analyzer.window_mut(RATE), 16.0);

    for points in [128, 400, 1] {
        assert_eq!(analyzer.analyze(RATE, points).len(), points);
    }
}

#[test]
fn the_analyzer_traces_the_same_shape_from_a_shifted_window() {
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);

    let window = analyzer.window_mut(RATE).len();
    let mut source = vec![0.0; window + window / 16];
    fill_sine(&mut source, 40.0);

    analyzer.window_mut(RATE).copy_from_slice(&source[..window]);
    let first = analyzer.analyze(RATE, 192).to_vec();
    analyzer.window_mut(RATE).copy_from_slice(&source[window / 48..][..window]);
    let second = analyzer.analyze(RATE, 192);

    for (i, (before, after)) in first.iter().zip(second).enumerate() {
        assert!((before - after).abs() < 0.25, "point {i} drifted: {before} vs {after}");
    }
}

#[test]
fn a_paused_analyzer_decays_toward_the_centre_line() {
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    fill_sine(analyzer.window_mut(RATE), 16.0);
    assert!(peak(analyzer.analyze(RATE, 256)) > 0.9);

    // Long enough that geometric decay lands well under the caller's idle floor.
    for _ in 0..64 {
        analyzer.analyze(PAUSED, 256);
    }

    let rest = peak(analyzer.levels());
    assert!(rest < 0.001, "trace never settled, peak still {rest}");
}

#[test]
fn a_paused_analyzer_does_not_reread_the_window() {
    // A pause leaves the last window of audio in the ring. Re-analysing it would
    // freeze the trace on that shape instead of letting it fall.
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    fill_sine(analyzer.window_mut(RATE), 16.0);

    let before = peak(analyzer.analyze(PAUSED, 256));

    assert!(before < f32::EPSILON, "an untouched trace should start flat, got {before}");
}

#[test]
fn a_trace_resized_while_paused_keeps_falling() {
    let mut analyzer = WaveformAnalyzer::new(WINDOW_CAP);
    fill_sine(analyzer.window_mut(RATE), 16.0);
    assert!(peak(analyzer.analyze(RATE, 400)) > 0.9);

    for _ in 0..64 {
        analyzer.analyze(PAUSED, 100);
    }

    let rest = peak(analyzer.analyze(PAUSED, 400));
    assert!(rest < 0.001, "a resize brought the trace back up: {rest}");
}
