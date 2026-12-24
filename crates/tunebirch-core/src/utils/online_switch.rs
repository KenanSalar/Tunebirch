//! The settings switches a fetch sits behind, each a type of its own so one can't stand in for
//! another.

use std::marker::PhantomData;

use super::shared_flag::SharedFlag;

/// Internet radio: the station directory, station logos and the streams themselves.
#[derive(Clone)]
pub struct Radio;

/// Finding headphone corrections online.
#[derive(Clone)]
pub struct AutoEq;

/// Looking lyrics up online.
#[derive(Clone)]
pub struct LyricsLookup;

/// Looking artist pictures up online.
#[derive(Clone)]
pub struct ArtistPictures;

/// The [`SharedFlag`] behind switch `S`. `tunebirch-net`'s `SwitchedClient` is handed out against
/// one, so the name reaches as far as the fetch.
#[derive(Clone)]
pub struct OnlineSwitch<S> {
    flag: SharedFlag,
    switch: PhantomData<S>,
}

impl<S> OnlineSwitch<S> {
    pub fn new(on: bool) -> Self {
        Self { flag: SharedFlag::new(on), switch: PhantomData }
    }

    /// For a caller that shows or flips the switch and fetches nothing.
    pub fn flag(&self) -> &SharedFlag {
        &self.flag
    }
}
