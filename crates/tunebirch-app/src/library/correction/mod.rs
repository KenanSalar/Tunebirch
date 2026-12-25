//! Headphone correction's library API, and the only door onto `AutoEq`.
//!
//! Every fetch takes the client the online switch hands out ([`autoeq_client`]). An import, read by
//! `library::parametric`, works with the switch off.

mod apply;
mod list;

pub use apply::{apply, apply_from_list};
pub use list::{CachedList, ListAnswer, ListCheck, cached_list, recheck_list};

use std::sync::Arc;

use crate::library;
use crate::state::AppState;
use tunebirch_core::entities::correction::Correction;
use tunebirch_core::entities::device_map::DeviceMap;
use tunebirch_core::error::AppError;
use tunebirch_core::utils::online_switch::AutoEq;
use tunebirch_net::services::net::switched_client::SwitchedClient;

/// The correction set for `device` as last written, `None` naming System default.
pub fn correction_for(state: &AppState, device: Option<&str>) -> Option<Correction> {
    state.corrections.picked().for_device(device).cloned()
}

/// Hands back what it took, so an undo restores exactly that.
pub fn clear(state: &AppState, device: Option<&str>) -> Option<Correction> {
    commit(state, |corrections| corrections.remove(device))
}

/// Puts back a correction [`clear`] took.
pub fn restore(state: &AppState, device: Option<String>, correction: Correction) {
    commit(state, |corrections| corrections.insert(device, correction));
}

/// The client every `AutoEq` fetch takes, or the refusal while finding corrections online is off.
fn autoeq_client(state: &AppState) -> Result<SwitchedClient<AutoEq>, AppError> {
    SwitchedClient::when_on(&state.correction_online, &state.http_client_cell())
        .ok_or_else(|| AppError::settings_msg("Finding corrections online is switched off"))
}

/// Every write to the map: the shadow here, then the engine and the file handed the map as it
/// stands, so they take writes in the order the shadow did.
fn commit<R>(state: &AppState, edit: impl FnOnce(&mut DeviceMap<Correction>) -> R) -> R {
    let edited = edit(&mut state.corrections.picked());
    let ctx = state.playback_ctx();
    let shadow = Arc::clone(&state.corrections);
    state.persist_blocking("persist corrections", move |paths| {
        shadow.apply_latest(DeviceMap::clone, |corrections| {
            library::playback::player_set_corrections(&ctx, corrections.clone());
            library::settings::set_corrections(paths, corrections)
        })
    });
    edited
}
