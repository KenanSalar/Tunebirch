//! The Home page's switch, and one per row.

use crate::services;
use tunebirch_core::config::Paths;
use tunebirch_core::entities::home::HomeRow;
use tunebirch_core::error::AppError;

pub fn set_home_enabled(paths: &Paths, enabled: bool) -> Result<(), AppError> {
    services::settings::mutate_settings(paths, move |settings| {
        settings.home.home_enabled = enabled;
    })
}

pub fn set_home_row(paths: &Paths, row: HomeRow, on: bool) -> Result<(), AppError> {
    services::settings::mutate_settings(paths, move |settings| {
        settings.home.set_row(row, on);
    })
}
