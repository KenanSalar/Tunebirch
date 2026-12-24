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

#[derive(Clone)]
pub struct LyricsLookup;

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

    /// To show, flip or check the switch. What lets a fetch through is a `SwitchedClient`.
    pub fn flag(&self) -> &SharedFlag {
        &self.flag
    }
}
