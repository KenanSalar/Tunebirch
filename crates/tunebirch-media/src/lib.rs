//! Music files as they sit on disk: the walk and the watcher that find them, the reader and the
//! writer of their tags, and the cue sheets beside or inside them.
//!
//! Below the database, which it can't name: what the library holds comes in as plain data, and what
//! was read goes back the same way for `tunebirch-store` to write.

pub mod cover_embed;
pub mod cue;
#[doc(hidden)]
pub mod fixtures;
pub mod iff_repair;
pub mod metadata;
pub mod rating_tags;
pub mod role_tags;
pub mod scan_pool;
pub mod scanner;
pub mod tag_writer;
pub mod watcher;
