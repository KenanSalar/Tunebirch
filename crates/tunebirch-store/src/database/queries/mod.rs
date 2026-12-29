pub mod album;
pub mod artist;
pub mod artwork;
pub mod duplicate_dismissals;
pub mod entity_keyset;
pub mod entity_labels;
pub mod excluded_files;
#[doc(hidden)]
pub mod fixtures;
pub mod folder;
pub mod genre;
pub mod home_pins;
pub mod ingest;
pub(crate) mod ingest_moves;
pub mod loudness;
pub mod lyrics_nudge;
pub mod outside;
pub mod playlist;
pub(crate) mod playlist_carry;
pub mod playlist_convert;
pub mod playlist_delete;
pub mod playlist_restore;
pub mod radio;
pub mod radio_removal;
pub mod scan;
pub mod search;
pub mod search_name;
pub mod smart_playlist;
pub mod stats;
pub mod track;

// Only types are part of the public contract. Functions are reached via their
// containing submodule (e.g. `queries::track::set_rating`) so the call
// site documents which area of the schema it touches and renames stay local.
pub use ingest::IngestResult;
pub use scan::ResolvedIds;
