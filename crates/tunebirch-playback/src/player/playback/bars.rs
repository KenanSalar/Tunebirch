//! A row of bars as one SVG figure, every edge on a whole device pixel: the live spectrum's and the
//! seek bar's.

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

/// Tight, or at the live spectrum's fixed band count the gaps eat the bars on a narrow window.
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

/// How many bars about `bar_width` logical pixels wide `strip` seats, for a caller whose count
/// follows its width. Counted in the whole-pixel pitch [`write_bar_path`] draws them at, or a
/// fractional scale would leave a share of every pitch unused at the strip's two ends.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a drawable strip's pixels over a pitch of at least one: whole, positive and far inside usize"
)]
pub fn bars_across(strip: StripGeometry, bar_width: f32) -> usize {
    let horizontal = GridAxis::new(strip.x, strip.width, strip.scale);
    if !horizontal.is_drawable() {
        return 0;
    }
    let gap = device_gap(strip.scale);
    let pitch = ((bar_width + BAR_GAP_PX) * strip.scale).round().max(1.0);
    // The last bar needs no gap after it.
    ((horizontal.pixels() + gap) / pitch).floor() as usize
}

/// `levels` as one SVG figure of closed rectangles, normalized to a constant viewbox so the bar
/// count never crosses into Slint, and empty while the strip has fewer device pixels than bars.
/// One figure because `FemtoVG` tessellates a path per element per frame, caching none.
pub fn write_bar_path(levels: &[f32], strip: StripGeometry, anchor: BarAnchor, out: &mut String) {
    out.clear();
    if levels.is_empty() {
        return;
    }
    let count = index_to_f32(levels.len());

    // A strip not yet laid out draws nothing; the pass that sizes it asks again.
    let horizontal = GridAxis::new(strip.x, strip.width, strip.scale);
    let vertical = GridAxis::new(strip.y, strip.height, strip.scale);
    if !horizontal.is_drawable() || !vertical.is_drawable() {
        return;
    }

    // A whole pitch, so every bar and every gap match; the remainder goes to the two ends.
    let Some((pitch, gap)) = bar_pitch(horizontal.pixels(), count, device_gap(strip.scale)) else {
        return;
    };
    let bar_width = pitch - gap;
    let span = pitch * count - gap;
    let origin = horizontal.first + ((horizontal.pixels() - span) * 0.5).round();
    let rows = anchor.usable_rows(vertical.pixels(), bar_width);
    // A silent bar rests as a square mark rather than vanishing.
    let floor = bar_width.min(rows);
    let middle = vertical.first + rows * 0.5;

    for (i, &level) in levels.iter().enumerate() {
        let height = (level.clamp(0.0, 1.0) * rows).max(floor);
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
        let left = origin + index_to_f32(i) * pitch;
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

/// [`BAR_GAP_PX`] in whole device pixels, at least one.
fn device_gap(scale: f32) -> f32 {
    (BAR_GAP_PX * scale).round().max(1.0)
}

/// The widest whole-pixel pitch whose last bar ends inside the strip, `None` with fewer pixels
/// than bars. The gap is held to half the pitch and dropped below two pixels a bar, or a narrow
/// strip degrades into hairlines; the pitch is re-checked against the gap it got.
fn bar_pitch(pixels: f32, count: f32, preferred_gap: f32) -> Option<(f32, f32)> {
    if pixels < count {
        return None;
    }
    let gap_at = |pitch: f32| {
        if pitch < 2.0 { 0.0 } else { preferred_gap.min((pitch * 0.5).floor()) }
    };
    let mut pitch = ((pixels + preferred_gap) / count).floor();
    while pitch * count - gap_at(pitch) > pixels {
        pitch -= 1.0;
    }
    Some((pitch, gap_at(pitch)))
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
