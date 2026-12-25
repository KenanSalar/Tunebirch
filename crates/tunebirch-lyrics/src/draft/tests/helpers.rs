//! The draft these suites edit, opened on a sheet as a tag holds it, and read back as a save
//! writes it.

use super::super::Draft;
use tunebirch_core::entities::lyrics::LyricsSource;
use tunebirch_core::error::AppError;

pub(crate) fn draft(text: &str) -> Result<Draft, AppError> {
    Draft::new(text.to_owned(), LyricsSource::Tag)
}

/// The text a save of `draft` writes.
pub(crate) fn saved(draft: &Draft) -> String {
    draft.text().to_owned()
}

/// A TTML sheet holding `lines`, its namespaces bound as Apple binds them.
pub(crate) fn document(lines: &str) -> String {
    format!(
        r#"<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata"><body><div>{lines}</div></body></tt>"#
    )
}
