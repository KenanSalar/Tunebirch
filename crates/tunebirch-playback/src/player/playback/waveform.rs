//! Oscilloscope trace for the visualizer: the signal itself, so no window, FFT or banding.
//!
//! A column is a range rather than a point. Several samples share one, and the loudest scribbles,
//! the nearest aliases and the mean lowpasses, so a [`Column`] carries the whole `min`..`max` and
//! the strip fills between the edges, aliasing nothing. Each trace starts where it is most like the
//! last ([`best_match`]), or the wave would jump on every frame. Free functions over slices;
//! [`WaveformAnalyzer`] holds the buffers and what carries from one frame to the next.

use std::ops::Range;

use super::bars::level_at;
use super::dsp::{
    LOWEST_CEILING_DB, VISUALIZER_DECAY, db_to_linear, follow_loudest, index_to_f32, push_fixed,
};

/// Time rather than samples, so a track draws the same at any rate; short enough that a bass note
/// still reads as a wave at the strip's height.
pub const WAVE_SPAN_MS: u32 = 40;

/// Extra milliseconds snapshotted *ahead* of the drawn span, giving [`best_match`] somewhere to
/// look. Also the trace's worst-case latency, and shorter than the strip's tick, or a trace could
/// match the last one by drawing the same audio again.
const MATCH_SLACK_MS: u32 = 20;

const WINDOW_MS: u32 = WAVE_SPAN_MS + MATCH_SLACK_MS;

/// Indistinguishable from one under the stroke, and halves the path string, its re-parse and its
/// tessellation.
const LOGICAL_PX_PER_COLUMN: f32 = 2.0;

/// The floor keeps a narrow strip from a handful of wide columns; the ceiling is the widest strip
/// the view can ask for, and what the buffer is sized to.
const MIN_COLUMNS: usize = 64;
pub const MAX_COLUMNS: usize = 1024;

/// In viewbox units. A column whose edges meet encloses nothing, handing the renderer an outline
/// lying on itself; this keeps the strokes overlapping into one line without ever coinciding.
const MIN_HALF_THICKNESS: f32 = 0.018;

/// Saturates; the caller clamps to its buffer anyway.
fn samples_for_ms(sample_rate: u32, ms: u32) -> usize {
    usize::try_from(u64::from(sample_rate) * u64::from(ms) / 1000).unwrap_or(usize::MAX)
}

/// The range of sample values one drawn column covers. `min <= max` always holds out of
/// [`min_max_columns`], which is what keeps the figure from folding over itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Column {
    pub min: f32,
    pub max: f32,
}

/// Drawn columns for a strip `width` logical pixels wide.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped into MIN_COLUMNS..=MAX_COLUMNS before the cast, so the value is small and positive"
)]
pub fn columns_for_width(width: f32) -> usize {
    if !width.is_finite() || width <= 0.0 {
        return MIN_COLUMNS;
    }
    (width / LOGICAL_PX_PER_COLUMN).clamp(index_to_f32(MIN_COLUMNS), index_to_f32(MAX_COLUMNS))
        as usize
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

/// The share of `samples` that slot `i` of `slots` covers, at least one of them, so more slots than
/// samples hold the nearest rather than read an empty range.
fn slot_range(i: usize, slots: usize, samples: usize) -> Range<usize> {
    let lo = i * samples / slots;
    let hi = ((i + 1) * samples / slots).max(lo + 1).min(samples);
    lo..hi
}

/// Reduce `src` to the mean of each slot of `out`, oldest first.
fn average_into(src: &[f32], out: &mut [f32]) {
    let slots = out.len();
    for (i, average) in out.iter_mut().enumerate() {
        let samples = &src[slot_range(i, slots, src.len())];
        *average = samples.iter().sum::<f32>() / index_to_f32(samples.len());
    }
}

/// Reduce `src` to one [`Column`] per slot of `out`, oldest first.
pub fn min_max_columns(src: &[f32], out: &mut [Column]) {
    if src.is_empty() {
        out.fill(Column::default());
        return;
    }
    let buckets = out.len();
    for (i, column) in out.iter_mut().enumerate() {
        let mut range = Column { min: f32::MAX, max: f32::MIN };
        for &sample in &src[slot_range(i, buckets, src.len())] {
            if sample < range.min {
                range.min = sample;
            }
            if sample > range.max {
                range.max = sample;
            }
        }
        *column = range;
    }
}

/// One filled figure, normalized to a constant viewbox so no column count crosses into Slint.
/// Builds its prefixes per call, for a figure drawn once; [`WaveformAnalyzer::trace`] keeps them.
pub fn write_path_commands(columns: &[Column], out: &mut String) {
    let mut prefixes = XPrefixes::new();
    prefixes.fit(columns.len());
    write_path(columns, &prefixes, out);
}

/// Fractional digits each vertex's `x` is written with.
const X_DECIMALS: u32 = 4;

/// Fractional digits each vertex's `y` is written with.
const Y_DECIMALS: u32 = 3;

/// Bytes one entry of [`XPrefixes`] takes: `"0.1234 "`, a lead digit and point, [`X_DECIMALS`]
/// digits and the space.
const X_PREFIX_BYTES: usize = 7;

/// Kept out of the cached entry, so the opening `M` vertex reuses it.
const LINE_TO: &str = " L";

/// The `x` half of every vertex as text, byte-identical between resizes, packed in one string.
/// Through [`push_fixed`] like the per-frame `y`, so both halves round by one rule.
struct XPrefixes {
    /// `"0.1234 "` per column, packed end to end.
    text: String,
    /// Where each column's slice ends in [`text`](Self::text).
    ends: Vec<usize>,
}

impl XPrefixes {
    fn new() -> Self {
        Self { text: String::new(), ends: Vec::new() }
    }

    fn with_capacity(columns: usize) -> Self {
        Self {
            text: String::with_capacity(columns * X_PREFIX_BYTES),
            ends: Vec::with_capacity(columns),
        }
    }

    /// A no-op between resizes.
    fn fit(&mut self, columns: usize) {
        if self.ends.len() == columns {
            return;
        }
        self.text.clear();
        self.ends.clear();
        // A lone column has no span to normalize against; it lands at x = 0.
        let span = index_to_f32(columns.saturating_sub(1)).max(1.0);
        for i in 0..columns {
            push_fixed::<X_DECIMALS>(&mut self.text, index_to_f32(i) / span);
            self.text.push(' ');
            self.ends.push(self.text.len());
        }
    }

    /// Column `i`'s `"<x> "`, or an empty slice for an index no entry covers.
    fn get(&self, i: usize) -> &str {
        let Some(&end) = self.ends.get(i) else {
            return "";
        };
        let start = i
            .checked_sub(1)
            .and_then(|previous| self.ends.get(previous))
            .copied()
            .unwrap_or_default();
        self.text.get(start..end).unwrap_or_default()
    }
}

/// The one writer, so neither caller holds a copy of the geometry.
fn write_path(columns: &[Column], prefixes: &XPrefixes, out: &mut String) {
    out.clear();
    if columns.is_empty() {
        return;
    }

    // Lower edge first gives a positive signed area, which femtovg reads as solid.
    for (i, column) in columns.iter().enumerate() {
        let y = edges(*column).1;
        out.push_str(if i == 0 { "M" } else { LINE_TO });
        out.push_str(prefixes.get(i));
        push_fixed::<Y_DECIMALS>(out, y);
    }
    for (i, column) in columns.iter().enumerate().rev() {
        let y = edges(*column).0;
        out.push_str(LINE_TO);
        out.push_str(prefixes.get(i));
        push_fixed::<Y_DECIMALS>(out, y);
    }
    out.push('Z');
}

/// `(upper, lower)` on screen, flipped so peaks draw on top. [`MIN_HALF_THICKNESS`] opens a
/// near-silent column about its own midpoint.
fn edges(column: Column) -> (f32, f32) {
    let mid = f32::midpoint(column.min, column.max);
    let half = (0.5 * (column.max - column.min)).max(MIN_HALF_THICKNESS);
    let flipped = 0.0 - mid;
    (flipped - half, flipped + half)
}

/// Fill [`window_mut`](Self::window_mut), then [`trace`](Self::trace); both derive the length from
/// the rate. The window and the columns are allocated once at their widest and used a prefix at a
/// time.
pub struct WaveformAnalyzer {
    window: Vec<f32>,
    /// The whole window averaged down to the columns' spacing, for [`best_match`] to search.
    averages: Vec<f32>,
    /// The averages the last trace was drawn over, one a column.
    last: Vec<f32>,
    /// The level that fills the strip, by [`follow_loudest`].
    ceiling_db: f32,
    columns: Vec<Column>,
    prefixes: XPrefixes,
}

impl WaveformAnalyzer {
    /// `window_cap` is [`RING_CAP`](super::visualizer::RING_CAP) in production. Both are floored,
    /// a zero-length buffer making the clamps downstream panic.
    #[must_use]
    pub fn new(window_cap: usize, column_cap: usize) -> Self {
        Self {
            window: vec![0.0; window_cap.max(2)],
            averages: Vec::new(),
            last: Vec::new(),
            ceiling_db: LOWEST_CEILING_DB,
            columns: vec![Column::default(); column_cap.max(1)],
            prefixes: XPrefixes::with_capacity(column_cap.max(1)),
        }
    }

    /// Capped at the ring, so at extreme rates the trace narrows in time.
    fn window_len(&self, sample_rate: u32) -> usize {
        samples_for_ms(sample_rate, WINDOW_MS).clamp(2, self.window.len())
    }

    /// Filled with the most recent samples, oldest first.
    pub fn window_mut(&mut self, sample_rate: u32) -> &mut [f32] {
        let len = self.window_len(sample_rate);
        &mut self.window[..len]
    }

    /// The columns without their path, for the tests. Inactive (paused, hidden, not started), the
    /// last trace collapses toward the centre line rather than freezing, so the caller's idle check
    /// can stop its timer.
    pub fn analyze(&mut self, active: bool, sample_rate: u32, columns: usize) -> &[Column] {
        let width = self.fill_columns(active, sample_rate, columns);
        &self.columns[..width]
    }

    /// Not `analyze` plus [`write_path_commands`] at the call site, whose borrow would lock the
    /// caller out of the prefix table.
    pub fn trace(
        &mut self,
        active: bool,
        sample_rate: u32,
        columns: usize,
        out: &mut String,
    ) -> &[Column] {
        let width = self.fill_columns(active, sample_rate, columns);
        self.prefixes.fit(width);
        write_path(&self.columns[..width], &self.prefixes, out);
        &self.columns[..width]
    }

    fn fill_columns(&mut self, active: bool, sample_rate: u32, columns: usize) -> usize {
        let width = columns.clamp(1, self.columns.len());
        if active {
            let window = self.window_len(sample_rate);
            let drawn = self.drawn_samples(window, width);
            min_max_columns(&self.window[drawn], &mut self.columns[..width]);
            self.fit_to_strip(width);
        } else {
            // The whole buffer, not just the drawn prefix: the strip can be resized while
            // paused, and a column that widened back into view undecayed would pop.
            for column in &mut self.columns {
                column.min *= VISUALIZER_DECAY;
                column.max *= VISUALIZER_DECAY;
            }
        }
        width
    }

    /// The samples of a `window` long one that `width` columns draw, keeping the averages they were
    /// matched by for the next frame.
    fn drawn_samples(&mut self, window: usize, width: usize) -> Range<usize> {
        let points = width * WINDOW_MS as usize / WAVE_SPAN_MS as usize;
        self.averages.resize(points, 0.0);
        average_into(&self.window[..window], &mut self.averages);

        if self.last.len() != width {
            // By place, so the wave holds still through a resize too.
            self.last = (0..width).map(|point| level_at(&self.last, point, width)).collect();
        }
        let start = best_match(&self.averages, &self.last);
        self.last.copy_from_slice(&self.averages[start..start + width]);

        start * window / points..(start + width) * window / points
    }

    /// Scales the drawn columns so the loudest of late reaches the strip's edge, and holds them
    /// inside it.
    fn fit_to_strip(&mut self, width: usize) {
        let drawn = &mut self.columns[..width];
        let loudest = drawn.iter().fold(0.0_f32, |peak, c| peak.max(c.max).max(-c.min));
        self.ceiling_db = follow_loudest(self.ceiling_db, loudest);
        let gain = db_to_linear(-self.ceiling_db);
        for column in drawn {
            column.min = (column.min * gain).clamp(-1.0, 1.0);
            column.max = (column.max * gain).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
#[path = "tests/waveform_tests.rs"]
mod tests;
