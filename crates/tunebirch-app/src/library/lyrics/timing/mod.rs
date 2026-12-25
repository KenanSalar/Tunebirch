//! The timing editor's draft against the track it is for: opened on the lyrics as they are on disk,
//! picked up again only while those are unchanged, and saved back where they were read.

mod save;

use super::nudge::{self, KeptNudge};
use super::{LocalText, LyricsKey, ensure_enabled, local_text};
use crate::state::AppState;
use tunebirch_core::entities::track::TrackSummary;
use tunebirch_core::error::AppError;
use tunebirch_lyrics::draft::Draft;
use tunebirch_lyrics::sheet;
use tunebirch_lyrics::text_print::TextPrint;

pub use save::DraftSave;

pub struct OpenDraft {
    pub draft: Draft,
    /// The text on disk when the draft opened, which a save and a resume expect to find unchanged.
    on_disk: TextPrint,
    /// The track's kept nudge as read at open, which a resume expects to find unchanged.
    kept: Option<KeptNudge>,
    /// Whether `kept` is baked into the draft, for a save to forget.
    baked: bool,
}

impl OpenDraft {
    /// Opens on the track's lyrics as written, as [`Self::opened_on`] opens. Refused with lyrics
    /// off, and for a cue sheet's track, which owns no file.
    pub async fn open(state: &AppState, track: &TrackSummary) -> Result<Self, AppError> {
        ensure_enabled(state)?;
        if track.is_sheet_track() {
            return Err(AppError::validation_msg("A cue sheet's track has no lyrics of its own"));
        }
        let (local, kept) =
            tokio::join!(local_text(state, LyricsKey::from(track)), nudge::kept(state, track.id));
        let Some(local) = local? else {
            return Err(AppError::io_other("No lyrics are on disk to time"));
        };
        Self::opened_on(local, kept)
    }

    /// Opens on `local`, `kept` baked into its times where it was set on this sheet. Refused where
    /// [`sheet::shifted`] or [`Draft::new`] refuses.
    fn opened_on(local: LocalText, kept: Option<KeptNudge>) -> Result<Self, AppError> {
        let source = local.home.source();
        let on_disk = TextPrint::of(&local.text);
        let baked_nudge = kept.filter(|kept| {
            sheet::parse(&local.text, source).is_some_and(|sheet| kept.set_on(&sheet))
        });
        let text = match baked_nudge {
            Some(kept) => sheet::shifted(&local.text, kept.nudge)?,
            None => local.text,
        };
        let draft = Draft::new(text, source)?;
        Ok(Self { draft, on_disk, kept, baked: baked_nudge.is_some() })
    }

    /// Whether the draft can pick up again for the track it was kept for: neither the lyrics on
    /// disk nor the kept nudge moved since it opened.
    pub async fn matches_disk(
        &self,
        state: &AppState,
        track: &TrackSummary,
    ) -> Result<bool, AppError> {
        ensure_enabled(state)?;
        let (local, kept) =
            tokio::join!(local_text(state, LyricsKey::from(track)), nudge::kept(state, track.id));
        let file_unchanged = local?.is_some_and(|local| TextPrint::of(&local.text) == self.on_disk);
        Ok(file_unchanged && kept == self.kept)
    }

    /// What a save writes, taken so the draft can stay open while it lands.
    pub fn to_save(&self) -> DraftSave {
        let text = self.draft.text().to_owned();
        DraftSave { text, on_disk: self.on_disk, baked: self.baked }
    }
}

#[cfg(test)]
#[path = "tests/mod_tests.rs"]
mod tests;
