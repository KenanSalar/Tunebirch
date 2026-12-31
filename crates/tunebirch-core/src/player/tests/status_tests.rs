use super::*;
use crate::error::AppError;

fn json_err(e: serde_json::Error) -> AppError {
    AppError::validation("json error", e)
}

#[test]
fn playback_status_as_str_all_variants() {
    assert_eq!(PlaybackStatus::Stopped.as_str(), "stopped");
    assert_eq!(PlaybackStatus::Playing.as_str(), "playing");
    assert_eq!(PlaybackStatus::Paused.as_str(), "paused");
    assert_eq!(PlaybackStatus::Loading.as_str(), "loading");
}

#[test]
fn playback_status_equality() {
    assert_eq!(PlaybackStatus::Playing, PlaybackStatus::Playing);
    assert_ne!(PlaybackStatus::Playing, PlaybackStatus::Paused);
    assert_ne!(PlaybackStatus::Stopped, PlaybackStatus::Loading);
}

/// Both enums reach Slint the same way, as whatever `as_str` returns, so each takes the
/// same case. `crates/tunebirch/tests/view_model_strings.rs` holds the other half: that the sheet
/// compares against these strings and not some others.
#[test]
fn repeat_mode_as_str_all_variants() {
    assert_eq!(RepeatMode::Off.as_str(), "off");
    assert_eq!(RepeatMode::All.as_str(), "all");
    assert_eq!(RepeatMode::One.as_str(), "one");
}

/// Every saved settings.json names the mode by these tokens, so renaming one stops each file
/// reading back. A trip through serde and back can't see that, both halves renaming together.
#[test]
fn repeat_mode_is_read_and_written_by_its_settings_json_token() -> Result<(), AppError> {
    let rows = [(RepeatMode::Off, "off"), (RepeatMode::All, "all"), (RepeatMode::One, "one")];
    for (mode, token) in rows {
        let written = serde_json::to_value(mode).map_err(json_err)?;
        let read: RepeatMode =
            serde_json::from_value(serde_json::json!(token)).map_err(json_err)?;

        assert_eq!(
            (written, read),
            (serde_json::json!(token), mode),
            "(written, read) for {token}"
        );
    }
    Ok(())
}

/// Saved beside [`RepeatMode`]'s and as costly to rename.
#[test]
fn shuffle_mode_is_read_and_written_by_its_settings_json_token() -> Result<(), AppError> {
    let rows = [
        (ShuffleMode::AnyOrder, "any_order"),
        (ShuffleMode::SpreadArtists, "spread_artists"),
        (ShuffleMode::Albums, "albums"),
    ];
    for (mode, token) in rows {
        let written = serde_json::to_value(mode).map_err(json_err)?;
        let read: ShuffleMode =
            serde_json::from_value(serde_json::json!(token)).map_err(json_err)?;

        assert_eq!(
            (written, read),
            (serde_json::json!(token), mode),
            "(written, read) for {token}"
        );
    }
    Ok(())
}
