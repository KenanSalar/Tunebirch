#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeRow {
    JumpBackIn,
    RecentlyAdded,
    MostPlayed,
    ForgottenFavorites,
}

impl HomeRow {
    /// Every row, in the order the page draws and loads them.
    pub const ALL: [Self; 4] =
        [Self::JumpBackIn, Self::RecentlyAdded, Self::MostPlayed, Self::ForgottenFavorites];

    /// The spelling `settings.json` keeps for a hidden row, so a renamed variant never repoints a
    /// saved choice.
    pub fn key(self) -> &'static str {
        match self {
            Self::JumpBackIn => "jump_back_in",
            Self::RecentlyAdded => "recently_added",
            Self::MostPlayed => "most_played",
            Self::ForgottenFavorites => "forgotten_favorites",
        }
    }
}
