//! [`audio`] is the interface the chain is written against, and imports nothing. [`decode`] is the
//! one Symphonia, [`file_decode`] and [`stream_decode`] handing it only a different `MediaSource`
//! and `Hint`, and [`opus`] the one codec its registry carries itself. [`sample_ring`] keeps every
//! blocking read off the audio callback thread: the disk's behind [`decode_ahead`], a station's
//! behind [`prebuffer`], which `tunebirch-stream` feeds. [`park`] carries a cue track's decoder on
//! into the next track of its file.

pub mod aac_config;
pub mod aac_trim;
pub mod audio;
pub mod decode;
pub mod decode_ahead;
pub mod file_decode;
pub(crate) mod file_source;
pub mod mkv_trim;
pub mod opus;
pub mod park;
pub mod prebuffer;
pub mod sample_ring;
mod span;
pub mod stream_decode;

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helpers;
}
