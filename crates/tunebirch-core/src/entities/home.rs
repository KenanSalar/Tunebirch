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
