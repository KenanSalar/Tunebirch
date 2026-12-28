//! The vocabulary the other crates are written against: errors, paths, boundary DTOs, what the
//! player publishes, shortcuts, themes and the primitives any layer may name. It names no other
//! member, and `error.rs` no `crate::` path.

pub mod brand;
pub mod config;
pub mod entities;
pub mod error;
pub mod player;
pub mod shortcuts;
pub mod themes;
pub mod utils;
