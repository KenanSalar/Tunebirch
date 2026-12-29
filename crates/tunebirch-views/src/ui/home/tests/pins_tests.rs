//! What a pin's tile hands back to the click and the menu that act on it.

use super::*;
use crate::ui::fixtures::dated_album;
use tunebirch_core::entities::artist::ArtistStats;
use tunebirch_core::entities::playlist::PlaylistStats;

fn artist(id: i64) -> ArtistStats {
    ArtistStats {
        id,
        name: "Miles Davis".into(),
        sort_name: None,
        musicbrainz_id: None,
        image_path: None,
        track_count: 12,
        album_count: 4,
        total_duration_ms: 3_600_000,
    }
}

fn playlist(id: i64, description: Option<&str>) -> PlaylistStats {
    PlaylistStats {
        id,
        name: "Focus".into(),
        description: description.map(str::to_owned),
        thumbnail_path: None,
        is_smart: false,
        smart_criteria: None,
        created_at: String::new(),
        updated_at: String::new(),
        custom_thumbnail: false,
        track_count: 8,
        total_duration_ms: 1_800_000,
    }
}

/// The kind crosses Slint as a string and comes back in the click, so a tile spelling one
/// `pin_of` doesn't know opens nothing and can't be unpinned.
#[test]
fn a_tile_names_the_pin_it_was_drawn_from() {
    let mut album = dated_album(None);
    album.id = 7;
    let cases = [
        (PinnedCard::Album(album), HomePin::Album(7)),
        (PinnedCard::Artist(artist(8)), HomePin::Artist(8)),
        (PinnedCard::Playlist(playlist(9, None)), HomePin::Playlist(9)),
    ];
    for (card, pin) in cases {
        let tile = to_slint_pin(&card);

        assert_eq!(pin_of(&tile.kind, tile.id), Some(pin));
    }
}

/// Rename opens on these and saves both, so a description the tile leaves out is one it clears.
#[test]
fn a_playlists_tile_carries_the_name_and_description_rename_opens_on() {
    let tile = to_slint_pin(&PinnedCard::Playlist(playlist(9, Some("No vocals"))));

    assert_eq!((tile.title.as_str(), tile.description.as_str()), ("Focus", "No vocals"));
}
