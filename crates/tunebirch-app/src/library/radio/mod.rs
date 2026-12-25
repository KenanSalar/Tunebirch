//! Radio library API, and the only door the UI has onto stations.
//!
//! The stored table and the radio-browser.info directory answer through one module, so a callback
//! never learns which did and the off switch has one place to guard
//! (`docs/adr/0015-radio-ships-off-guarded-at-the-facade.md`). The door is the module rather than
//! this file: every submodule is re-exported here, and what stays is what all of them need.
//!
//! Off means no traffic: every fetch here and the stream itself take the client Radio's switch
//! hands out, through [`directory_client`] and [`stream_client`].
//!
//! Writes here don't bump `library_changed`: none of its subscribers shows a station.

mod authoring;
mod directory;
mod logos;
mod playback;
mod removal;

pub use authoring::{add_custom_station, set_station_overrides, update_custom_station};
pub use directory::{facets, search, station_details, vote};
pub use logos::{
    AnswerSeed, LogoAnswer, SiteOrigin, artwork_is_present, classify_logo_answer,
    discover_site_logo, fetch_logo, heal_seed_urls, heal_station_logo, logo_answers,
    prune_logo_answers, record_logo_outcome, set_artwork, site_origin,
};
pub use playback::{
    mark_played, play_directory_station, play_station, record_probed_codec, set_directory_favorite,
    station_to_restore,
};
pub use removal::{
    RemovedStations, delete_if_unlisted, remove_stations, remove_stations_for_good,
    restore_stations,
};

// `library::radio_files` composes these with its own write, argued at each definition.
pub(super) use authoring::{resolve_station_name, validated_overrides};

use crate::state::{AppState, PlaybackContext};
use tunebirch_core::entities::radio;
use tunebirch_core::error::AppError;
use tunebirch_core::utils::online_switch::Radio;
use tunebirch_net::services::net::switched_client::SwitchedClient;
use tunebirch_store::database::{DbPool, queries};

/// How far back the recently-played station list reaches. It is a way back to what you were just
/// listening to rather than a record, so it is sized to a session or two of tuning around.
pub const RECENT_STATIONS_LIMIT: i64 = 50;

/// A refusal when the user has switched Radio off, for a door with work of its own ahead of the
/// client: a play then counts nothing, and a restart seats no station. The getters below stay open,
/// hiding a feature not being deleting what the user kept.
fn ensure_enabled(state: &AppState) -> Result<(), AppError> {
    state.radio_enabled.flag().get().ok_or_else(switched_off)
}

/// The client every directory call takes, and the logo download too, the switch being about traffic
/// rather than about who answers.
fn directory_client(state: &AppState) -> Result<SwitchedClient<Radio>, AppError> {
    SwitchedClient::when_on(&state.radio_enabled, &state.http_client_cell())
        .ok_or_else(switched_off)
}

/// [`directory_client`] for the stream, which a transport command opens with only its context.
pub(super) fn stream_client(ctx: &PlaybackContext) -> Result<SwitchedClient<Radio>, AppError> {
    SwitchedClient::when_on(&ctx.radio_enabled, &ctx.http).ok_or_else(switched_off)
}

fn switched_off() -> AppError {
    AppError::settings_msg("Radio is switched off")
}

/// Every favorited station, naturally name-ordered.
pub async fn get_favorites(db: &DbPool) -> Result<Vec<radio::RadioStation>, AppError> {
    queries::radio::get_favorite_stations(db).await
}

/// The stations played most recently, newest first.
pub async fn get_recent(db: &DbPool) -> Result<Vec<radio::RadioStation>, AppError> {
    queries::radio::get_recent_stations(db, RECENT_STATIONS_LIMIT).await
}

/// One station, or `AppError::NotFound` if it is gone.
pub async fn get_station(db: &DbPool, id: i64) -> Result<radio::RadioStation, AppError> {
    queries::radio::get_station_by_id(db, id).await
}

/// Persist a station, updating the row the directory already knows, and answer its id. Keeps
/// everything the user did with it.
pub async fn save_station(db: &DbPool, station: &radio::NewRadioStation) -> Result<i64, AppError> {
    queries::radio::save_station(db, station).await
}

pub async fn set_favorite(db: &DbPool, id: i64, favorite: bool) -> Result<(), AppError> {
    queries::radio::set_favorite(db, id, favorite).await
}

#[cfg(test)]
#[path = "../tests/radio_tests.rs"]
mod tests;
