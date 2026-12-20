//! The entry that starts Tunebirch at login, and how its window opens. The entry is the setting:
//! nothing in `settings.json` mirrors it, so an entry another tool switched off reads off here too.
//!
//! A development build keeps an entry of its own, as it keeps a data folder of its own, so its
//! Start at Login can't take over the installed app's.

cfg_select! {
    target_os = "linux" => {
        mod xdg;
        use self::xdg as os;
    }
    target_os = "windows" => {
        mod run_key;
        use self::run_key as os;
    }
    _ => {
        mod unsupported;
        use self::unsupported as os;
    }
}

use tunebirch_core::error::AppResult;

use super::install_kind::install_target;
use super::launch::StartMode;

/// Whether this platform has a login entry at all, for a control to hide by.
pub const SUPPORTED: bool = os::SUPPORTED;

/// How Tunebirch's own entry starts it, `None` while there is none or something switched it off.
pub fn read() -> AppResult<Option<StartMode>> {
    os::read()
}

/// Writes the entry to start the running binary as `start`, clearing whatever switched it off.
pub fn enable(start: StartMode) -> AppResult<()> {
    os::enable(&install_target()?, start)
}

/// Deletes Tunebirch's own entry, one already absent counting as deleted.
pub fn disable() -> AppResult<()> {
    os::disable()
}

/// Points an entry that is on at the running binary, so a moved `AppImage` or install folder keeps
/// starting at login. One switched off is left as it is.
pub fn refresh() -> AppResult<()> {
    let Some(start) = os::read()? else {
        return Ok(());
    };
    os::rewrite(&install_target()?, start)
}
