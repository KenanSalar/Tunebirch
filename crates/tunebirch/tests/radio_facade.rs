//! The `library::radio` facade's contract, in the parts only its source text carries.
//!
//! `SwitchedClient` holds that nothing is fetched with Radio off. What is left here is the client
//! the facade could still get another way, the order a play is counted in, and the station table's
//! one door.

use tunebirch_testkit::{rust_sources, stripped_sources};

/// The facade's own tree, from the repo root.
const FACADE_DIR: &str =
    concat!(env!("TUNEBIRCH_REPO_ROOT"), "crates/tunebirch-app/src/library/radio");

/// Vacuity floor for [`facade_source`], loose enough that folding two submodules together does
/// not trip it and tight enough that a walk reading nothing cannot pass the pins standing on it.
const MIN_FACADE_FILES: usize = 4;

/// Every file the facade is made of, concatenated, with line comments stripped.
///
/// **Read off the directory rather than named**, which is what makes the walks below cover a
/// submodule nobody has written yet. Through the shared walker, which recurses: a `read_dir`
/// answers that claim with the top of the directory alone.
fn facade_source() -> String {
    let mut source = String::new();
    for (_, text) in stripped_sources(FACADE_DIR, "rs", MIN_FACADE_FILES) {
        source.push_str(&text);
        source.push('\n');
    }
    source
}

/// The count records that the user *chose* a station, so it must not be conditional on the server
/// being up, and the natural spelling, `player_play_station(..).await?` ahead of `mark_played`,
/// makes it exactly that. Pinned by reading the source because the alternative needs an
/// `AppState`, a socket and a station that is reliably down; the ordering is the whole invariant
/// and it is legible from the text.
#[test]
fn a_station_that_cannot_be_reached_is_still_counted_as_played() {
    let source = facade_source();
    let body = source
        .split_once("pub async fn play_station")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map_or("", |(body, _)| body);

    assert!(!body.is_empty(), "`play_station` moved or changed shape, so this pin reads nothing");
    assert!(
        matches!(
            (body.find("mark_played"), body.find("player_play_station")),
            (Some(counted), Some(opened)) if counted < opened
        ),
        "`play_station` must count the play before it opens the stream, or a station that is down \
         today never reaches the recents list that would let the user find it again"
    );
}

/// A client built here, the app's raw one, and a switch built already on each cost a line and read
/// like plumbing rather than like a hole in a setting.
#[test]
fn the_facade_builds_no_client_of_its_own() {
    const WAYS_ROUND: [&str; 5] =
        ["Client::new", "Client::builder", "ClientBuilder", ".http_client()", "OnlineSwitch"];
    let src = facade_source();

    let named: Vec<&str> = WAYS_ROUND.into_iter().filter(|needle| src.contains(needle)).collect();
    assert!(
        named.is_empty(),
        "`library::radio` names {named:?}, so it can reach the network with Radio off. Take the \
         client from `directory_client`, which asks the switch"
    );
}

/// The station table's own door, crate-`src/`-relative as [`rust_sources`] reports paths.
const STATION_WRITERS: [&str; 2] = ["library/radio/", "library/radio_files.rs"];

/// `tunebirch-store`'s own tree, where naming the module next door is not a door question at all.
const STORE_TREE: &str = "database/";

/// Vacuity floor. The facade is five files and `radio_files` is a sixth, and a walk that stopped
/// matching would take this pin with it while still passing.
const MIN_STATION_WRITERS: usize = 4;

/// **`queries::radio` is `library::radio`'s to name, and `library::radio_files`'s by the written
/// exemption at that module's own `//!`.**
///
/// The facade argues the door against the *UI*, which leaves the sibling nobody expects: a
/// station-row write from elsewhere in `tunebirch-app` reads as ordinary transport code and is one.
///
/// Test modules are allowed wholesale, naming the module to build fixtures, and a fixture is not a
/// door. That is also what this cannot see: a test reaching past the facade to *write* a row goes
/// unreported.
///
/// The needle stops at the module name, since `use …::queries::radio;` reaches the table exactly
/// as a qualified call does while spelling no second colon. A `queries::radio_logos` added later
/// would match it by prefix, which costs a false positive to refine rather than a hole to find.
#[test]
fn only_the_radio_facade_writes_to_the_station_table() {
    const NEEDLE: &str = "queries::radio";

    let mut writers = Vec::new();
    let mut offenders = Vec::new();

    for (path, code) in rust_sources() {
        if !code.contains(NEEDLE) {
            continue;
        }
        if path.contains("/tests/") || path.starts_with(STORE_TREE) {
            continue;
        }
        if STATION_WRITERS.iter().any(|home| path.starts_with(home)) {
            writers.push(path);
            continue;
        }
        offenders.push(path);
    }

    assert!(
        offenders.is_empty(),
        "{offenders:?} reach the station table directly. Give the facade a function and call that: \
         the two-table split holds only while it is the one door"
    );
    assert!(
        writers.len() >= MIN_STATION_WRITERS,
        "only {} files reach `queries::radio` at all, so this walk has stopped checking anything",
        writers.len()
    );
}
