//! Metadata for the suites that need some without a file. `#[doc(hidden)] pub` rather than
//! `#[cfg(test)]` because suites in other crates read it.

use tunebirch_core::entities::artist::ArtistCredit;
use tunebirch_core::entities::credits::RoleCredits;
use tunebirch_core::entities::cue::EmbeddedCue;
use tunebirch_core::entities::genre::GenreList;
use tunebirch_core::entities::scan::{ExtractedMetadata, ReleaseTags, SortTags};

/// A default `ExtractedMetadata` with test values, to override field by field.
pub fn make_test_metadata(title: &str) -> ExtractedMetadata {
    ExtractedMetadata {
        title: title.to_owned(),
        artist: ArtistCredit::from_name("Test Artist"),
        album_artist: ArtistCredit::default(),
        artist_mbids: Vec::new(),
        album_artist_mbids: Vec::new(),
        album: Some("Test Album".to_owned()),
        genres: GenreList::from_name("Rock"),
        credits: RoleCredits::default(),
        sort: SortTags::default(),
        release: ReleaseTags::default(),
        track_number: Some(1),
        track_total: None,
        disc_number: Some(1),
        disc_total: None,
        disc_subtitle: None,
        subtitle: None,
        release_date: None,
        year: Some(2024),
        original_date: None,
        original_year: None,
        comment: None,
        bpm: None,
        initial_key: None,
        mood: None,
        grouping: None,
        work: None,
        movement: None,
        movement_number: None,
        movement_total: None,
        language: None,
        copyright: None,
        isrc: None,
        musicbrainz_track_id: None,
        musicbrainz_release_id: None,
        musicbrainz_release_track_id: None,
        replaygain_track_gain: None,
        replaygain_track_peak: None,
        replaygain_album_gain: None,
        replaygain_album_peak: None,
        rating: None,
        duration_ms: 180_000,
        codec: Some("Mpeg".to_owned()),
        bitrate: Some(320),
        channels: Some(2),
        sample_rate: Some(44100),
        bit_depth: Some(16),
        file_size: 5_000_000,
        file_hash: blake3::hash(title.as_bytes()).to_hex().to_string(),
        date_modified: Some("2024-01-01T00:00:00+00:00".to_owned()),
        artwork_path: None,
        embedded_cue: EmbeddedCue::Absent,
    }
}
