/// A row of the Home page.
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
}
