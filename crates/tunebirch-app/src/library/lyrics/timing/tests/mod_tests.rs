//! What a kept nudge does to the draft opened over it. Baked in twice, or into a sheet it wasn't set
//! on, it moves every line of the user's file.

use super::*;
use crate::library::lyrics::{SheetPrint, TextHome};
use tunebirch_core::entities::lyrics::{LyricsSource, Nudge};

/// The nudge `millis` kept for `text` as the panel parsed it.
fn kept_on(text: &str, millis: i64) -> Result<KeptNudge, AppError> {
    let sheet = sheet::parse(text, LyricsSource::Tag)
        .ok_or_else(|| AppError::validation_msg("the fixture must parse"))?;
    Ok(KeptNudge { print: SheetPrint::of(&sheet), nudge: Nudge::try_from(millis)? })
}

fn opened_under(text: &str, kept: KeptNudge) -> Result<OpenDraft, AppError> {
    OpenDraft::opened_on(LocalText { text: text.to_owned(), home: TextHome::Tag }, Some(kept))
}

const TEN_TWELVE: &str = "[00:10.00]a\n[00:12.00]b";

#[test]
fn a_kept_nudge_is_baked_into_the_draft_it_opens() -> Result<(), AppError> {
    let opened = opened_under(TEN_TWELVE, kept_on(TEN_TWELVE, 500)?)?;

    assert_eq!(opened.to_save().text, "[00:09.50]a\n[00:11.50]b");
    Ok(())
}

/// Written into the file, a nudge still kept would move the saved sheet a second time.
#[test]
fn a_save_forgets_the_nudge_it_baked_in() -> Result<(), AppError> {
    let opened = opened_under(TEN_TWELVE, kept_on(TEN_TWELVE, 500)?)?;

    assert!(opened.to_save().baked);
    Ok(())
}

#[test]
fn a_nudge_kept_for_another_sheet_is_left_out() -> Result<(), AppError> {
    let opened = opened_under(TEN_TWELVE, kept_on("[00:10.00]a\n[00:13.00]b", 500)?)?;

    assert_eq!(opened.to_save().text, TEN_TWELVE);
    Ok(())
}
