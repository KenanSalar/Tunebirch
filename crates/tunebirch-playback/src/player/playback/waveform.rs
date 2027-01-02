//! Oscilloscope trace for the visualizer: the signal itself, so no window, FFT or banding.
//!
//! One line through points that are each the mean of the samples they cover: the nearest sample
//! would alias, and their whole range takes a filled outline of twice the points. Each trace starts
//! where it is most like the last ([`best_match`]), or the wave would jump on every frame.

use super::dsp::{
    LOWEST_CEILING_DB, VISUALIZER_DECAY, db_to_linear, follow_loudest, index_to_f32, push_fixed,
};
use super::strip::{StripGeometry, level_at, push_pixels};

/// Time rather than samples, so a track draws the same at any rate; short enough that a bass note
/// still reads as a wave at the strip's height.
const WAVE_SPAN_MS: u32 = 40;

/// Extra milliseconds snapshotted *ahead* of the drawn span, giving [`best_match`] somewhere to
/// look. Also the trace's worst-case latency, and shorter than the strip's tick, or a trace could
/// match the last one by drawing the same audio again.
const MATCH_SLACK_MS: u32 = 20;

const WINDOW_MS: u32 = WAVE_SPAN_MS + MATCH_SLACK_MS;

/// In logical pixels. Closer, and every cymbal scribbles over the wave; further apart, and a curve
/// shows its corners.
const POINT_SPACING_PX: f32 = 3.0;

/// Saturates; the caller clamps to its buffer anyway.
fn samples_for_ms(sample_rate: u32, ms: u32) -> usize {
    usize::try_from(u64::from(sample_rate) * u64::from(ms) / 1000).unwrap_or(usize::MAX)
}

/// Where in `averages` the trace starts: the stretch most like `last`, the newest of them where
/// several are or none is. A zero crossing can't hold music still: the slack holds many, and no
/// frame has a reason to land on the last one's.
fn best_match(averages: &[f32], last: &[f32]) -> usize {
    let mut best = averages.len().saturating_sub(last.len());
    let mut best_likeness = 0.0;
    for (start, stretch) in averages.windows(last.len().max(1)).enumerate().rev() {
        let likeness = likeness(stretch, last);
        if likeness > best_likeness {
            best = start;
            best_likeness = likeness;
        }
    }
    best
}

/// How alike two stretches are, over the candidate's own loudness, or a loud one would pass for a
/// like one. 0 for silence. The sums are algebraic so they vectorize, a frame taking them for every
/// place its trace could start.
fn likeness(candidate: &[f32], last: &[f32]) -> f32 {
    let mut product = 0.0_f32;
    let mut energy = 0.0_f32;
    for (&new, &old) in candidate.iter().zip(last) {
        product = product.algebraic_add(new.algebraic_mul(old));
        energy = energy.algebraic_add(new.algebraic_mul(new));
    }
    if energy > 0.0 { product / energy.sqrt() } else { 0.0 }
}

fn average_into(src: &[f32], out: &mut [f32]) {
    let slots = out.len();
    for (i, average) in out.iter_mut().enumerate() {
        let lo = i * src.len() / slots;
        // At least one sample, so more slots than samples hold the nearest.
        let hi = ((i + 1) * src.len() / slots).max(lo + 1);
        let covered = &src[lo..hi];
        *average = covered.iter().sum::<f32>() / index_to_f32(covered.len());
    }
}

/// The line's points along a strip, in device pixels.
struct PointRow {
    count: usize,
    /// Where the first one stands.
    first: f32,
    /// From one to the next, a whole number so it is short to write.
    spacing: f32,
}

impl PointRow {
    /// As many points as `strip` has room for, centred on it: none before a layout pass has sized
    /// it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a drawable strip's pixels over a spacing of at least one: whole, positive and far inside usize"
    )]
    fn seated_on(strip: StripGeometry) -> Self {
        let spacing = (POINT_SPACING_PX * strip.scale).round().max(1.0);
        let horizontal = strip.horizontal();
        if !horizontal.is_drawable() {
            return Self { count: 0, first: 0.0, spacing };
        }
        let steps = (horizontal.pixels() / spacing).floor();
        let margin = ((horizontal.pixels() - steps * spacing) * 0.5).round();
        Self { count: steps as usize + 1, first: horizontal.first + margin, spacing }
    }
}

/// How many points the line takes across `strip`, 0 before a layout pass has sized it.
pub fn points_across(strip: StripGeometry) -> usize {
    PointRow::seated_on(strip).count
}

/// One line through as many points as `strip` has room for, each at its [`level_at`], as one SVG
/// figure in the device pixels of what the strip is drawn into, which `strip-figure.slint` sets its
/// viewbox to. No levels draw it flat.
pub fn write_trace_path(levels: &[f32], strip: StripGeometry, out: &mut String) {
    out.clear();

    // A strip not yet laid out draws nothing; the pass that sizes it asks again.
    let vertical = strip.vertical();
    let points = PointRow::seated_on(strip);
    if !vertical.is_drawable() || points.count == 0 {
        return;
    }

    let half = vertical.pixels() * 0.5;
    let centre = vertical.first + half;
    // Rounded to what is written, or the steps between points would add up to another line.
    let row = |point| {
        let level = level_at(levels, point, points.count);
        ((centre - level * half) * 10.0).round() / 10.0
    };

    let mut last_row = row(0);
    push_pixels(out, 'M', points.first);
    out.push(' ');
    push_fixed::<1>(out, last_row);
    for point in 1..points.count {
        let next_row = row(point);
        push_pixels(out, 'l', points.spacing);
        out.push(' ');
        push_fixed::<1>(out, next_row - last_row);
        last_row = next_row;
    }
}

/// Fill [`window_mut`](Self::window_mut), then [`analyze`](Self::analyze). Only a new sample rate
/// or point count allocates.
pub struct WaveformAnalyzer {
    window_cap: usize,
    /// Never empty, every average taking at least one sample.
    window: Vec<f32>,
    /// The whole window averaged down to the points' spacing, for [`best_match`] to search.
    averages: Vec<f32>,
    /// The level that fills the strip, by [`follow_loudest`].
    ceiling_db: f32,
    /// The line the caller draws, a level from -1 to 1 a point, and what the next one is matched
    /// with.
    levels: Vec<f32>,
}

impl WaveformAnalyzer {
    /// `window_cap` is [`RING_CAP`](super::visualizer::RING_CAP) in production.
    #[must_use]
    pub fn new(window_cap: usize) -> Self {
        Self {
            window_cap: window_cap.max(1),
            window: vec![0.0],
            averages: Vec::new(),
            ceiling_db: LOWEST_CEILING_DB,
            levels: Vec::new(),
        }
    }

    /// To be filled with the most recent samples, oldest first. Capped at the ring, so at extreme
    /// rates the trace narrows in time.
    pub fn window_mut(&mut self, sample_rate: u32) -> &mut [f32] {
        let len = samples_for_ms(sample_rate, WINDOW_MS).clamp(1, self.window_cap);
        self.window.resize(len, 0.0);
        &mut self.window
    }

    /// Analyse the filled window and return the levels of `points` points. `sample_rate` of `0`
    /// means nothing new is heard, so the line falls toward its centre, with as many points as it
    /// has.
    pub fn analyze(&mut self, sample_rate: u32, points: usize) -> &[f32] {
        if sample_rate == 0 {
            for level in &mut self.levels {
                *level *= VISUALIZER_DECAY;
            }
            return &self.levels;
        }

        self.averages.resize(points * WINDOW_MS as usize / WAVE_SPAN_MS as usize, 0.0);
        average_into(&self.window, &mut self.averages);
        if self.levels.len() != points {
            // By place, so the wave holds still through a resize too.
            self.levels = (0..points).map(|point| level_at(&self.levels, point, points)).collect();
        }
        let start = best_match(&self.averages, &self.levels);
        self.draw_from(start);
        &self.levels
    }

    /// The levels the last [`Self::analyze`] left, for drawing them again without advancing a
    /// frame.
    pub fn levels(&self) -> &[f32] {
        &self.levels
    }

    /// Takes the levels off the averages from `start`, scaled so the loudest of late reaches the
    /// strip's edge, and held inside it.
    fn draw_from(&mut self, start: usize) {
        let drawn = &self.averages[start..start + self.levels.len()];
        let loudest = drawn.iter().fold(0.0_f32, |peak, average| peak.max(average.abs()));
        self.ceiling_db = follow_loudest(self.ceiling_db, loudest);
        let gain = db_to_linear(-self.ceiling_db);
        for (level, &average) in self.levels.iter_mut().zip(drawn) {
            let scaled = (average * gain).clamp(-1.0, 1.0);
            // A float file can hold NaN, which passes the clamp and no decay brings to rest.
            *level = if scaled.is_nan() { 0.0 } else { scaled };
        }
    }
}

#[cfg(test)]
#[path = "tests/waveform_tests.rs"]
mod tests;
