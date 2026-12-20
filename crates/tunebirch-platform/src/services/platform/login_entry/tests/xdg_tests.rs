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
fn a_marked_entry_is_ours_in_whichever_mode_its_exec_names() {
    let shown = Some(StartMode::Shown);
    let hidden = Some(StartMode::Hidden);
    for (case, entry, own) in [
        ("window open", "[Desktop Entry]\nExec=/opt/Tunebirch\nX-Tunebirch-Login=true\n", shown),
        (
            "in the tray",
            "[Desktop Entry]\nExec=/opt/Tunebirch --hidden\nX-Tunebirch-Login=true\n",
            hidden,
        ),
        ("spaced =", "[Desktop Entry]\nExec=/opt/Tunebirch\nX-Tunebirch-Login = true\n", shown),
        ("marked false", "[Desktop Entry]\nExec=tunebirch %F\nX-Tunebirch-Login=false\n", None),
        (
            "the mark in another group",
            "[Desktop Entry]\nExec=tunebirch %F\n[Desktop Action Tray]\nX-Tunebirch-Login=true\n",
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

/// The render and the read live in two files, and a quoted path or the mark is where they part.
#[test]
fn what_enable_writes_reads_back_in_its_mode() -> AppResult<()> {
    for start in [StartMode::Hidden, StartMode::Shown] {
        in_scratch_config(|| {
            enable(Path::new("/home/User Name/Applications/Tunebirch.AppImage"), start)?;

            assert_eq!(read()?, Some(start), "the picker shows another chip than the one picked");
            Ok(())
        })?;
    }
    Ok(())
}

/// Boot's refresh rewrites an entry that reads on, which would undo a switch-off made in the
/// desktop's autostart settings.
#[test]
fn a_switched_off_entry_reads_off_in_either_mode() -> AppResult<()> {
    for (case, entry) in [
        ("in the tray", "[Desktop Entry]\nExec=/opt/Tunebirch --hidden\nHidden=true\n"),
        (
            "window open",
            "[Desktop Entry]\nExec=/opt/Tunebirch\nX-Tunebirch-Login=true\nHidden=true\n",
        ),
    ] {
        in_scratch_config(|| {
            atomic_file::write_text_sync(&entry_path()?, entry)?;

            assert_eq!(read()?, None, "{case}");
            Ok(())
        })?;
    }
    Ok(())
}

/// Window Open's entry carries the mark and no flag, so an Off keyed on the flag can't remove it.
#[test]
fn disabling_deletes_our_entry_in_either_mode() -> AppResult<()> {
    for start in [StartMode::Hidden, StartMode::Shown] {
        in_scratch_config(|| {
            enable(Path::new(EXE), start)?;

            disable()?;

            assert!(!entry_path()?.try_exists()?, "{start:?}: the session would still start it");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn disabling_with_no_entry_succeeds() -> AppResult<()> {
    in_scratch_config(disable)
}

/// The desktop's copy reads Off, and clicking the already selected Off chip still emits.
#[test]
fn disabling_leaves_a_launcher_the_desktop_copied_in_as_it_is() -> AppResult<()> {
    in_scratch_config(|| {
        let path = entry_path()?;
        let copied = desktop_entry::for_launcher(Path::new(EXE));
        atomic_file::write_text_sync(&path, &copied)?;

        disable()?;

        assert_eq!(
            std::fs::read_to_string(&path)?,
            copied,
            "Off deleted the user's own autostart copy of the launcher"
        );
        Ok(())
    })
}

/// `EXE` isn't the running binary, so the refresh rewrites the entry, and a rewrite in another
/// mode would flip the user's pick at every launch.
#[test]
fn refresh_keeps_the_mode_it_reads() -> AppResult<()> {
    for start in [StartMode::Hidden, StartMode::Shown] {
        in_scratch_config(|| {
            let entry = desktop_entry::for_login(Path::new(EXE), start);
            atomic_file::write_text_sync(&entry_path()?, &entry)?;

            refresh()?;

            assert_eq!(read()?, Some(start), "boot repointed the entry in another mode");
            Ok(())
        })?;
    }
    Ok(())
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
