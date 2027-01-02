//! Tests for the bar figure: the pixel grid, the levels, the anchors and the playhead.

use super::*;

fn strip_at(x: f32, y: f32, width: f32, height: f32, scale: f32) -> StripGeometry {
    StripGeometry { x, y, width, height, scale }
}

/// A strip anchored on the window's origin, so an edge is also its distance into the strip.
fn strip(width: f32, height: f32, scale: f32) -> StripGeometry {
    strip_at(0.0, 0.0, width, height, scale)
}

fn bar_path(levels: &[f32], strip: StripGeometry, anchor: BarAnchor) -> String {
    let mut out = String::new();
    write_bar_path(levels, strip, anchor, &mut out);
    out
}

fn one_bar_path(bar: usize, levels: &[f32], strip: StripGeometry, anchor: BarAnchor) -> String {
    let mut out = "stale".to_owned();
    write_one_bar(bar, levels, strip, anchor, &mut out);
    out
}

/// One bar as the path carries it, every edge in device pixels.
#[derive(Debug, PartialEq)]
struct PathBar {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}

/// The bars a path draws, left to right.
fn path_bars(path: &str) -> Vec<PathBar> {
    path.split_terminator('Z').flat_map(outline_bars).collect()
}

/// The bars of one outline, which goes around each up its right side, left along its top and down
/// its left side.
fn outline_bars(outline: &str) -> Vec<PathBar> {
    let mut bars: Vec<PathBar> = corners(outline)
        .array_windows()
        .filter(|[before, right_top, left_top, after]| {
            right_top.1 < before.1 && left_top.0 < right_top.0 && after.1 > left_top.1
        })
        .map(|&[_, (right, top), (left, _), (_, bottom)]| PathBar { left, right, top, bottom })
        .collect();
    bars.reverse();
    bars
}

/// Where `M{x} {y}` and the relative `h` and `v` after it lead, back to the start at the end.
fn corners(outline: &str) -> Vec<(f32, f32)> {
    let mut numbers = outline.split(['h', 'v']);
    let opening = numbers.next().unwrap_or_default().trim_start_matches('M');
    let (x, y) = opening.split_once(' ').unwrap_or_default();
    let mut at = (whole_pixels(x), whole_pixels(y));

    let mut corners = vec![at];
    for (command, distance) in outline.matches(['h', 'v']).zip(numbers) {
        match command {
            "h" => at.0 += whole_pixels(distance),
            _ => at.1 += whole_pixels(distance),
        }
        corners.push(at);
    }
    corners.extend_from_within(..1);
    corners
}

/// What the outlines of a path enclose together in square device pixels, positive where they are
/// wound the way Slint fills.
fn enclosed_area(path: &str) -> f32 {
    path.split_terminator('Z')
        .flat_map(|outline| {
            corners(outline).array_windows().map(|[a, b]| b.0 * a.1 - a.0 * b.1).collect::<Vec<_>>()
        })
        .sum::<f32>()
        * 0.5
}

/// NaN for anything but a whole number, which fails whatever assertion reads it.
fn whole_pixels(digits: &str) -> f32 {
    digits.parse::<i16>().map_or(f32::NAN, f32::from)
}

/// The horizontal rhythm of a figure drawn on a strip anchored at the origin, in whole device
/// pixels.
#[derive(Debug, PartialEq)]
struct Rhythm {
    widths: Vec<f32>,
    gaps: Vec<f32>,
    left_margin: f32,
    right_margin: f32,
}

fn rhythm(path: &str, strip: StripGeometry) -> Rhythm {
    let extent = strip.width * strip.scale;
    let edges: Vec<(f32, f32)> = path_bars(path).iter().map(|bar| (bar.left, bar.right)).collect();
    Rhythm {
        widths: edges.iter().map(|&(left, right)| right - left).collect(),
        gaps: edges
            .windows(2)
            .map(|pair| match pair {
                [(_, right), (next_left, _)] => next_left - right,
                _ => f32::NAN,
            })
            .collect(),
        left_margin: edges.first().map_or(f32::NAN, |&(left, _)| left),
        right_margin: edges.last().map_or(f32::NAN, |&(_, right)| extent - right),
    }
}

/// Each bar's `(top, bottom)` row on a strip anchored at the origin.
fn rows(path: &str) -> Vec<(f32, f32)> {
    path_bars(path).iter().map(|bar| (bar.top, bar.bottom)).collect()
}

/// 127 and 128 px straddle a count: a bar is added only once the strip has room for all of it.
#[test]
fn every_bar_is_as_wide_as_every_other_and_ends_inside_the_strip() {
    // (logical width, scale, bar count, then bar, gap, left and right margin in device pixels).
    let cases = [
        (3.0, 1.0, 1, 3.0, 2.0, 0.0, 0.0),
        (127.0, 1.0, 25, 3.0, 2.0, 2.0, 2.0),
        (128.0, 1.0, 26, 3.0, 2.0, 0.0, 0.0),
        (640.0, 1.0, 128, 3.0, 2.0, 1.0, 1.0),
        (640.0, 1.25, 133, 3.0, 3.0, 3.0, 2.0),
        (640.0, 1.5, 120, 5.0, 3.0, 2.0, 1.0),
        (640.0, 2.0, 128, 6.0, 4.0, 2.0, 2.0),
    ];
    for (width, scale, bars, bar, gap, left_margin, right_margin) in cases {
        let geometry = strip(width, 56.0, scale);
        let path = bar_path(&[], geometry, BarAnchor::Baseline);
        assert_eq!(
            rhythm(&path, geometry),
            Rhythm {
                widths: vec![bar; bars],
                gaps: vec![gap; bars - 1],
                left_margin,
                right_margin
            },
            "a {width} px strip at scale {scale}"
        );
    }
}

#[test]
fn a_strip_narrower_than_a_bar_draws_nothing() {
    assert_eq!(bar_path(&[1.0], strip(2.0, 56.0, 1.0), BarAnchor::Baseline), "");
}

#[test]
fn an_undrawable_strip_empties_a_path_it_was_handed() {
    // A visualizer session writes its figures into one buffer, so one left uncleared keeps
    // drawing after the strip stops being measurable.
    let unmeasurable =
        [strip(0.0, 56.0, 1.0), strip(600.0, 0.0, 1.0), strip(600.0, 56.0, f32::NAN)];
    for geometry in unmeasurable {
        let mut out = "M0 56h3v-56h-3Z".to_owned();
        write_bar_path(&[0.5], geometry, BarAnchor::Baseline, &mut out);
        assert_eq!(out, "", "{geometry:?}");
    }
}

#[test]
fn every_edge_lands_on_the_device_pixel_grid() {
    let levels = [0.0, 0.3, 0.55, 1.0, 0.8, 0.1, 0.45, 0.9];
    let fractional = [
        strip_at(0.5, 0.25, 80.0, 40.0, 1.0),
        strip_at(100.3, 7.7, 80.0, 40.0, 1.25),
        strip_at(0.4, 0.4, 60.0, 30.0, 1.5),
    ];
    for geometry in fractional {
        let StripGeometry { x, y, width, height, scale } = geometry;
        // `path_bars` reads an edge off the grid as NaN, which no range contains.
        let across = x * scale..=(x + width) * scale;
        let down = y * scale..=(y + height) * scale;
        let bars = path_bars(&bar_path(&levels, geometry, BarAnchor::Baseline));
        assert_eq!(bars.len(), bars_across(geometry), "{geometry:?}");
        for bar in bars {
            assert!(across.contains(&bar.left), "left edge off the strip's grid: {geometry:?}");
            assert!(across.contains(&bar.right), "right edge off the strip's grid: {geometry:?}");
            assert!(down.contains(&bar.top), "top edge off the strip's grid: {geometry:?}");
            assert!(down.contains(&bar.bottom), "bottom off the strip's grid: {geometry:?}");
        }
    }
}

#[test]
fn a_silent_bar_rests_as_a_square_mark() {
    let path = bar_path(&[0.0; 128], strip(640.0, 56.0, 1.0), BarAnchor::Baseline);
    assert_eq!(rows(&path), vec![(53.0, 56.0); 128]);
}

#[test]
fn a_level_outside_zero_to_one_is_clamped() {
    // Four 3 px bars on a 56 px column: below zero and NaN rest at the floor, above one fills it.
    let levels = [-1.0, f32::NAN, 2.0, f32::INFINITY];
    let path = bar_path(&levels, strip(18.0, 56.0, 1.0), BarAnchor::Baseline);
    assert_eq!(rows(&path), vec![(53.0, 56.0), (53.0, 56.0), (0.0, 56.0), (0.0, 56.0)]);
}

#[test]
fn a_centred_bar_splits_its_height_about_the_middle() {
    // A bar's height is its total in every anchoring, half of it either side of row 28. The silent
    // one's three rows can't split evenly, so it leans down by half of one.
    let path = bar_path(&[0.5, 0.0, 1.0, 0.25], strip(18.0, 56.0, 1.0), BarAnchor::Centre);
    assert_eq!(rows(&path), vec![(14.0, 42.0), (27.0, 30.0), (0.0, 56.0), (21.0, 35.0)]);
}

/// The seek bar's bars stand still, where one half a pixel off its neighbours shows. So every bar
/// shares one middle, a row given up where the strip and a bar's width can't.
#[test]
fn exactly_centred_bars_share_one_middle_to_the_pixel() {
    let levels = [0.0, 0.5, 1.0, 0.875];
    let rows_of = |height, scale| {
        rows(&bar_path(&levels, strip(18.0, height, scale), BarAnchor::ExactCentre))
    };

    // 28 rows and a 3 px bar: the middle is 13.5, and the last row stays empty.
    assert_eq!(rows_of(28.0, 1.0), vec![(12.0, 15.0), (7.0, 20.0), (0.0, 27.0), (2.0, 25.0)]);
    // 29 rows and a 3 px bar share 14.5 as they are.
    assert_eq!(rows_of(29.0, 1.0), vec![(13.0, 16.0), (7.0, 22.0), (0.0, 29.0), (2.0, 27.0)]);
    // 56 rows and a 6 px bar share 28. The last bar's 49 rows leave three and a half at each end,
    // which rounded end by end would part its middle from the others'.
    assert_eq!(rows_of(28.0, 2.0), vec![(25.0, 31.0), (14.0, 42.0), (0.0, 56.0), (4.0, 52.0)]);
}

/// Bars share an outline, so the stretch between two of them has to enclose nothing and the whole
/// has to wind one way, or Slint takes it for a hole.
#[test]
fn joined_bars_enclose_their_own_area_and_nothing_between() {
    // Two full 3 px bars and two resting ones of 3 rows. An exact centre gives up one row of 56.
    let rows =
        [(BarAnchor::Baseline, 354.0), (BarAnchor::Centre, 354.0), (BarAnchor::ExactCentre, 348.0)];
    for (anchor, expected) in rows {
        let path = bar_path(&[1.0, 0.0, 1.0, 0.0], strip(18.0, 56.0, 1.0), anchor);

        assert_eq!(enclosed_area(&path), expected, "{anchor:?}: {path}");
    }
}

#[test]
fn a_bar_fills_a_strip_of_its_own_width() {
    // Lower edge first, then back along the top: the winding femtovg reads as solid.
    assert_eq!(bar_path(&[1.0], strip(3.0, 56.0, 1.0), BarAnchor::Baseline), "M0 56h3v-56h-3Z");
}

/// The bar playing is drawn over its place in the whole figure, so a pixel apart would show as a
/// second edge. Enough bars for three outlines, the lone one being an outline of its own.
#[test]
fn a_bar_by_itself_stands_where_the_whole_figure_has_it() {
    let geometry = strip(200.0, 28.0, 1.25);
    let levels: Vec<f32> = (0..42).map(|bar| index_to_f32(bar * 5 % 42) / 41.0).collect();
    for anchor in [BarAnchor::Baseline, BarAnchor::Centre, BarAnchor::ExactCentre] {
        let whole = path_bars(&bar_path(&levels, geometry, anchor));

        let alone: Vec<PathBar> = (0..42)
            .flat_map(|bar| path_bars(&one_bar_path(bar, &levels, geometry, anchor)))
            .collect();

        assert_eq!(whole.len(), 42, "{anchor:?}");
        assert_eq!(alone, whole, "{anchor:?}");
    }
}

/// At the track's end the bar playing is one past the last.
#[test]
fn no_bar_is_drawn_past_the_last() {
    let rows = [
        ("one past the last of four", 4, strip(18.0, 28.0, 1.0)),
        ("further past it", 9, strip(18.0, 28.0, 1.0)),
        ("the first of a strip not laid out", 0, strip(0.0, 28.0, 1.0)),
    ];
    for (what, bar, geometry) in rows {
        assert_eq!(one_bar_path(bar, &[1.0], geometry, BarAnchor::ExactCentre), "", "{what}");
    }
}

// --- bar_playhead ------------------------------------------------------------

/// Counted in bars, each an equal share of the track with its gap, and the end of the played ones
/// halfway into a gap so that a clip there cuts none.
#[test]
fn the_playhead_moves_through_the_bars_by_equal_shares_of_the_track() {
    // Four 3 px bars from the left edge, 2 px apart.
    let four = strip(18.0, 28.0, 1.0);
    // 133 bars of 3 device pixels from the third on, 3 apart.
    let fractional = strip(640.0, 28.0, 1.25);
    let rows = [
        ("the start", four, 0.0, 0.0, 0, 0.0),
        ("halfway through the first bar", four, 0.125, 0.0, 0, 0.5),
        ("the start of the second", four, 0.25, 4.0, 1, 0.0),
        ("halfway through the third", four, 0.625, 9.0, 2, 0.5),
        ("the end", four, 1.0, 19.0, 4, 0.0),
        ("before the start", four, -0.5, 0.0, 0, 0.0),
        ("past the end", four, 1.5, 19.0, 4, 0.0),
        ("the middle at a fractional scale", fractional, 0.5, 318.0, 66, 0.5),
    ];
    for (what, geometry, played, played_end, playing_bar, playing_share) in rows {
        assert_eq!(
            bar_playhead(geometry, played),
            BarPlayhead { played_end, playing_bar, playing_share },
            "{what}"
        );
    }
}
