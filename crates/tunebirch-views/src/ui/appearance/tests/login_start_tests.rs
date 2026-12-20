//! The Start at Login chip index, which the login entry never sees: a mapping drifted from the
//! chips writes, and then shows, the mode of some chip other than the one picked.

use super::*;
use tunebirch_testkit::{array_body, strip_line_comments};

const STARTUP_CONTROLS: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/settings/startup-controls.slint");

/// Every pick beside the chip label naming it, in the chips' order.
const CHIPS: [(Option<StartMode>, &str); 3] = [
    (None, r#"@tr("Off")"#),
    (Some(StartMode::Hidden), r#"@tr("In the Tray")"#),
    (Some(StartMode::Shown), r#"@tr("Window Open")"#),
];

/// The labels of `StartAtLoginChips`' `options`, as spelled.
fn chip_labels() -> Vec<String> {
    let src = strip_line_comments(STARTUP_CONTROLS);
    array_body(&src, "options: [").map_or_default(|body| {
        // The list closes on a trailing comma, which leaves an empty last piece.
        body.split(',')
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

#[test]
fn every_pick_reads_back_from_its_own_chip() {
    let picks = CHIPS.map(|(start, _)| start);

    let read_back = picks.map(|start| start_for(idx_for(start)));

    assert_eq!(read_back, picks);
}

#[test]
fn each_pick_maps_to_its_chips_position() {
    let indices = CHIPS.map(|(start, _)| idx_for(start));

    assert_eq!(indices, [0, 1, 2]);
}

// No chip sends these, and an index no chip sends never asked to start at login.
#[test]
fn an_index_past_either_end_reads_as_off() {
    let read = [start_for(-1), start_for(3)];

    assert_eq!(read, [None, None]);
}

#[test]
fn the_chips_sit_at_their_picks_indices() {
    let labels = chip_labels();

    assert_eq!(
        labels,
        CHIPS.map(|(_, label)| label),
        "the chips no longer sit in `idx_for` order, so a chip writes the mode at its position \
         rather than the one it names"
    );
}
