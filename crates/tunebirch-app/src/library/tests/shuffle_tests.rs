//! The shuffle commands, driven over a [`TestPlayback`] as the callbacks drive them, with the plays
//! and the queue's undos that shuffle too. What each order does to the queue is
//! `tunebirch-engine`'s to pin; what these hold is when a command shuffles at all, what it reads to
//! do it, and what it saves.

use super::*;
use crate::library::playback::player_play_tracks;
use crate::library::queue::{queue_restore_cleared, queue_restore_cuts, queue_restore_replaced};
use crate::services::settings::read_settings;
use crate::state::fixtures::TestPlayback;
use tunebirch_engine::player::engine::state::{PlayerState, ReplacedQueue};
use tunebirch_store::database::queries::fixtures::execute;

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

/// The shuffled order is arranged by hand, so nothing here depends on the RNG having moved anything:
/// clearing the flag without calling `unshuffle` leaves the queue reversed on every run.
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

// --- The modes, over a library ---

/// Three playable songs: two on one album by one artist, in album order, and a single with neither
/// tag. By albums, a shuffle from either album song plays them in this order.
async fn library() -> AppResult<(TestPlayback, [i64; 3])> {
    let fx = TestPlayback::empty().await?;
    fx.seed_settings()?;
    let staged = fx.stage_playable(3).await?;
    let [first, second, single] = staged[..] else {
        return Err(AppError::validation_msg("three songs were staged"));
    };
    untag(&fx, &[single]).await?;
    Ok((fx, [first, second, single]))
}

/// [`library`] with its songs queued backwards, the album's second current: an order that doesn't
/// know the album puts that one first.
async fn scattered() -> AppResult<(TestPlayback, [i64; 3])> {
    let (fx, ids) = library().await?;
    let [first, second, single] = ids;
    with_queue(&fx, |s| {
        s.queue.add_tracks(&[single, second, first]);
        s.queue.seat(1);
    });
    Ok((fx, ids))
}

/// Takes `ids` off their album and their artist.
async fn untag(fx: &TestPlayback, ids: &[i64]) -> AppResult<()> {
    let ids = ids.iter().map(i64::to_string).collect::<Vec<_>>().join(", ");
    execute(
        &fx.ctx.db,
        &format!(
            "UPDATE tracks SET album = NULL, album_id = NULL WHERE id IN ({ids}); \
             DELETE FROM track_artists WHERE track_id IN ({ids});"
        ),
    )
    .await
}

fn with_queue<R>(fx: &TestPlayback, f: impl FnOnce(&mut PlayerState) -> R) -> R {
    with_state_emit(&fx.ctx.player_state, &fx.ctx.sinks, f)
}

fn play_order(fx: &TestPlayback) -> Vec<i64> {
    lock_state(&fx.ctx.player_state).queue.play_ids().to_vec()
}

/// The shuffle in the player, and the one in `settings.json`.
fn settled(fx: &TestPlayback) -> AppResult<[Shuffle; 2]> {
    let playing = Shuffle::of(&lock_state(&fx.ctx.player_state).queue);
    let saved = read_settings(&fx.ctx.paths)?.queue;
    Ok([playing, Shuffle { enabled: saved.shuffle_enabled, mode: saved.shuffle_mode }])
}

#[tokio::test]
async fn albums_picked_over_another_shuffle_order_the_queue_by_the_librarys() -> AppResult<()> {
    let (fx, ids) = scattered().await?;
    with_queue(&fx, |s| s.queue.apply_shuffle_order(&[0, 1, 2]));

    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    assert_eq!(play_order(&fx), ids);
    Ok(())
}

/// Ten songs by one artist among ten by nobody, so an order that doesn't know whose they are all
/// but never keeps them apart.
#[tokio::test]
async fn artists_picked_to_spread_out_are_the_librarys() -> AppResult<()> {
    let fx = TestPlayback::empty().await?;
    fx.seed_settings()?;
    let ids = fx.stage_playable(20).await?;
    let (by_one_artist, by_nobody) = ids.split_at(10);
    untag(&fx, by_nobody).await?;
    with_queue(&fx, |s| {
        s.queue.add_tracks(&ids);
        s.queue.seat(0);
    });

    pick_mode(&fx.ctx, ShuffleMode::SpreadArtists).await?;

    let played = play_order(&fx);
    let repeats =
        played.windows(2).filter(|pair| pair.iter().all(|id| by_one_artist.contains(id))).count();
    assert_eq!(repeats, 0, "played {played:?}");
    Ok(())
}

#[tokio::test]
async fn shuffle_comes_back_on_in_the_mode_picked_last() -> AppResult<()> {
    let (fx, ids) = library().await?;
    with_queue(&fx, |s| s.queue.add_tracks(&ids));
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;
    toggle(&fx.ctx).await?;

    toggle(&fx.ctx).await?;

    let by_albums = Shuffle { enabled: true, mode: ShuffleMode::Albums };
    assert_eq!(settled(&fx)?, [by_albums; 2], "[player, settings]");
    Ok(())
}

/// A mode that reads the library leaves time for a second press between its read and its shuffle.
#[tokio::test]
async fn two_quick_presses_each_act_on_what_the_other_left() -> AppResult<()> {
    let (fx, ids) = library().await?;
    with_queue(&fx, |s| {
        s.queue.add_tracks(&ids);
        s.queue.shuffle_mode = ShuffleMode::SpreadArtists;
    });

    let (first, second) = tokio::join!(toggle(&fx.ctx), toggle(&fx.ctx));
    first?;
    second?;

    assert_eq!(enabled(&fx)?, (false, false), "(player, settings)");
    Ok(())
}

// --- A play ---

/// On an album's own page that is the album from its first song, whichever way the page is sorted.
#[tokio::test]
async fn a_page_shuffled_by_albums_plays_an_album_from_its_first_song() -> AppResult<()> {
    let (fx, [first, second, _]) = library().await?;
    with_queue(&fx, |s| s.queue.shuffle_mode = ShuffleMode::Albums);

    play_shuffled(&fx.ctx, vec![second, first]).await?;

    let playing = lock_state(&fx.ctx.player_state).current_track().map(|track| track.id);
    assert_eq!((play_order(&fx), playing), (vec![first, second], Some(first)));
    let by_albums = Shuffle { enabled: true, mode: ShuffleMode::Albums };
    assert_eq!(settled(&fx)?, [by_albums; 2], "[player, settings]");
    Ok(())
}

/// The button stays live over a filter that matches nothing.
#[tokio::test]
async fn a_shuffle_of_nothing_leaves_the_queue_and_the_button_alone() -> AppResult<()> {
    let (fx, ids) = library().await?;
    with_queue(&fx, |s| s.queue.add_tracks(&ids));

    play_shuffled(&fx.ctx, Vec::new()).await?;

    let off = Shuffle { enabled: false, mode: ShuffleMode::AnyOrder };
    assert_eq!((play_order(&fx), settled(&fx)?), (ids.to_vec(), [off; 2]));
    Ok(())
}

#[tokio::test]
async fn a_song_played_with_albums_on_stays_among_its_albums_songs() -> AppResult<()> {
    let (fx, [first, second, single]) = library().await?;
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    player_play_tracks(&fx.ctx, vec![single, second, first], Some(1)).await?;

    let state = lock_state(&fx.ctx.player_state);
    assert_eq!(*state.queue.play_ids(), [first, second, single]);
    assert_eq!(state.current_track().map(|track| track.id), Some(second));
    Ok(())
}

/// Fetched around the start's place in the list, the album's next song would be missing: Automatic
/// `ReplayGain` would play the first one at its track level.
#[tokio::test]
async fn a_shuffled_play_holds_the_records_around_its_start_as_it_will_play() -> AppResult<()> {
    let fx = TestPlayback::empty().await?;
    fx.seed_settings()?;
    let ids = fx.stage_playable(12).await?;
    // Leaves the album its first and last song, the length of the list apart.
    untag(&fx, &ids[1..11]).await?;
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    player_play_tracks(&fx.ctx, ids, Some(0)).await?;

    let state = lock_state(&fx.ctx.player_state);
    assert_eq!(state.window.missing(&state.queue.window_ids()), [] as [i64; 0]);
    Ok(())
}

// --- The queue's undos ---

/// A play over [`scattered`]'s queue, and what undoes it.
fn play_over(fx: &TestPlayback, id: i64) -> AppResult<ReplacedQueue> {
    with_queue(fx, |s| s.replace_queue(&[id], 0))
        .ok_or_else(|| AppError::validation_msg("a queue built by hand is held"))
}

#[tokio::test]
async fn an_undone_removal_of_every_row_is_ordered_by_the_mode_picked_since() -> AppResult<()> {
    let (fx, ids) = scattered().await?;
    let cut = with_queue(&fx, |s| s.cut_queue(&s.queue.play_entries()));
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    queue_restore_cuts(&fx.ctx, cut.into_iter().collect()).await;

    assert_eq!(play_order(&fx), ids);
    Ok(())
}

#[tokio::test]
async fn an_undone_clear_is_ordered_by_the_mode_picked_since() -> AppResult<()> {
    let (fx, ids) = scattered().await?;
    let cleared = with_queue(&fx, |s| s.queue.take_cleared());
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    queue_restore_cleared(&fx.ctx, cleared.into_iter().collect()).await;

    assert_eq!(play_order(&fx), ids);
    Ok(())
}

#[tokio::test]
async fn an_undone_play_is_ordered_by_the_mode_picked_since() -> AppResult<()> {
    let (fx, ids) = scattered().await?;
    let replaced = play_over(&fx, ids[2])?;
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;

    queue_restore_replaced(&fx.ctx, replaced).await;

    assert_eq!(play_order(&fx), ids);
    Ok(())
}

/// Out of order is recoverable, and gone is not.
#[tokio::test]
async fn an_undo_that_cant_read_the_library_puts_its_rows_back_as_they_were() -> AppResult<()> {
    let (fx, [first, second, single]) = scattered().await?;
    let replaced = play_over(&fx, single)?;
    pick_mode(&fx.ctx, ShuffleMode::Albums).await?;
    fx.ctx.db.close().await;

    queue_restore_replaced(&fx.ctx, replaced).await;

    assert_eq!(play_order(&fx), [single, second, first]);
    Ok(())
}
