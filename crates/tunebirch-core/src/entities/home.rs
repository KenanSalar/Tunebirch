/// The most pins the Home page takes, its rows being what the page is for.
pub const MAX_HOME_PINS: i64 = 8;

/// What a pin on the Home page opens, by its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomePin {
    Album(i64),
    Artist(i64),
    Playlist(i64),
}

/// How a pin went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinOutcome {
    Pinned,
    /// [`MAX_HOME_PINS`] others are there already.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeRow {
    JumpBackIn,
    RecentlyAdded,
    Rediscover,
    MostPlayed,
    ForgottenFavorites,
}

impl HomeRow {
    /// Every row, in the order the page draws and loads them.
    pub const ALL: [Self; 5] = [
        Self::JumpBackIn,
        Self::RecentlyAdded,
        Self::Rediscover,
        Self::MostPlayed,
        Self::ForgottenFavorites,
    ];

    /// Whether the row's cards are albums, drawn as covers, rather than songs, drawn as a list.
    pub fn holds_albums(self) -> bool {
        match self {
            Self::JumpBackIn | Self::RecentlyAdded | Self::Rediscover => true,
            Self::MostPlayed | Self::ForgottenFavorites => false,
        }
    }

    /// The spelling `settings.json` keeps for a hidden row, so a renamed variant never repoints a
    /// saved choice.
    pub fn key(self) -> &'static str {
        match self {
            Self::JumpBackIn => "jump_back_in",
            Self::RecentlyAdded => "recently_added",
            Self::Rediscover => "rediscover",
            Self::MostPlayed => "most_played",
            Self::ForgottenFavorites => "forgotten_favorites",
        }
    }
}
