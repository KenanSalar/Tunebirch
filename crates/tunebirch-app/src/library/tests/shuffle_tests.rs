//! The shuffle commands, driven over a [`TestPlayback`] as the callbacks drive them. What each
//! order does to the queue is `tunebirch-engine`'s to pin; what these hold is when a command
//! shuffles at all, and what it saves.

use super::*;
use crate::services::settings::read_settings;
use crate::state::fixtures::TestPlayback;

/// A fixture with the tracks `1..=count` queued and the first current.
async fn queued(count: i64) -> AppResult<TestPlayback> {
    let fx = TestPlayback::empty().await?;
    fx.seed_settings()?;
    with_state_emit(&fx.ctx.player_state, &fx.ctx.sinks, |s| {
        s.queue.add_tracks(&(1..=count).collect::<Vec<i64>>());
        s.queue.current_index = (count > 0).then_some(0);
    });
    Ok(fx)
}

/// Whether shuffle is on in the player, and in `settings.json`.
fn enabled(fx: &TestPlayback) -> AppResult<(bool, bool)> {
    let playing = lock_state(&fx.ctx.player_state).queue.shuffle_enabled;
    Ok((playing, read_settings(&fx.ctx.paths)?.queue.shuffle_enabled))
}

/// `queue.version` is the witness rather than the play order: re-shuffling five tracks lands on
/// the same permutation often enough that an order comparison would pass at random, and the
/// version is what `with_state_emit` gates the queue re-emit on anyway.
#[tokio::test]
async fn a_shuffle_asked_for_twice_reorders_once() -> AppResult<()> {
    let fx = queued(5).await?;
    set_enabled(&fx.ctx, true).await?;
    let after_first = lock_state(&fx.ctx.player_state).queue.version;

    set_enabled(&fx.ctx, true).await?;

    assert_eq!(
        lock_state(&fx.ctx.player_state).queue.version,
        after_first,
        "a media panel repeats itself, and a second reorder throws away the position the listener \
         was at"
    );
    Ok(())
}

/// The next list played comes shuffled, after a restart too, an empty queue restoring nothing that
/// would turn it off.
#[tokio::test]
async fn shuffling_an_empty_queue_turns_on_and_is_saved() -> AppResult<()> {
    let fx = queued(0).await?;

    set_enabled(&fx.ctx, true).await?;

    assert_eq!(enabled(&fx)?, (true, true), "(player, settings)");
    Ok(())
}

/// The shuffled order is arranged by hand rather than by asking for one, so nothing here depends on
/// the RNG having moved anything: a version clearing the flag without calling `unshuffle` leaves the
/// queue reversed, and gets caught every run instead of once in a hundred and twenty.
#[tokio::test]
async fn turning_shuffle_off_puts_the_queue_back_in_the_order_it_was_added() -> AppResult<()> {
    let fx = queued(5).await?;
    with_state_emit(&fx.ctx.player_state, &fx.ctx.sinks, |s| {
        s.queue.apply_shuffle_order(&[4, 3, 2, 1, 0]);
    });

    set_enabled(&fx.ctx, false).await?;

    let state = lock_state(&fx.ctx.player_state);
    assert!(!state.queue.shuffle_enabled, "the request was `false`");
    assert_eq!(*state.queue.play_ids(), [1, 2, 3, 4, 5]);
    Ok(())
}

#[tokio::test]
async fn the_toggle_flips_whichever_way_shuffle_is_currently_pointing() -> AppResult<()> {
    let fx = queued(5).await?;

    toggle(&fx.ctx).await?;
    assert_eq!(enabled(&fx)?, (true, true), "a queue in order shuffles");

    toggle(&fx.ctx).await?;
    assert_eq!(enabled(&fx)?, (false, false), "a shuffled queue goes back in order");
    Ok(())
}
