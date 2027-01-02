//! The strip a figure is drawn on, in the device pixels of what it is drawn into: what the bars and
//! the waveform's line share.

use std::fmt::NumBuffer;

/// The strip in logical pixels, which its figure's sizes are given in.
#[derive(Clone, Copy, Debug)]
pub struct StripGeometry {
    /// From the left edge of what the strip is drawn into.
    pub x: f32,
    /// From the top edge of what the strip is drawn into.
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// Device pixels per logical one, which a figure is written in.
    pub scale: f32,
}

impl StripGeometry {
    pub(super) fn horizontal(self) -> GridAxis {
        GridAxis::new(self.x, self.width, self.scale)
    }

    pub(super) fn vertical(self) -> GridAxis {
        GridAxis::new(self.y, self.height, self.scale)
    }
}

/// One axis on the grid of device pixels the strip is drawn into. The renderer rounds neither
/// origin nor scale, and with anti-aliasing off an edge on a pixel centre lets float noise pick its
/// side; laid out between grid lines, every edge is half a pixel clear.
pub(super) struct GridAxis {
    /// The first grid line inside the strip.
    pub(super) first: f32,
    /// The last grid line inside the strip.
    last: f32,
}

impl GridAxis {
    fn new(origin: f32, length: f32, scale: f32) -> Self {
        let start = origin * scale;
        Self { first: start.ceil(), last: (start + length * scale).floor() }
    }

    /// Whole device pixels between the first grid line and the last.
    pub(super) fn pixels(&self) -> f32 {
        self.last - self.first
    }

    /// Whether there is a whole pixel to draw into. False for a strip no layout pass has sized
    /// yet, and for any geometry that isn't a number.
    pub(super) fn is_drawable(&self) -> bool {
        self.pixels().is_finite() && self.pixels() >= 1.0
    }
}

/// The level of place `place` of `count`, by where that falls along `levels`: a resized strip draws
/// before its levels are read again for the new count. 0 with no levels at all.
pub fn level_at(levels: &[f32], place: usize, count: usize) -> f32 {
    levels.get(place * levels.len() / count).copied().unwrap_or(0.0)
}

/// `pixels`, a whole number of them, after the command or separator it belongs to.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a grid line of a window or the distance between two: whole and far inside i32"
)]
pub(super) fn push_pixels(out: &mut String, prefix: char, pixels: f32) {
    out.push(prefix);
    out.push_str((pixels as i32).format_into(&mut NumBuffer::new()));
}

#[cfg(test)]
#[path = "tests/strip_tests.rs"]
mod tests;
