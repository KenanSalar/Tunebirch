use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStatus {
    Stopped,
    Playing,
    Paused,
    /// Nothing audible yet: a station connecting, or a track start waiting on its record. Never a
    /// rebuffer, which stays `Playing` and raises `StreamShared::is_buffering`, since the OS
    /// reporting sites map this one to stopped.
    Loading,
}

impl PlaybackStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PlaybackStatus::Stopped => "stopped",
            PlaybackStatus::Playing => "playing",
            PlaybackStatus::Paused => "paused",
            PlaybackStatus::Loading => "loading",
        }
    }

    /// Paused or stopped: nothing sounds and nothing is on its way.
    pub fn is_idle(self) -> bool {
        match self {
            PlaybackStatus::Paused | PlaybackStatus::Stopped => true,
            PlaybackStatus::Playing | PlaybackStatus::Loading => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            RepeatMode::Off => "off",
            RepeatMode::All => "all",
            RepeatMode::One => "one",
        }
    }

    /// True when manual next/previous wraps and Up Next renders a wrapping slice.
    pub fn wraps(self) -> bool {
        matches!(self, Self::All | Self::One)
    }
}

/// How a shuffle orders the queue. Whether one is on is kept apart, so turning it back on brings
/// back the mode picked last.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShuffleMode {
    /// Every song has the same chance to come next.
    #[default]
    AnyOrder,
    /// Each artist's songs are spread out over the list.
    SpreadArtists,
    /// Albums come in random order, each played through in its own.
    Albums,
}

impl ShuffleMode {
    /// Whether an album's songs end up scattered among the others.
    pub fn takes_albums_apart(self) -> bool {
        match self {
            Self::AnyOrder | Self::SpreadArtists => true,
            Self::Albums => false,
        }
    }
}

#[cfg(test)]
#[path = "tests/status_tests.rs"]
mod tests;
