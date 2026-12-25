//! Live stations: opening one, following the playlists that point at it, and keeping it fed.
//!
//! Apart from `tunebirch-audio`, whose decoder and ring it drives, so that what reads a music file
//! can't open a socket. The deck plays that crate's `PrebufferSource`, so nothing here is a
//! playback source.

mod hls;
mod stall_watch;
pub mod stream_source;

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helpers;
}
