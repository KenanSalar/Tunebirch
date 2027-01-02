//! A row of bars as one SVG figure, every edge on a whole device pixel: the live spectrum's and the
//! seek bar's.

use std::fmt::NumBuffer;
use std::ops::Range;

use super::dsp::index_to_f32;

/// Where a bar grows from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BarAnchor {
    /// Up from the strip's bottom edge.
    Baseline,
    /// Both ways from its centre line, which is the "Mirrored" style.
    Centre,
    /// As [`Self::Centre`], with every bar about the same point to the pixel. For bars that stand
    /// still, where a silent one half a pixel off its neighbours shows.
    ExactCentre,
}

impl BarAnchor {
    /// How many of the strip's `rows` the bars take. Two lengths share a middle only where both are
    /// odd or both even, so an exact centre gives up the last row to match a silent bar's square.
    fn usable_rows(self, rows: f32, bar_width: f32) -> f32 {
        let shares_middle = (rows - bar_width) % 2.0 == 0.0;
        if self == Self::ExactCentre && !shares_middle { rows - 1.0 } else { rows }
    }

    /// How many of a strip's `rows` lie above a bar at `level`, and how many down to its foot. Whole
    /// numbers, and the same wherever the strip stands.
    fn edges(self, level: f32, rows: f32, bar_width: f32) -> (f32, f32) {
        let rows = self.usable_rows(rows, bar_width);
        // A silent bar rests as a square mark rather than vanishing.
        let height = (level.clamp(0.0, 1.0) * rows).max(bar_width.min(rows));
        let (top, bottom) = match self {
            Self::Baseline => (rows - height, rows),
            // The total in every anchoring, half either side of the axis.
            Self::Centre => {
                let inset = (rows - height) * 0.5;
                (inset, rows - inset)
            }
            // One inset for both ends, where rounding each edge by itself can part them by a row.
            Self::ExactCentre => {
                let inset = ((rows - height) * 0.5).round();
                (inset, rows - inset)
            }
        };
        let top = top.round();
        // A bar at the floor can round both edges onto one row, which would draw nothing at all.
        (top, bottom.round().max(top + 1.0))
    }
}

/// The strip in logical pixels, against which the bar gap, the silent floor and the pixel grid are
/// measured.
#[derive(Clone, Copy, Debug)]
pub struct StripGeometry {
    /// From the left edge of what the strip is drawn into.
    pub x: f32,
    /// From the top edge of what the strip is drawn into.
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Device pixels per logical one, [`write_bar_path`] laying edges on whole device pixels.
    pub scale: f32,
}

// In logical pixels. Together they set how many bars a strip seats.
const BAR_WIDTH_PX: f32 = 3.0;
const BAR_GAP_PX: f32 = 2.0;

/// How many neighbouring bars share an outline. `FemtoVG` compares every outline of a path with
/// every other, and fills one as triangles from its first corner, so a longer run is cheaper to set
/// up and has the GPU cover more.
const BARS_PER_OUTLINE: usize = 16;

/// One axis on the grid of device pixels the strip is drawn into. The renderer rounds neither
/// origin nor scale, and with anti-aliasing off an edge on a pixel centre lets float noise pick its
/// side; laid out between grid lines, every edge is half a pixel clear.
struct GridAxis {
    /// The first grid line inside the strip.
    first: f32,
    /// The last grid line inside the strip.
    last: f32,
}

impl GridAxis {
    fn new(origin: f32, length: f32, scale: f32) -> Self {
        let start = origin * scale;
        Self { first: start.ceil(), last: (start + length * scale).floor() }
    }

    /// Whole device pixels between the first grid line and the last.
    fn pixels(&self) -> f32 {
        self.last - self.first
    }

    /// Whether there is a whole pixel to draw into. False for a strip no layout pass has sized
    /// yet, and for any geometry that isn't a number.
    fn is_drawable(&self) -> bool {
        self.pixels().is_finite() && self.pixels() >= 1.0
    }
}

/// A bar and the gap after it in whole device pixels, so every bar and every gap match.
struct BarPitch {
    bar: f32,
    gap: f32,
}

impl BarPitch {
    /// Rounded as one length, the bar taking what the gap leaves: rounded apart, the two can add up
    /// to a pixel more at a fractional scale.
    fn at_scale(scale: f32) -> Self {
        let gap = (BAR_GAP_PX * scale).round().max(1.0);
        let pitch = ((BAR_WIDTH_PX + BAR_GAP_PX) * scale).round();
        Self { bar: (pitch - gap).max(1.0), gap }
    }

    fn length(&self) -> f32 {
        self.bar + self.gap
    }
}

/// A strip's bars along its length, in device pixels.
struct BarRow {
    count: usize,
    /// The first bar's left edge.
    first: f32,
    pitch: BarPitch,
}

impl BarRow {
    /// As many bars as `horizontal` seats, centred on it: none before a layout pass has sized it.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a drawable strip's pixels over a pitch of at least two: whole, positive and far inside usize"
    )]
    fn seated_on(horizontal: &GridAxis, scale: f32) -> Self {
        let pitch = BarPitch::at_scale(scale);
        if !horizontal.is_drawable() {
            return Self { count: 0, first: 0.0, pitch };
        }
        // The last bar needs no gap after it.
        let count = ((horizontal.pixels() + pitch.gap) / pitch.length()).floor() as usize;
        let span = pitch.length() * index_to_f32(count) - pitch.gap;
        let first = horizontal.first + ((horizontal.pixels() - span) * 0.5).round();
        Self { count, first, pitch }
    }

    /// The left edge of bar `bar`, or of where one more would stand.
    fn left_edge(&self, bar: usize) -> f32 {
        self.first + index_to_f32(bar) * self.pitch.length()
    }
}

/// How many bars `strip` seats, 0 before a layout pass has sized it.
pub fn bars_across(strip: StripGeometry) -> usize {
    let horizontal = GridAxis::new(strip.x, strip.width, strip.scale);
    BarRow::seated_on(&horizontal, strip.scale).count
}

/// How far playback is along a strip's bars.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct BarPlayhead {
    /// In logical pixels from the strip's left edge, halfway into the gap after the last bar played
    /// through, so a clip there cuts none.
    pub played_end: f32,
    /// The bar playing, one past the last at the track's end.
    pub playing_bar: usize,
    /// How much of the playing bar's stretch of the track is behind, from 0 up to 1.
    pub playing_share: f32,
}

/// Where `played`, the share of the track behind, falls among `strip`'s bars. Counted in bars
/// because each stands for an equal share of the track: measured in pixels, the gaps would take
/// time of their own with nothing in them to colour.
pub fn bar_playhead(strip: StripGeometry, played: f32) -> BarPlayhead {
    let horizontal = GridAxis::new(strip.x, strip.width, strip.scale);
    let bars = BarRow::seated_on(&horizontal, strip.scale);
    if bars.count == 0 {
        return BarPlayhead::default();
    }

    let bars_played = played.clamp(0.0, 1.0) * index_to_f32(bars.count);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a share of the count: whole, positive and no more than it"
    )]
    let playing_bar = bars_played.floor() as usize;
    let mid_gap = bars.left_edge(playing_bar) - bars.pitch.gap * 0.5;
    BarPlayhead {
        played_end: (mid_gap / strip.scale - strip.x).max(0.0),
        playing_bar,
        playing_share: bars_played - index_to_f32(playing_bar),
    }
}

/// The level of bar `bar` of `count`, by its place along `levels`: a resized strip draws before its
/// levels are read again for the new count. 0 with no levels at all.
pub fn level_at(levels: &[f32], bar: usize, count: usize) -> f32 {
    levels.get(bar * levels.len() / count).copied().unwrap_or(0.0)
}

/// As many bars as `strip` seats, each at its [`level_at`], as one SVG figure in the device pixels of
/// what the strip is drawn into, which `bars-figure.slint` sets its viewbox to. No levels draw every
/// bar at rest. One figure because `FemtoVG` tessellates a path per element per frame, caching none.
pub fn write_bar_path(levels: &[f32], strip: StripGeometry, anchor: BarAnchor, out: &mut String) {
    write_bars(0..bars_across(strip), levels, strip, anchor, out);
}

/// Bar `bar` of [`write_bar_path`]'s figure by itself, in the same place, or nothing past the last.
pub fn write_one_bar(
    bar: usize,
    levels: &[f32],
    strip: StripGeometry,
    anchor: BarAnchor,
    out: &mut String,
) {
    let last = bars_across(strip).min(bar + 1);
    write_bars(bar..last, levels, strip, anchor, out);
}

/// Those of `strip`'s bars that `drawn` names, all of which it seats.
fn write_bars(
    drawn: Range<usize>,
    levels: &[f32],
    strip: StripGeometry,
    anchor: BarAnchor,
    out: &mut String,
) {
    out.clear();

    // A strip not yet laid out draws nothing; the pass that sizes it asks again.
    let horizontal = GridAxis::new(strip.x, strip.width, strip.scale);
    let vertical = GridAxis::new(strip.y, strip.height, strip.scale);
    if !horizontal.is_drawable() || !vertical.is_drawable() {
        return;
    }

    let bars = BarRow::seated_on(&horizontal, strip.scale);
    let edges = |bar| {
        let (top, bottom) =
            anchor.edges(level_at(levels, bar, bars.count), vertical.pixels(), bars.pitch.bar);
        (vertical.first + top, vertical.first + bottom)
    };
    for first in drawn.clone().step_by(BARS_PER_OUTLINE) {
        let end = drawn.end.min(first + BARS_PER_OUTLINE);
        push_outline(out, first..end, &bars, edges);
    }
}

/// The bars of `run` as one outline: level with the first one's foot to the last, then back around
/// each in turn. Between two bars that line is walked both ways, so it encloses nothing.
///
/// Lower edge first and closed down the first bar's left side, Slint taking a negative area for a
/// hole and leaving the closing edge out of it. Relative moves keep a string written every tick and
/// parsed every frame short, and whole pixels add up exactly.
fn push_outline(
    out: &mut String,
    run: Range<usize>,
    bars: &BarRow,
    edges: impl Fn(usize) -> (f32, f32),
) {
    let BarPitch { bar: bar_width, gap } = bars.pitch;
    let left = bars.left_edge(run.start);
    let (top, foot) = edges(run.start);

    push_pixels(out, 'M', left);
    push_pixels(out, ' ', foot);
    push_pixels(out, 'h', bars.left_edge(run.end) - gap - left);
    for bar in (run.start + 1..run.end).rev() {
        let (top, bottom) = edges(bar);
        push_pixels(out, 'v', top - foot);
        push_pixels(out, 'h', -bar_width);
        push_pixels(out, 'v', bottom - top);

        let past_foot = bottom - foot;
        if past_foot == 0.0 {
            push_pixels(out, 'h', -gap);
        } else {
            push_pixels(out, 'h', bar_width);
            push_pixels(out, 'v', -past_foot);
            push_pixels(out, 'h', -bars.pitch.length());
        }
    }
    push_pixels(out, 'v', top - foot);
    push_pixels(out, 'h', -bar_width);
    out.push('Z');
}

/// `pixels`, a whole number of them, after the command or separator it belongs to.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a grid line of a window or the distance between two: whole and far inside i32"
)]
fn push_pixels(out: &mut String, prefix: char, pixels: f32) {
    out.push(prefix);
    out.push_str((pixels as i32).format_into(&mut NumBuffer::new()));
}

#[cfg(test)]
#[path = "tests/bars_tests.rs"]
mod tests;
