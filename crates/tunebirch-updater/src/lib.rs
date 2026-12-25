//! The in-app updater. Its trust boundary is the GitHub repo: `latest.json` and every artifact
//! are minisign-signed with the key in `assets/updater-pubkey.b64`, and a missing or invalid
//! signature fails closed.
//!
//! It can't name the library, its database or the settings: what a check records is its caller's.

pub mod asset_cache;
pub mod check;
pub mod event;
pub mod github;
pub mod install;
pub mod manifest;
mod minisign;
pub mod version;
