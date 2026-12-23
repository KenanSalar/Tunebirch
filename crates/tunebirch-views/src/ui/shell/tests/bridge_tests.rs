use super::{PositionReport, ShownPosition};

/// `Player.seek_pending_ms` with no seek held.
const NO_HOLD: i32 = -1;

/// An equal stamp is the same publish arriving on the other channel, and an older one is a tick
/// read before a stop or a seek, which would put the position it moved off back on screen.
#[test]
fn a_position_is_shown_only_when_its_stamp_is_newer() {
    let shown = ShownPosition::default();

    let admitted = [shown.admits(5), shown.admits(5), shown.admits(4), shown.admits(6)];

    assert_eq!(admitted, [true, false, false, true], "stamps 5, 5, 4, 6 in turn");
}

/// The view model and the position ticks are written by two subscribers, and ordering them only
/// works if both hold the same record rather than a copy each.
#[test]
fn the_two_subscribers_share_one_record() {
    let ticks = ShownPosition::default();
    let view_model = ticks.clone();

    assert!(ticks.admits(7));

    assert!(!view_model.admits(6), "a clone kept a record of its own");
}

/// A jump is spoken, so playback read as one would talk over the song.
#[test]
fn a_report_far_from_the_last_is_a_jump_in_either_direction() {
    let reported = [57_999, 58_000, 58_001, 61_999, 62_000, 62_001];

    let read = reported.map(|at| PositionReport::of(60_000, at, NO_HOLD));

    assert_eq!(
        read,
        [
            PositionReport::Jump,
            PositionReport::Jump,
            PositionReport::Playback,
            PositionReport::Playback,
            PositionReport::Jump,
            PositionReport::Jump,
        ]
    );
}

/// Every one of these is far from the position on screen too, and none may be a jump: the seek was
/// spoken when it was asked for.
#[test]
fn a_held_seek_lands_only_near_its_target() {
    let reported = [87_999, 88_000, 88_001, 91_999, 92_000, 92_001];

    let read = reported.map(|at| PositionReport::of(10_000, at, 90_000));

    assert_eq!(
        read,
        [
            PositionReport::SeekPending,
            PositionReport::SeekPending,
            PositionReport::SeekLanded,
            PositionReport::SeekLanded,
            PositionReport::SeekPending,
            PositionReport::SeekPending,
        ]
    );
}

#[test]
fn a_seek_to_the_start_is_held_like_any_other() {
    assert_eq!(PositionReport::of(60_000, 60_400, 0), PositionReport::SeekPending);
}
