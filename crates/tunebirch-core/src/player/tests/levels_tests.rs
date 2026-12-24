use super::*;

/// The top end pins the clamp; half a percent pins rounding against a truncating cast.
#[test]
fn the_volume_scale_clamps_its_input_and_rounds_its_output() {
    assert_eq!(amplitude_to_volume(-0.5), 0, "below the floor");
    assert_eq!(amplitude_to_volume(0.0), 0);
    assert_eq!(amplitude_to_volume(0.004), 0, "under half a percent");
    assert_eq!(amplitude_to_volume(0.005), 1, "and on it");
    assert_eq!(amplitude_to_volume(1.0), 100);
    assert_eq!(amplitude_to_volume(2.0), 100, "above the ceiling");
}
