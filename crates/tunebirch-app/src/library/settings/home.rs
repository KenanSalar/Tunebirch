//! The Home page's switch.

use crate::services;
use tunebirch_core::config::Paths;
use tunebirch_core::error::AppError;

pub fn set_home_enabled(paths: &Paths, enabled: bool) -> Result<(), AppError> {
    services::settings::mutate_settings(paths, move |settings| {
        settings.home.home_enabled = enabled;
    })
}
