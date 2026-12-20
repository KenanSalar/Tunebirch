//! A `.desktop` file in the user's autostart folder, which the session starts at login unless a
//! disable mark inside it says otherwise.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use tunebirch_core::error::{AppError, AppResult};
use tunebirch_core::utils::atomic_file;
use tunebirch_core::utils::exe::is_dev_build;

use crate::services::platform::desktop_entry::{self, LOGIN_MARK};
use crate::services::platform::launch::StartMode;

pub(super) const SUPPORTED: bool = true;

/// `uninstall-linux.sh` spells it again.
const FILE_NAME: &str = concat!(tunebirch_core::brand_app_id!(), ".desktop");
const DEV_FILE_NAME: &str = concat!(tunebirch_core::brand_app_id!(), ".Devel.desktop");

pub(super) fn read() -> AppResult<Option<StartMode>> {
    let Some(entry) = read_entry(&entry_path()?)? else {
        return Ok(None);
    };
    if is_disabled(&entry) {
        return Ok(None);
    }
    Ok(own_start(&entry))
}

/// The whole entry is written, which drops a disable mark along with the rest.
pub(super) fn enable(exe: &Path, start: StartMode) -> AppResult<()> {
    rewrite(exe, start)
}

pub(super) fn rewrite(exe: &Path, start: StartMode) -> AppResult<()> {
    let entry = desktop_entry::for_login(exe, start);
    atomic_file::write_if_changed(&entry_path()?, entry.as_bytes())?;
    Ok(())
}

/// Only Tunebirch's own: a launcher the desktop copied in reads off and is the user's to remove.
pub(super) fn disable() -> AppResult<()> {
    let path = entry_path()?;
    let Some(entry) = read_entry(&path)? else {
        return Ok(());
    };
    if own_start(&entry).is_none() {
        return Ok(());
    }
    match std::fs::remove_file(&path) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(AppError::io(format!("remove {}", path.display()), e))
        }
        _ => Ok(()),
    }
}

fn entry_path() -> AppResult<PathBuf> {
    let config = dirs::config_dir().ok_or_else(|| {
        AppError::io_other("could not resolve $XDG_CONFIG_HOME for the login entry")
    })?;
    let name = if is_dev_build() { DEV_FILE_NAME } else { FILE_NAME };
    Ok(config.join("autostart").join(name))
}

fn read_entry(path: &Path) -> AppResult<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(entry) => Ok(Some(entry)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(AppError::io(format!("read {}", path.display()), e)),
    }
}

/// How Tunebirch's own entry starts it, `None` for a launcher the desktop copied in under the same
/// name. An unmarked entry that starts hidden is ours too: that copy never carries the flag.
fn own_start(entry: &str) -> Option<StartMode> {
    let start = exec_start(entry);
    let marked = main_group(entry).any(|pair| pair == (LOGIN_MARK, "true"));
    (marked || start == StartMode::Hidden).then_some(start)
}

fn exec_start(entry: &str) -> StartMode {
    let exec = main_group(entry).find_map(|(key, value)| (key == "Exec").then_some(value));
    StartMode::from_args(exec.unwrap_or_default().split_whitespace())
}

/// `Hidden=true`, the autostart spec's off. Not `X-GNOME-Autostart-enabled=false`: systemd's
/// autostart generator ignores it, so the entry would still start at login while reading off.
fn is_disabled(entry: &str) -> bool {
    main_group(entry).any(|pair| pair == ("Hidden", "true"))
}

/// The keys of `[Desktop Entry]`, the one group the session reads them in.
fn main_group(entry: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut in_main_group = false;
    entry.lines().map(str::trim).filter_map(move |line| {
        if line.starts_with('[') {
            in_main_group = line == "[Desktop Entry]";
            return None;
        }
        let (key, value) = line.split_once('=')?;
        in_main_group.then(|| (key.trim(), value.trim()))
    })
}

#[cfg(test)]
#[path = "tests/xdg_tests.rs"]
mod tests;
