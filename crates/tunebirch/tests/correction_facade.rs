//! The `library::correction` facade's contract, in the part only its source text carries.
//!
//! `SwitchedClient` holds that `AutoEq` is asked nothing with the switch off. What is left is the
//! client the facade could still get another way.

use tunebirch_testkit::stripped_sources;

/// The facade's own tree, from the repo root.
const FACADE_DIR: &str =
    concat!(env!("TUNEBIRCH_REPO_ROOT"), "crates/tunebirch-app/src/library/correction");

/// Vacuity floor over the facade's production files, loose enough that folding two together does
/// not trip it.
const MIN_FACADE_FILES: usize = 2;

/// The directory each of the facade's unit-test files sits in, matched as a whole segment.
const FACADE_TESTS: &str = "tests";

/// Every production file the facade is made of, concatenated, line comments stripped.
///
/// Read off the directory, so a submodule nobody has written yet is covered the day it lands.
/// `tests/` is dropped: a test may build a client of its own, and the facade's tests outnumber its
/// floor, so they could otherwise stand in for a facade deleted under them.
fn facade_source() -> String {
    let mut source = String::new();
    let mut files = 0usize;

    for (path, text) in stripped_sources(FACADE_DIR, "rs", MIN_FACADE_FILES) {
        if path.split('/').any(|segment| segment == FACADE_TESTS) {
            continue;
        }
        files += 1;
        source.push_str(&text);
        source.push('\n');
    }

    assert!(
        files >= MIN_FACADE_FILES,
        "only {files} production files under `library::correction`, so the pin below is \
         reading a facade that has mostly stopped existing"
    );
    source
}

/// A client built here, the app's raw one, and a switch built already on each cost a line and read
/// like plumbing, not like a hole in a switch.
#[test]
fn the_correction_facade_builds_no_client_of_its_own() {
    const WAYS_ROUND: [&str; 5] =
        ["Client::new", "Client::builder", "ClientBuilder", ".http_client()", "OnlineSwitch"];
    let source = facade_source();

    let named: Vec<&str> =
        WAYS_ROUND.into_iter().filter(|needle| source.contains(needle)).collect();

    assert!(
        named.is_empty(),
        "`library::correction` names {named:?}, so it can reach the network with the switch off. \
         Take the client from `autoeq_client`, which asks the switch"
    );
}
