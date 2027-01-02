//! One drawn frame per style, off the strip's Timer; the sample ring's only consumers. A rate of
//! `0`, for a pause, a minimised window or a track not yet started, skips the snapshot and the
//! transform and only decays. Each answers whether its drawing settled, which stops the Timer. The
//! figure is drawn where the strip asks for it, against the geometry it has then
//! (`Visualizer.figure`).

use tunebirch_playback::player::playback::spectrum::SpectrumAnalyzer;
use tunebirch_playback::player::playback::visualizer::VisualizerShared;
use tunebirch_playback::player::playback::waveform::WaveformAnalyzer;

/// Below this level a drawing is visually at rest, so the driving Timer can stop.
const IDLE_LEVEL: f32 = 0.001;

/// One bars (or mirrored) frame: snapshot → two FFTs → the levels of `bands` bands.
pub(super) fn bars(
    viz: &VisualizerShared,
    analyzer: &mut SpectrumAnalyzer,
    rate: u32,
    bands: usize,
) -> bool {
    if rate > 0 {
        // Straight into the transforms' own input buffers. They overlap, the long one
        // simply reaching further back, so one read of the ring fills both.
        analyzer.fill_windows(|window| viz.snapshot(window));
    }

    analyzer.analyze(rate, bands).iter().all(|&level| level < IDLE_LEVEL)
}

/// One waveform frame: snapshot → averages → best match → the levels of `points` points.
pub(super) fn waveform(
    viz: &VisualizerShared,
    analyzer: &mut WaveformAnalyzer,
    rate: u32,
    points: usize,
) -> bool {
    if rate > 0 {
        // The trace spans a fixed number of milliseconds, so the rate sizes the window.
        viz.snapshot(analyzer.window_mut(rate));
    }

    analyzer.analyze(rate, points).iter().all(|level| level.abs() < IDLE_LEVEL)
}
