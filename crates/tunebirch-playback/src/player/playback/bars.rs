//! A row of bars as one SVG figure, every edge on a whole device pixel: the live spectrum's and the
//! seek bar's.

use std::ops::Range;

use super::dsp::{index_to_f32, push_fixed};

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

/// Enough that a normalized edge round-trips nearer its pixel than the half-pixel either side, or
/// a bar changes width; the most [`push_fixed`]'s `u16` scale carries.
const COORD_DECIMALS: u32 = 4;

/// One axis on the device-pixel grid. The renderer rounds neither origin nor scale, and with
/// anti-aliasing off an edge on a pixel centre lets float noise pick its side; laid out between
/// grid lines, every edge is half a pixel clear.
struct GridAxis {
    /// How far past a grid line the strip starts, in device pixels.
    phase: f32,
    /// The first grid line inside the strip.
    first: f32,
    /// The last grid line inside the strip.
    last: f32,
    /// The strip's device-pixel length, which the viewbox normalizes against.
    extent: f32,
}

impl GridAxis {
    fn new(origin: f32, length: f32, scale: f32) -> Self {
        let phase = (origin * scale).rem_euclid(1.0);
        let extent = length * scale;
        Self { phase, first: phase.ceil(), last: (phase + extent).floor(), extent }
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

    /// A grid line as a fraction of the strip, which `fit: fill` maps back onto that line.
    fn normalize(&self, line: f32) -> f32 {
        (line - self.phase) / self.extent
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
        played_end: (horizontal.normalize(mid_gap) * strip.width).max(0.0),
        playing_bar,
        playing_share: bars_played - index_to_f32(playing_bar),
    }
}

/// The level of bar `bar` of `count`, by its place along `levels`: a resized strip draws before its
/// levels are read again for the new count. 0 with no levels at all.
pub fn level_at(levels: &[f32], bar: usize, count: usize) -> f32 {
    levels.get(bar * levels.len() / count).copied().unwrap_or(0.0)
}

/// As many bars as `strip` seats, each at its [`level_at`], as one SVG figure of closed rectangles
/// normalized to a constant viewbox so the count never crosses into Slint. No levels draw every bar
/// at rest. One figure because `FemtoVG` tessellates a path per element per frame, caching none.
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
    let bar_width = bars.pitch.bar;
    let rows = anchor.usable_rows(vertical.pixels(), bar_width);
    // A silent bar rests as a square mark rather than vanishing.
    let floor = bar_width.min(rows);
    let middle = vertical.first + rows * 0.5;

    for i in drawn {
        let height = (level_at(levels, i, bars.count).clamp(0.0, 1.0) * rows).max(floor);
        let (top, bottom) = match anchor {
            BarAnchor::Baseline => (vertical.last - height, vertical.last),
            // The total in every anchoring, half either side of the axis.
            BarAnchor::Centre => (middle - height * 0.5, middle + height * 0.5),
            // One inset for both ends, where rounding each edge by itself can part them by a row.
            BarAnchor::ExactCentre => {
                let inset = ((rows - height) * 0.5).round();
                (vertical.first + inset, vertical.first + rows - inset)
            }
        };
        let top = top.round();
        // A bar at the floor can round both edges onto one row, which would draw nothing at all.
        let bottom = bottom.round().max(top + 1.0);
        let left = bars.left_edge(i);
        let right = left + bar_width;

        let (left, right) = (horizontal.normalize(left), horizontal.normalize(right));
        let (top, bottom) = (vertical.normalize(top), vertical.normalize(bottom));
        // Lower edge first, `waveform`'s winding, femtovg taking a negative area for a hole. `H`
        // and `V` keep a string formatted every tick and parsed every frame short.
        push_vertex(out, "M", left, bottom);
        push_coordinate(out, " H", right);
        push_coordinate(out, " V", top);
        push_coordinate(out, " H", left);
        out.push('Z');
    }
}

/// One `"<cmd><x> <y>"` vertex.
fn push_vertex(out: &mut String, command: &str, x: f32, y: f32) {
    push_coordinate(out, command, x);
    out.push(' ');
    push_fixed::<COORD_DECIMALS>(out, y);
}

/// One `"<cmd><value>"` command taking a single coordinate.
fn push_coordinate(out: &mut String, command: &str, value: f32) {
    out.push_str(command);
    push_fixed::<COORD_DECIMALS>(out, value);
}

#[cfg(test)]
#[path = "tests/bars_tests.rs"]
mod tests;
