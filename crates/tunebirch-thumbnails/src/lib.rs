//! The decoded cover cache and the palette read from a cover, kept out of `tunebirch-artwork` so
//! that what only stores covers doesn't build with the UI toolkit.
//!
//! `slint` is here for its pixel buffers and the `Image` handles made from them, never the event
//! loop: `docs/adr/0033-artwork-depends-on-slint.md`.

pub mod cover_thumbs;
pub mod decoded;
pub mod material_you;
