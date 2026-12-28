//! The flag struct behind Settings ▸ Library ▸ Home.

use serde::{Deserialize, Serialize};

/// Home ships on, updated installs included: it reads only the library's own database, and a page
/// behind a switch nobody has heard of goes unfound. Read live through the shadow it seeds on
/// [`crate::state::AppState`] at boot.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeFlags {
    pub home_enabled: bool,
}

impl Default for HomeFlags {
    fn default() -> Self {
        Self { home_enabled: true }
    }
}
