//! The library's `SQLite` database: its schema, its queries and every write.
//!
//! Above `tunebirch-media`, which reads the files a write records and settles the cue sheets it
//! carves by, and above `tunebirch-audio` for the loudness types it stores. Below everything that
//! decides *what* to scan: nothing here names a setting, a task or the app's state.

pub mod database;
