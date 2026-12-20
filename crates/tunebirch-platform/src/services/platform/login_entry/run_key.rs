//! A value under the user's `Run` key, which Explorer starts at login unless its twin under
//! `StartupApproved\Run` marks it off. Task Manager and Settings ▸ Apps ▸ Startup switch an entry
//! through that twin alone, leaving the `Run` value in place.

use std::path::Path;

use tunebirch_core::error::{AppError, AppResult};
use tunebirch_core::utils::exe::is_dev_build;

use crate::services::platform::launch::StartMode;
use crate::services::platform::registry;

pub(super) const SUPPORTED: bool = true;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

/// The bit of the twin's first byte that is set while the entry is switched off. Undocumented:
/// `02` and `06` read on, and `01` (Settings) and `03`, each before a timestamp, off.
const SWITCHED_OFF: u8 = 1;

const VALUE_NAME: &str = tunebirch_core::brand::NAME;
const DEV_VALUE_NAME: &str = concat!(tunebirch_core::brand_name!(), " (development)");

#[expect(
    clippy::unnecessary_wraps,
    reason = "Every platform's entry answers to one signature, and the autostart file's read can fail."
)]
pub(super) fn read() -> AppResult<Option<StartMode>> {
    let name = value_name();
    let Some(command) = registry::read_user_string(RUN_KEY, name) else {
        return Ok(None);
    };
    let on = approved(registry::read_user_binary(APPROVED_KEY, name).as_deref());
    Ok(on.then(|| start_of(&command)))
}

/// Clears the twin too: a mark Task Manager or Settings left would keep the new entry off.
pub(super) fn enable(exe: &Path, start: StartMode) -> AppResult<()> {
    rewrite(exe, start)?;
    registry::delete_user_value(APPROVED_KEY, value_name())
        .map_err(|e| AppError::io("clear the login entry's startup mark", e))
}

pub(super) fn rewrite(exe: &Path, start: StartMode) -> AppResult<()> {
    let name = value_name();
    let command = command_for(exe, start);
    if registry::read_user_string(RUN_KEY, name).is_some_and(|current| current == command) {
        return Ok(());
    }
    registry::set_user_string(RUN_KEY, name, &command)
        .map_err(|e| AppError::io("write the login entry", e))
}

pub(super) fn disable() -> AppResult<()> {
    let name = value_name();
    registry::delete_user_value(RUN_KEY, name)
        .map_err(|e| AppError::io("delete the login entry", e))?;
    registry::delete_user_value(APPROVED_KEY, name)
        .map_err(|e| AppError::io("clear the login entry's startup mark", e))
}

fn value_name() -> &'static str {
    if is_dev_build() { DEV_VALUE_NAME } else { VALUE_NAME }
}

/// Quoted so a path with a space reads as one program.
fn command_for(exe: &Path, start: StartMode) -> String {
    start.command_line(format!("\"{}\"", exe.display()))
}

fn start_of(command: &str) -> StartMode {
    StartMode::from_args(command.split_whitespace())
}

/// An entry Explorer has no twin for was never switched, so it reads on.
fn approved(mark: Option<&[u8]>) -> bool {
    mark.and_then(<[u8]>::first).is_none_or(|&flags| flags & SWITCHED_OFF == 0)
}

#[cfg(test)]
#[path = "tests/run_key_tests.rs"]
mod tests;
