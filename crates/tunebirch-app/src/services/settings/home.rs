//! The flag struct behind Settings ▸ Library ▸ Home.

use serde::{Deserialize, Serialize};

/// Off by default, the page being one more sidebar entry that nobody updating asked for. Read live
/// through the shadow it seeds on [`crate::state::AppState`] at boot.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeFlags {
    pub home_enabled: bool,
}
