//! The flag struct behind Settings ▸ Library ▸ Home.

use serde::{Deserialize, Serialize};

use super::keys_off;
use tunebirch_core::entities::home::HomeRow;

/// Home ships on, updated installs included: it reads only the library's own database, and a page
/// behind a switch nobody has heard of goes unfound.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeFlags {
    /// Read live through the shadow it seeds on [`crate::state::AppState`] at boot.
    pub home_enabled: bool,
    /// Row keys, for [`keys_off`]'s reason.
    pub home_rows_off: Vec<String>,
}

impl Default for HomeFlags {
    fn default() -> Self {
        Self { home_enabled: true, home_rows_off: Vec::new() }
    }
}

impl HomeFlags {
    pub fn row_on(&self, row: HomeRow) -> bool {
        keys_off::is_on(&self.home_rows_off, row.key())
    }

    pub fn set_row(&mut self, row: HomeRow, on: bool) {
        keys_off::switch(&mut self.home_rows_off, row.key(), on);
    }
}
