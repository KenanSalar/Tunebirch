//! Lyric sheets as text: reading LRC and TTML, moving their times, sounding their lines out in
//! Latin letters, and the timing editor's draft.
//!
//! The text comes from tags, files and uploads anyone could have written, so nothing here can name
//! the app's state, its database or the network: which text to read and where one is written back
//! are its caller's.

pub mod draft;
pub mod romanize;
pub mod sheet;
pub mod text_print;
