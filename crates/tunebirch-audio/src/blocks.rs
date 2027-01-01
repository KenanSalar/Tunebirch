//! A track's decoder read off the deck a block at a time, for what is measured rather than played.
//! A stop is asked for ahead of each block, so a block's length bounds how long one waits.

use std::time::Duration;

use crate::player::source::audio::{AudioSource, Sample, frames_in};
use crate::player::source::decode::Ended;
use crate::player::source::file_decode::FileDecoder;

/// A read stopped before its end, leaving nothing partial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

pub(crate) struct Blocks {
    decoder: FileDecoder,
    block_frames: usize,
    block: Vec<Sample>,
}

impl Blocks {
    pub(crate) fn of_frames(decoder: FileDecoder, block_frames: usize) -> Self {
        Self { decoder, block_frames, block: Vec::new() }
    }

    /// Blocks each `length` long at the decoder's own rate.
    pub(crate) fn lasting(decoder: FileDecoder, length: Duration) -> Self {
        let frames = frames_in(length, decoder.sample_rate());
        Self::of_frames(decoder, usize::try_from(frames).unwrap_or(usize::MAX))
    }

    /// The next block in whole interleaved frames, the last one short. `None` once it has ended.
    pub(crate) fn next_block(
        &mut self,
        stop: &impl Fn() -> bool,
    ) -> Result<Option<&[Sample]>, Stopped> {
        if stop() {
            return Err(Stopped);
        }
        self.decoder.fill_block(&mut self.block, self.block_frames);
        Ok((!self.block.is_empty()).then_some(self.block.as_slice()))
    }

    pub(crate) fn ended(&self) -> Option<Ended> {
        self.decoder.ended()
    }
}
