//! What more than one suite here builds on.

use std::num::NonZero;

use tunebirch_audio::player::source::audio::Shape;

/// A [`Shape`] from the plain integers a test spells.
pub(crate) fn shape(channels: u16, rate: u32) -> Shape {
    Shape {
        channels: NonZero::new(channels).unwrap_or(NonZero::<u16>::MIN),
        rate: NonZero::new(rate).unwrap_or(NonZero::<u32>::MIN),
    }
}
