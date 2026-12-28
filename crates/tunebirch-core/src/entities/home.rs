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
