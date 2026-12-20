use std::path::Path;

use tunebirch_core::error::{AppError, AppResult};
use tunebirch_core::utils::atomic_file;
use tunebirch_testkit::with_env_set;

use super::{disable, enable, entry_path, is_disabled, own_start, read};
use crate::services::platform::desktop_entry;
use crate::services::platform::launch::StartMode;
use crate::services::platform::login_entry::refresh;

const CONFIG_HOME: &str = "XDG_CONFIG_HOME";
const EXE: &str = "/opt/Tunebirch/Tunebirch";

/// Runs `body` against a scratch config folder, so no test reads or writes the real autostart one.
fn in_scratch_config(body: impl FnOnce() -> AppResult<()>) -> AppResult<()> {
    let dir = tempfile::tempdir()?;
    let config_home = dir
        .path()
        .to_str()
        .ok_or_else(|| AppError::io_other("the temp directory's path isn't UTF-8"))?;
    with_env_set(&[CONFIG_HOME], &[(CONFIG_HOME, config_home)], body)
}

#[test]
fn an_unmarked_entry_is_ours_only_when_its_exec_carries_the_flag() {
    let hidden = Some(StartMode::Hidden);
    for (case, entry, own) in [
        ("our entry", "[Desktop Entry]\nExec=/opt/Tunebirch --hidden\n", hidden),
        ("a quoted path", "[Desktop Entry]\nExec=\"/home/A B/Tunebirch\" --hidden\n", hidden),
        ("spaced =", "[Desktop Entry]\nExec = /opt/Tunebirch --hidden\n", hidden),
        ("a copied launcher", "[Desktop Entry]\nExec=tunebirch %F\n", None),
        (
            "the flag in another group",
            "[Desktop Entry]\nExec=tunebirch %F\n[Desktop Action Tray]\nExec=tunebirch --hidden\n",
            None,
        ),
    ] {
        assert_eq!(own_start(entry), own, "{case}");
    }
}

#[test]
fn only_hidden_true_in_the_main_group_switches_an_entry_off() {
    for (case, entry, off) in [
        ("no mark", "[Desktop Entry]\nExec=tunebirch --hidden\n", false),
        ("Hidden=true", "[Desktop Entry]\nHidden=true\n", true),
        ("spaced =", "[Desktop Entry]\nHidden = true\n", true),
        ("Hidden=false", "[Desktop Entry]\nHidden=false\n", false),
        ("GNOME's key", "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n", false),
        ("another group's", "[Desktop Entry]\n[Desktop Action Tray]\nHidden=true\n", false),
    ] {
        assert_eq!(is_disabled(entry), off, "{case}");
    }
}

#[test]
fn a_missing_entry_reads_off() -> AppResult<()> {
    in_scratch_config(|| {
        assert_eq!(read()?, None, "an install that never switched it on has no entry");
        Ok(())
    })
}

/// The render and the read live in two files, and a quoted path is where they would part.
#[test]
fn what_enable_writes_reads_back_on() -> AppResult<()> {
    in_scratch_config(|| {
        enable(Path::new("/home/User Name/Applications/Tunebirch.AppImage"), StartMode::Hidden)?;

        assert_eq!(read()?, Some(StartMode::Hidden), "the entry just written reads otherwise");
        Ok(())
    })
}

#[test]
fn disabling_deletes_the_entry() -> AppResult<()> {
    in_scratch_config(|| {
        enable(Path::new(EXE), StartMode::Hidden)?;

        disable()?;

        assert!(!entry_path()?.try_exists()?, "the session would still start the entry");
        Ok(())
    })
}

#[test]
fn disabling_with_no_entry_succeeds() -> AppResult<()> {
    in_scratch_config(disable)
}

#[test]
fn refresh_leaves_a_launcher_the_desktop_copied_in_as_it_is() -> AppResult<()> {
    in_scratch_config(|| {
        let path = entry_path()?;
        let copied = desktop_entry::for_launcher(Path::new(EXE));
        atomic_file::write_text_sync(&path, &copied)?;

        refresh()?;

        assert_eq!(
            std::fs::read_to_string(&path)?,
            copied,
            "boot turned the user's own autostart copy into a hidden start"
        );
        Ok(())
    })
}
