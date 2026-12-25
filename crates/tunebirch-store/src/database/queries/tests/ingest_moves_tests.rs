use std::collections::HashSet;
use std::path::PathBuf;

use super::listed_as_spelled;
use tunebirch_core::error::AppError;

/// A rename that changed only case leaves the old spelling resolving on a case-insensitive
/// filesystem, so its directory's own listing is what tells it from a file still there. Asked of
/// the listing directly, which a case-sensitive filesystem can answer too.
#[test]
fn only_a_spelling_its_directory_lists_is_still_on_disk() -> Result<(), AppError> {
    let tmp = tempfile::tempdir()?;
    std::fs::write(tmp.path().join("Song.flac"), b"audio")?;
    let as_listed = tmp.path().join("Song.flac").to_string_lossy().into_owned();
    let respelled = tmp.path().join("song.flac").to_string_lossy().into_owned();

    let kept = listed_as_spelled([as_listed.clone(), respelled].into_iter().collect());

    assert_eq!(kept, HashSet::from([as_listed]));
    Ok(())
}

/// A directory that can't be read says nothing about its entries, so what `exists()` said stands.
#[test]
fn a_path_whose_directory_cannot_be_listed_is_kept() {
    let unlisted = PathBuf::from("no-such-directory").join("song.flac");
    let unlisted = unlisted.to_string_lossy().into_owned();

    let kept = listed_as_spelled(HashSet::from([unlisted.clone()]));

    assert_eq!(kept, HashSet::from([unlisted]));
}
