//! The ring on the control that has the keyboard. One without it still takes Tab and Enter, so
//! nothing fails: the keyboard only goes where nobody can see it.

use std::collections::BTreeMap;

use tunebirch_testkit::{MIN_SLINT_SOURCES, UI_DIR, blocks_named, own_binding, stripped_sources};

/// What holds the keyboard for a control that is pressed. A bare `FocusStop` is left out: a row's
/// only hands the keyboard to its list.
const HOLDERS: [&str; 3] = ["ControlFocus", "GroupFocus", "MenuFocus"];

const RING: &str = "FocusRing";

/// Vacuity floor, loose so that folding two controls into one doesn't trip it.
const MIN_TAB_STOPS: usize = 20;

/// Files with a stop more than they have rings, and by how many.
const RING_DRAWN_ELSEWHERE: [(&str, usize); 2] = [
    // Defines a holder rather than mounting one.
    ("components/group-focus.slint", 1),
    // Stands in for a button its host draws, ring included.
    ("components/hover-button.slint", 1),
];

#[test]
fn every_tab_stop_draws_a_ring() {
    let mut tab_stops = 0;
    let mut unringed = BTreeMap::new();

    for (path, source) in stripped_sources(UI_DIR, "slint", MIN_SLINT_SOURCES) {
        let stops = HOLDERS
            .iter()
            .flat_map(|holder| blocks_named(&source, holder))
            .filter(|holder| own_binding(holder, "tab-stop") != Some("false"))
            .count();
        let missing = stops.saturating_sub(blocks_named(&source, RING).len());
        tab_stops += stops;
        if missing > 0 {
            unringed.insert(path, missing);
        }
    }

    let exempt = RING_DRAWN_ELSEWHERE.map(|(path, missing)| (path.to_owned(), missing));
    assert!(tab_stops >= MIN_TAB_STOPS, "only {tab_stops} tab stops found: the walk went blind");
    assert_eq!(
        unringed,
        BTreeMap::from(exempt),
        "a control Tab reaches mounts a `{RING}` as its last child, or is out of Tab's way with \
         `tab-stop: false`"
    );
}
