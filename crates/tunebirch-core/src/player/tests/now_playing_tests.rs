//! What each surface is told is playing.
//!
//! The ladder here is the one MPRIS, the tray, the Discord card and the Slint bridge all read, so
//! a change to it moves four surfaces at once and none of them tests the song-or-station question
//! for itself. Assertions compare the whole `Option` rather than unwrapping one: a source that
//! went missing is the failure worth reading, and `panic!` is denied here as everywhere.

use std::sync::Arc;

use super::{Announcement, RadioNowPlaying, SourceId, SourceSummary};
use crate::entities::radio::RadioStation;
use crate::player::fixtures::{test_station, test_track, test_view_model as deck};

/// Mirrors the stream URL [`test_station`] hands back; spelled here because the assertions below
/// compare a whole `SourceSummary` and the id is one of its fields.
const STREAM_URL: &str = "http://example.test/live.mp3";

/// [`test_station`] with the two fields this suite varies filled in.
fn tuned_to(name: &str, live_title: Option<&str>) -> Arc<RadioNowPlaying> {
    let mut station = Arc::unwrap_or_clone(test_station(name));
    station.live_title = live_title.map(str::to_owned);
    station.artwork_path = Some("logo.png".to_owned());
    Arc::new(station)
}

/// The two lines a surface draws, so a test naming the ladder asserts on nothing else.
fn lines(source: Option<SourceSummary<'_>>) -> Option<(&str, Option<&str>)> {
    source.map(|s| (s.title, s.secondary))
}

#[test]
fn nothing_on_the_deck_has_no_source() {
    assert_eq!(deck(None, None, 0).source(), None);
}

#[test]
fn a_track_reports_its_own_tags() {
    let vm = deck(Some(test_track("Nocturne", Some("Field"), Some("Airs"))), None, 200_000);

    assert_eq!(
        vm.source(),
        Some(SourceSummary {
            id: SourceId::Track(7),
            title: "Nocturne",
            secondary: Some("Field"),
            album: Some("Airs"),
            artwork_path: Some("cover.jpg"),
            duration_ms: Some(200_000),
        })
    );
}

#[test]
fn a_station_lends_its_name_until_it_announces_a_song() {
    let vm = deck(None, Some(tuned_to("Night Radio", None)), 0);

    assert_eq!(
        vm.source(),
        Some(SourceSummary {
            id: SourceId::Station(STREAM_URL),
            title: "Night Radio",
            // Nothing to add while the line above is the station itself.
            secondary: None,
            album: None,
            artwork_path: Some("logo.png"),
            duration_ms: None,
        })
    );
}

#[test]
fn an_announced_song_takes_the_title_and_the_artist_takes_the_line_below() {
    let vm = deck(None, Some(tuned_to("Night Radio", Some("Field - Nocturne"))), 0);

    assert_eq!(lines(vm.source()), Some(("Nocturne", Some("Field"))));
}

#[test]
fn a_station_takes_the_album_slot_only_once_an_artist_holds_the_line_above_it() {
    let announced = deck(None, Some(tuned_to("Night Radio", Some("Field - Nocturne"))), 0);
    let unsplit = deck(None, Some(tuned_to("Night Radio", Some("Station ident"))), 0);
    let silent = deck(None, Some(tuned_to("Night Radio", None)), 0);

    assert_eq!(announced.source().map(|s| s.album), Some(Some("Night Radio")));
    assert_eq!(
        unsplit.source().map(|s| (s.title, s.secondary, s.album)),
        Some(("Station ident", Some("Night Radio"), None))
    );
    assert_eq!(silent.source().map(|s| s.album), Some(None));
}

#[test]
fn a_live_source_reports_no_length_where_an_untimed_track_reports_zero() {
    // MPRIS renders an absent length and a zero one differently, so the two may not collapse.
    let station = deck(None, Some(tuned_to("Night Radio", None)), 300_000);
    assert_eq!(station.source().map(|s| s.duration_ms), Some(None));

    let untimed = deck(Some(test_track("Nocturne", None, None)), None, 0);
    assert_eq!(untimed.source().map(|s| s.duration_ms), Some(Some(0)));
}

#[test]
fn a_blank_field_arrives_absent_rather_than_empty() {
    let mut track = Arc::unwrap_or_clone(test_track("Nocturne", Some("  "), Some("")));
    track.artwork_path = Some("   ".to_owned());
    let vm = deck(Some(Arc::new(track)), None, 200_000);

    assert_eq!(
        vm.source().map(|s| (s.secondary, s.album, s.artwork_path)),
        Some((None, None, None))
    );
}

#[test]
fn a_whitespace_announcement_leaves_the_station_lending_its_name() {
    let vm = deck(None, Some(tuned_to("Night Radio", Some("   "))), 0);

    assert_eq!(lines(vm.source()), Some(("Night Radio", None)));
}

/// The station history splits its past lines through the same call the bar does, so a split rule
/// that moves here moves what both surfaces name.
#[test]
fn an_announced_line_splits_on_its_first_spaced_dash() {
    let cases = [
        ("Field - Nocturne", ("Field", "Nocturne")),
        // A title carries a second dash far more often than an artist does.
        ("Field - Nocturne - Remastered", ("Field", "Nocturne - Remastered")),
        ("  Field  -  Nocturne  ", ("Field", "Nocturne")),
    ];
    for (line, (artist, title)) in cases {
        assert_eq!(Announcement::parse(line), Some(Announcement { artist, title }), "{line:?}");
    }
}

#[test]
fn a_line_without_both_halves_names_no_song() {
    for line in ["Station ident", "Field-Nocturne", " - Nocturne", "Field - ", "   -   ", ""] {
        assert_eq!(Announcement::parse(line), None, "{line:?}");
    }
}

/// Some stations announce their automation's catalogue ids before the real line, and a band or a
/// title can still be a number on its own.
#[test]
fn two_numeric_halves_are_not_a_song_but_one_is() {
    assert_eq!(Announcement::parse("403761 - 287105"), None);
    assert_eq!(
        Announcement::parse("311 - Amber"),
        Some(Announcement { artist: "311", title: "Amber" })
    );
    assert_eq!(
        Announcement::parse("Field - 1979"),
        Some(Announcement { artist: "Field", title: "1979" })
    );
}

#[test]
fn a_station_is_keyed_on_its_stream_url() {
    // Every station the user has only browsed to carries `station_id == 0`, so the id cannot tell
    // two of them apart and the identity a consumer dedupes on is the URL.
    let mut first = Arc::unwrap_or_clone(tuned_to("First", None));
    first.station_id = 0;
    let mut second = first.clone();
    second.name = "Second".to_owned();
    second.stream_url = "http://example.test/other.mp3".to_owned();

    let first = deck(None, Some(Arc::new(first)), 0);
    let second = deck(None, Some(Arc::new(second)), 0);

    assert_ne!(first.source().map(|s| s.id), second.source().map(|s| s.id));
}

#[test]
fn the_station_wins_when_both_halves_are_set() {
    // Unreachable through the state machine, which clears one as it sets the other. Pinned because
    // the ladder promises the more specific of the two rather than whichever it reads first.
    let vm = deck(
        Some(test_track("Nocturne", Some("Field"), Some("Airs"))),
        Some(tuned_to("Night Radio", None)),
        200_000,
    );

    assert_eq!(
        vm.source().map(|s| (s.id, s.title, s.duration_ms)),
        Some((SourceId::Station(STREAM_URL), "Night Radio", None))
    );
}

// ---- what a stored station looks like to the player ----

/// A directory station carrying no overrides. The `local_*` columns are what each case sets.
fn directory_station() -> RadioStation {
    RadioStation {
        id: 42,
        station_uuid: Some("uuid-1".to_owned()),
        name: "Radio Paradise".to_owned(),
        stream_url: "https://stream.example/rp".to_owned(),
        homepage: Some("https://directory.example/rp".to_owned()),
        local_homepage: None,
        favicon_url: Some("https://directory.example/rp.png".to_owned()),
        local_favicon_url: None,
        local_tags: None,
        local_country: None,
        artwork_path: Some("radio-logos/rp.png".to_owned()),
        tags: "eclectic,rock".to_owned(),
        country: "The United States Of America".to_owned(),
        country_code: "US".to_owned(),
        language: "english".to_owned(),
        codec: "MP3".to_owned(),
        probed_codec: None,
        bitrate: 320,
        hls: false,
        is_favorite: true,
        sort_key: "radio paradise".to_owned(),
        date_added: "2026-01-01T00:00:00Z".to_owned(),
        last_played: None,
        play_count: 7,
    }
}

/// The three descriptive fields go through `RadioStation`'s override accessors rather than the
/// same-named columns, which is the only reason the Now-Playing bar and the station's own page
/// cannot disagree. Reading the columns instead compiles, and the user's own edits then show on
/// the page they were typed into and nowhere else.
#[test]
fn the_playing_station_states_the_users_overrides_and_not_the_directorys() {
    let station = RadioStation {
        local_country: Some("Somewhere Else".to_owned()),
        local_tags: Some("ambient".to_owned()),
        local_homepage: Some("https://mine.example".to_owned()),
        ..directory_station()
    };

    let playing = RadioNowPlaying::from(&station);

    assert_eq!(playing.country.as_deref(), Some("Somewhere Else"));
    assert_eq!(playing.tags.as_deref(), Some("ambient"));
    assert_eq!(playing.homepage.as_deref(), Some("https://mine.example"));
}

/// With nothing overridden the same three fall back to the directory's, which is the half that
/// would still pass if the accessors were bypassed.
#[test]
fn a_station_with_no_overrides_states_what_the_directory_said() {
    let playing = RadioNowPlaying::from(&directory_station());

    assert_eq!(playing.country.as_deref(), Some("The United States Of America"));
    assert_eq!(playing.tags.as_deref(), Some("eclectic,rock"));
    assert_eq!(playing.homepage.as_deref(), Some("https://directory.example/rp"));
}

/// `codec` is a `String` on the row and an `Option` here, so the empty one the directory sends
/// for a station it knows nothing about has to become `None`. `Some("")` would paint an empty
/// codec chip rather than no chip.
#[test]
fn a_station_with_no_codec_carries_none_rather_than_an_empty_one() {
    let station = RadioStation { codec: String::new(), ..directory_station() };

    assert_eq!(RadioNowPlaying::from(&station).codec, None);
}

/// The identity and playback fields, which is the half a transposition would silently swap: the
/// stream URL and the logo path are both `Option<String>`-ish strings that render nowhere near
/// each other, and `live_title` and `buffering` describe a stream nobody has opened yet.
#[test]
fn a_freshly_tuned_station_carries_the_row_and_no_stream_state() {
    let playing = RadioNowPlaying::from(&directory_station());

    assert_eq!(playing.station_id, 42);
    assert_eq!(playing.station_uuid.as_deref(), Some("uuid-1"));
    assert_eq!(playing.name, "Radio Paradise");
    assert_eq!(playing.stream_url, "https://stream.example/rp");
    assert_eq!(playing.artwork_path.as_deref(), Some("radio-logos/rp.png"));
    assert_eq!(playing.bitrate, 320);
    assert_eq!(playing.play_count, 7);
    assert_eq!(playing.live_title, None);
    assert!(!playing.buffering, "nothing has opened the stream yet");
}
