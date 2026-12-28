//! What a new file may have moved from, for a scan's chunk and the watcher's batch alike.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use rusqlite::Transaction;

use crate::database::queries::scan::MoveCandidates;
use tunebirch_core::entities::scan::{FileStamp, ScannedFile};
use tunebirch_core::error::AppError;
use tunebirch_core::utils::path_case::{case_folded, names_one_file};
use tunebirch_media::scan_pool::ScanPool;

/// The rows and kept-out files a new path may have moved from, by hash: those whose own path is
/// gone from disk or only respelled by a new path, one still there otherwise being a duplicate the
/// new file sits beside.
///
/// The stat runs with the writer transaction open: moving it ahead would change how a concurrent
/// delete races it.
pub(crate) fn resolve_move_candidates(
    tx: &Transaction<'_>,
    scanned_files: &[ScannedFile],
    existing_tracks: &HashMap<String, FileStamp>,
    pool: &ScanPool,
) -> Result<MoveCandidates, AppError> {
    let new_files: Vec<&ScannedFile> = scanned_files
        .iter()
        .filter(|f| !existing_tracks.contains_key(f.path.to_string_lossy().as_ref()))
        .collect();
    let new_path_hashes: Vec<&str> =
        new_files.iter().map(|f| f.metadata.file_hash.as_str()).collect();
    let candidates = MoveCandidates::read_on(tx, &new_path_hashes, &[])?;
    Ok(keep_gone(candidates, &new_files, pool))
}

/// The cue sheet images `images` may have moved from, kept as [`resolve_move_candidates`] keeps a
/// row.
pub(crate) fn image_move_candidates(
    tx: &Transaction<'_>,
    images: &[&ScannedFile],
    pool: &ScanPool,
) -> Result<MoveCandidates, AppError> {
    if images.is_empty() {
        return Ok(MoveCandidates::default());
    }
    let hashes: Vec<&str> = images.iter().map(|f| f.metadata.file_hash.as_str()).collect();
    let candidates = MoveCandidates::read_on(tx, &[], &hashes)?;
    Ok(keep_gone(candidates, images, pool))
}

fn keep_gone(
    candidates: MoveCandidates,
    new_files: &[&ScannedFile],
    pool: &ScanPool,
) -> MoveCandidates {
    let existing = batch_existing(candidates.old_paths(), pool);
    let new_paths: Vec<&Path> = new_files.iter().map(|f| f.path.as_path()).collect();
    keep_gone_from(candidates, existing, &new_paths)
}

/// Below this the rayon overhead outweighs the stats, so the small batches incremental rescans
/// make walk sequentially.
const STAT_PAR_THRESHOLD: usize = 32;

/// The subset of `paths` `exists()` answers for, a batch of [`STAT_PAR_THRESHOLD`] or more stat'ed
/// on the scan pool.
fn batch_existing(paths: Vec<String>, pool: &ScanPool) -> HashSet<String> {
    if paths.is_empty() {
        return HashSet::new();
    }
    if paths.len() < STAT_PAR_THRESHOLD {
        return paths.into_iter().filter(|p| Path::new(p).exists()).collect();
    }
    pool.install(|| {
        paths.par_iter().filter(|p| Path::new(p).exists()).cloned().collect::<HashSet<String>>()
    })
}

/// Keeps the candidates whose file is gone, `existing` holding the old paths `exists()` answered
/// for and `new_paths` the files the batch found new.
///
/// An old path counts as there only under its own spelling: a case-insensitive or normalizing
/// filesystem answers `exists()` for a spelling no entry carries, and a rename by case or
/// normalization alone is a move. Only the file name is asked, the folder root above it spelled as
/// the user added it, leaving a directory renamed by case alone to [`forget_respelled`].
pub(crate) fn keep_gone_from(
    mut candidates: MoveCandidates,
    existing: HashSet<String>,
    new_paths: &[&Path],
) -> MoveCandidates {
    let mut still_present = listed_as_spelled(existing);
    forget_respelled(&mut still_present, new_paths);
    candidates.retain_gone(&still_present);
    candidates
}

/// Keeps the paths their directory lists under exactly that name, reading each directory once. A
/// directory that can't be read keeps what `exists()` said.
fn listed_as_spelled(paths: HashSet<String>) -> HashSet<String> {
    let mut listings: HashMap<PathBuf, Option<HashSet<OsString>>> = HashMap::new();
    paths
        .into_iter()
        .filter(|path| {
            let path = Path::new(path);
            let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
                return true;
            };
            listings
                .entry(dir.to_path_buf())
                .or_insert_with(|| entry_names(dir))
                .as_ref()
                .is_none_or(|names| names.contains(name))
        })
        .collect()
}

fn entry_names(dir: &Path) -> Option<HashSet<OsString>> {
    let entries = std::fs::read_dir(dir).ok()?;
    Some(entries.flatten().map(|entry| entry.file_name()).collect())
}

/// Drops the old paths a new file only respells, naming the same file on a disk that ignores case,
/// so the new one can't be a copy sitting beside it.
fn forget_respelled(still_present: &mut HashSet<String>, new_paths: &[&Path]) {
    if still_present.is_empty() {
        return;
    }
    let spelling_by_fold: HashMap<String, Cow<'_, str>> = new_paths
        .iter()
        .map(|path| {
            let spelling = path.to_string_lossy();
            (case_folded(&spelling), spelling)
        })
        .collect();
    still_present.retain(|old_path| {
        let new_path = spelling_by_fold.get(&case_folded(old_path));
        new_path.is_none_or(|new_path| new_path == old_path || !names_one_file(old_path, new_path))
    });
}

#[cfg(test)]
#[path = "tests/ingest_moves_tests.rs"]
mod tests;
