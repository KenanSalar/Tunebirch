//! Tests for a level looked up by its place along a strip. The pixel grid is tested through the
//! figures laid out on it.

use super::level_at;

/// A strip draws once at its new width before its levels are read again, so every count has to find
/// a level for each of its places.
#[test]
fn a_place_takes_the_level_as_far_along_as_itself() {
    let rows: [(&str, &[f32], &[f32]); 6] = [
        ("as many places", &[0.1, 0.2, 0.3], &[0.1, 0.2, 0.3]),
        ("twice as many", &[0.1, 0.2], &[0.1, 0.1, 0.2, 0.2]),
        ("half as many", &[0.1, 0.2, 0.3, 0.4], &[0.1, 0.3]),
        ("a count that doesn't divide", &[0.1, 0.2, 0.3], &[0.1, 0.1, 0.2, 0.2, 0.3]),
        ("one place", &[0.1, 0.2], &[0.1]),
        ("no levels", &[], &[0.0, 0.0]),
    ];
    for (what, levels, expected) in rows {
        let count = expected.len();

        let found: Vec<f32> = (0..count).map(|place| level_at(levels, place, count)).collect();

        assert_eq!(found, expected, "{what}");
    }
}
