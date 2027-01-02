//! What wakes whoever draws the seek bar's bars.

use std::sync::Arc;

use super::{PlayingEnvelope, SeekBarsControl};
use tunebirch_core::entities::envelope::TrackEnvelope;
use tunebirch_core::error::AppError;

fn envelope() -> Result<Arc<TrackEnvelope>, AppError> {
    TrackEnvelope::new(vec![1.0, 0.25])
        .map(Arc::new)
        .ok_or_else(|| AppError::validation_msg("two stretches made no envelope"))
}

/// The task publishes on every wake, a pause among them. Passed on with the same thing to draw, one
/// would start the bars' move over, or hold the last track's bars for another second.
#[test]
fn only_something_else_to_draw_wakes_a_subscriber() -> Result<(), AppError> {
    use PlayingEnvelope::{Read, Reading, Unavailable};

    let (playing, next) = (envelope()?, envelope()?);
    let read = |envelope: &Arc<TrackEnvelope>| Read(Arc::clone(envelope));
    let rows = [
        ("still unavailable", Unavailable, Unavailable, false),
        ("still reading", Reading, Reading, false),
        ("the same track's envelope", read(&playing), read(&playing), false),
        ("another track's, shaped alike", read(&playing), read(&next), true),
        ("a read starting", Unavailable, Reading, true),
        ("a read failing", Reading, Unavailable, true),
        ("a read landing", Reading, read(&playing), true),
        ("a track not read yet", read(&playing), Reading, true),
        ("switched off", read(&playing), Unavailable, true),
    ];
    for (what, held, published, wakes) in rows {
        let control = SeekBarsControl::new(true);
        control.publish(held);
        let subscriber = control.subscribe_playing();

        control.publish(published);

        assert_eq!(subscriber.has_changed().ok(), Some(wakes), "{what}");
    }
    Ok(())
}
