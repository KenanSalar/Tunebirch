//! Which track is read next, when a read is stopped and what it leaves behind. A read under way is
//! one the test holds the sending half of, so nothing turns on how fast a thread runs; a track
//! named by a path with no file behind it reads as one that wouldn't.

use std::path::Path;

use super::*;
use tunebirch_core::error::AppError;
use tunebirch_testkit::ASSETS_DIR;

fn track(name: &str) -> TrackAudio {
    TrackAudio { path: name.to_owned(), span: None }
}

fn wanted(playing: Option<&str>, next: Option<&str>) -> PlayingAndNext {
    PlayingAndNext { playing: playing.map(track), next: next.map(track) }
}

fn envelope() -> Result<TrackEnvelope, AppError> {
    TrackEnvelope::new(vec![1.0])
        .ok_or_else(|| AppError::validation_msg("one stretch made no envelope"))
}

/// Envelopes holding `held`, oldest first, each a track that wouldn't read.
fn holding(held: &[&str]) -> Envelopes {
    let mut envelopes = Envelopes::new(CancellationToken::new());
    for name in held {
        envelopes.held.put(track(name), None);
    }
    envelopes
}

/// Puts a read of `name` under way that ends when the returned half says so.
fn start_held_read(envelopes: &mut Envelopes, name: &str) -> oneshot::Sender<Outcome> {
    let (done, outcome) = oneshot::channel();
    let stop = envelopes.shutdown.child_token();
    envelopes.reading = Some(Reading { audio: track(name), stop, outcome });
    done
}

/// The track being read, and whether its read was told to stop.
fn under_way(envelopes: &Envelopes) -> Option<(&str, bool)> {
    envelopes
        .reading
        .as_ref()
        .map(|reading| (reading.audio.path.as_str(), reading.stop.is_cancelled()))
}

/// What the task publishes for a track, by name: an envelope has nothing to print.
fn state_name(state: &PlayingEnvelope) -> &'static str {
    match state {
        PlayingEnvelope::Unavailable => "unavailable",
        PlayingEnvelope::Reading => "reading",
        PlayingEnvelope::Read(_) => "read",
    }
}

/// The one playing is on screen now. One held is not read again, a file that wouldn't read
/// included, or every wake would open it once more.
#[test]
fn the_playing_track_is_read_first_and_a_held_one_never() {
    let rows: [(&str, &[&str], PlayingAndNext, Option<&str>); 5] = [
        ("neither held", &[], wanted(Some("playing"), Some("next")), Some("playing")),
        ("the playing one held", &["playing"], wanted(Some("playing"), Some("next")), Some("next")),
        ("both held", &["playing", "next"], wanted(Some("playing"), Some("next")), None),
        ("nothing after it", &["playing"], wanted(Some("playing"), None), None),
        ("nothing playing", &[], wanted(None, None), None),
    ];
    for (what, held, wanted, expected) in rows {
        let mut envelopes = holding(held);

        envelopes.read_missing(wanted);

        assert_eq!(under_way(&envelopes), expected.map(|name| (name, false)), "{what}");
    }
}

/// An open can't be stopped, so a second read beside one told to stop would pile up threads behind
/// a slow drive. The next starts once this one has ended.
#[test]
fn a_read_left_behind_is_stopped_and_no_other_starts_beside_it() {
    let rows = [
        ("it still plays", wanted(Some("reading"), Some("next")), false),
        ("it comes after a held one", wanted(Some("held"), Some("reading")), false),
        ("it comes after one not held", wanted(Some("picked"), Some("reading")), true),
        ("another was picked", wanted(Some("picked"), None), true),
        ("a station took over", wanted(None, None), true),
    ];
    for (what, wanted, stopped) in rows {
        let mut envelopes = holding(&["held"]);
        let _done = start_held_read(&mut envelopes, "reading");

        envelopes.read_missing(wanted);

        assert_eq!(under_way(&envelopes), Some(("reading", stopped)), "{what}");
    }
}

/// A stopped read found nothing out, so its track is read from the start when it is wanted again.
#[tokio::test]
async fn a_read_leaves_what_it_found_and_a_stopped_one_nothing() -> Result<(), AppError> {
    let rows = [
        ("it read through", Some(Ok(Some(envelope()?))), "read"),
        ("the file wouldn't read", Some(Ok(None)), "unavailable"),
        ("its thread panicked", None, "unavailable"),
        ("it was stopped", Some(Err(Stopped)), "reading"),
    ];
    for (what, outcome, expected) in rows {
        let mut envelopes = holding(&[]);
        let done = start_held_read(&mut envelopes, "track");
        match outcome {
            Some(outcome) => assert!(done.send(outcome).is_ok(), "{what}: nobody took the outcome"),
            None => drop(done),
        }

        envelopes.finish_read().await;

        let left = (state_name(&envelopes.state_of(&track("track"))), under_way(&envelopes));
        assert_eq!(left, (expected, None), "{what}");
    }
    Ok(())
}

/// The next track can be the one held longest, and a song picked by hand would push it out only for
/// it to be read again.
#[tokio::test]
async fn a_picked_tracks_read_pushes_out_an_older_one_than_the_next() {
    let mut envelopes = holding(&["next", "older", "3", "4", "5", "6", "7", "8"]);

    envelopes.read_missing(wanted(Some("picked"), Some("next")));
    envelopes.finish_read().await;

    let held = ["picked", "next", "older"].map(|name| envelopes.held.contains(&track(name)));
    assert_eq!(held, [true, true, false]);
}

#[test]
fn switched_off_it_holds_nothing_and_stops_the_read() {
    let mut envelopes = holding(&["held"]);
    let _done = start_held_read(&mut envelopes, "reading");

    envelopes.clear();

    assert_eq!((envelopes.held.len(), under_way(&envelopes)), (0, Some(("reading", true))));
}

/// The one read here on its own thread and off a real file.
#[tokio::test]
async fn a_track_that_reads_is_there_to_draw() {
    let path = Path::new(ASSETS_DIR).join("stereo-dc.wav");
    let audio = TrackAudio { path: path.to_string_lossy().into_owned(), span: None };
    let mut envelopes = holding(&[]);

    envelopes.read_missing(PlayingAndNext { playing: Some(audio.clone()), next: None });
    envelopes.finish_read().await;

    assert_eq!(state_name(&envelopes.state_of(&audio)), "read");
}
