//! How loud a track is along its length, for the seek bar to draw.

/// The most stretches one envelope holds, which bounds what a long track keeps in memory. More than
/// a seek bar has room for bars, so averaging down to it loses none.
const MAX_STRETCHES: usize = 2048;

/// The mean square of each of a track's equal stretches, in order. Kept as power rather than
/// amplitude because power is what averages: a bar over several stretches is as loud as they are
/// together. Holds at least one stretch, each finite.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackEnvelope {
    mean_squares: Box<[f32]>,
}

impl TrackEnvelope {
    /// `None` for a track with nothing in it. A stretch that isn't finite counts as silence: a
    /// float file can hold any bit pattern, and one NaN would spoil every average taking it in.
    pub fn new(mut mean_squares: Vec<f32>) -> Option<Self> {
        if mean_squares.is_empty() {
            return None;
        }
        for mean_square in &mut mean_squares {
            if !mean_square.is_finite() {
                *mean_square = 0.0;
            }
        }
        if mean_squares.len() > MAX_STRETCHES {
            mean_squares = averaged(&mean_squares, MAX_STRETCHES);
        }
        Some(Self { mean_squares: mean_squares.into_boxed_slice() })
    }

    /// The heights of `count` bars across the track, from 0 to 1 with the loudest bar at 1, or all
    /// 0 for a silent track. Linear in amplitude: in dB a mastered track fills nearly every bar.
    pub fn bar_levels(&self, count: usize) -> Vec<f32> {
        let mut levels = averaged(&self.mean_squares, count);
        let loudest = levels.iter().copied().fold(0.0, f32::max);
        if loudest > 0.0 {
            for level in &mut levels {
                *level = (*level / loudest).sqrt();
            }
        }
        levels
    }
}

/// `values` as `count` averages over equal runs, a value repeating where there are fewer of them
/// than runs. `values` holds at least one.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a run's length is far inside f64's exact integers, and an average of f32s fits one"
)]
fn averaged(values: &[f32], count: usize) -> Vec<f32> {
    Vec::from_fn(count, |run| {
        let start = run * values.len() / count;
        let end = ((run + 1) * values.len() / count).max(start + 1);
        let values = &values[start..end];
        let sum: f64 = values.iter().copied().map(f64::from).sum();
        (sum / values.len() as f64) as f32
    })
}

#[cfg(test)]
#[path = "tests/envelope_tests.rs"]
mod tests;
