//! What a decoded stream of samples can come out of, the vocabulary the whole chain is written
//! against, the loudness and silence measured off that same decode, and whether a rewrite kept a
//! file's audio.
//!
//! A new source kind is a new `AudioSource` and nothing else: from here it can't reach the mixer,
//! the state machine or a socket, none being in this crate's manifest. One read off the network is
//! fed from `tunebirch-stream`, as [`player::source::prebuffer`] is.

pub mod audio_match;
pub mod loudness;
pub mod silence;

pub mod player {
    pub mod source;
}
