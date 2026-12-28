//! The shortcuts' setter.

use crate::services;
use tunebirch_core::config::Paths;
use tunebirch_core::error::AppError;
use tunebirch_core::shortcuts::keymap::Changes;

/// Every changed action at once, the map being one key of `settings.json`.
pub fn set_shortcuts(paths: &Paths, changes: &Changes) -> Result<(), AppError> {
    services::settings::mutate_settings(paths, |settings| settings.shortcuts.write(changes))
}

#[cfg(test)]
#[path = "tests/shortcuts_tests.rs"]
mod tests;
