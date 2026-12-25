//! The bounds on volume and speed, and the volume conversion both ways.

/// Percent, and the true ceiling: amplitude tops out at unity, with no boost band above it. The
/// mixer sums unclamped, so raising it owes clip protection.
pub const MAX_VOLUME: u32 = 100;
pub const MIN_SPEED: f64 = 0.25;
/// Capped because speed is plain resampling, which shifts pitch with it.
pub const MAX_SPEED: f64 = 2.0;

/// The one conversion from a stored volume and mute flag to the amplitude the backend and MPRIS
/// both take.
pub fn volume_to_amplitude(volume: u32, is_muted: bool) -> f64 {
    if is_muted { 0.0 } else { f64::from(volume) / 100.0 }
}

/// The way back, for an OS media panel or the device's own control. Clamped, since a host may
/// send anything, and rounded so the quietest step is reachable from half a percent.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to [0, 1] before the scale, so the rounded value fits a u32"
)]
pub fn amplitude_to_volume(amplitude: f64) -> u32 {
    (amplitude.clamp(0.0, 1.0) * 100.0).round() as u32
}

#[cfg(test)]
#[path = "tests/levels_tests.rs"]
mod tests;
