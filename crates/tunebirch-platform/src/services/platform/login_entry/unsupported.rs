//! No login entry: the switch is hidden, so only boot's refresh reads here, finding nothing on.

use std::path::Path;

use tunebirch_core::error::{AppError, AppResult};

use crate::services::platform::launch::StartMode;

pub(super) const SUPPORTED: bool = false;

#[expect(clippy::unnecessary_wraps, reason = "Every platform's entry answers to one signature.")]
pub(super) fn read() -> AppResult<Option<StartMode>> {
    Ok(None)
}

pub(super) fn enable(_: &Path, _: StartMode) -> AppResult<()> {
    Err(AppError::io_other("there is no login entry on this platform"))
}

#[expect(clippy::unnecessary_wraps, reason = "Every platform's entry answers to one signature.")]
pub(super) fn rewrite(_: &Path, _: StartMode) -> AppResult<()> {
    Ok(())
}

#[expect(clippy::unnecessary_wraps, reason = "Every platform's entry answers to one signature.")]
pub(super) fn disable() -> AppResult<()> {
    Ok(())
}
