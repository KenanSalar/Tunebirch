//! Whether two spellings of a path name one file.

/// Whether two spellings of a path differing only in case name one file, by each platform's
/// default: a case-sensitive APFS volume, or a vfat mount on Linux, answers wrongly.
pub const DISK_IGNORES_CASE: bool = cfg!(any(target_os = "windows", target_os = "macos"));

/// `path` as a disk that ignores case compares it, so every check for a respelled path agrees.
pub fn case_folded(path: &str) -> String {
    path.to_lowercase()
}

/// Whether `respelled`, folding alike with `path`, names the same file. Asked of the disk, by
/// device and inode, so a FAT or exFAT mount answers rightly where [`DISK_IGNORES_CASE`] can't, and
/// two files differing only in case stay two. **Blocking**: a `stat` of each.
#[cfg(unix)]
pub fn names_one_file(path: &str, respelled: &str) -> bool {
    use std::os::unix::fs::MetadataExt;

    let identity =
        |path: &str| std::fs::symlink_metadata(path).map(|meta| (meta.dev(), meta.ino()));
    matches!((identity(path), identity(respelled)), (Ok(a), Ok(b)) if a == b)
}

/// The platform's default, [`DISK_IGNORES_CASE`], with no inode to ask.
#[cfg(not(unix))]
pub fn names_one_file(_: &str, _: &str) -> bool {
    DISK_IGNORES_CASE
}
