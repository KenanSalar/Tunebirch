//! Every command that changes shuffle. Each holds [`PlaybackContext::shuffle_turn`] through its
//! save too, so two quick presses reach the player and `settings.json` in the same order.

use std::sync::Arc;

use crate::services::settings::mutate_settings;
use crate::state::PlaybackContext;
use tunebirch_core::error::{AppError, AppResult, describe};
use tunebirch_core::player::status::ShuffleMode;
use tunebirch_engine::player::engine::queue::{
    QueueState, ShuffleOrder, TrackAlbums, TrackArtists,
};
use tunebirch_engine::player::engine::state::{lock_state, with_state_emit};
use tunebirch_store::database::queries;

use super::playback::{queueable, start_queue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shuffle {
    enabled: bool,
    mode: ShuffleMode,
}

impl Shuffle {
    fn of(queue: &QueueState) -> Self {
        Self { enabled: queue.shuffle_enabled, mode: queue.shuffle_mode }
    }
}

/// Flips shuffle, on in the mode picked last.
pub async fn toggle(ctx: &PlaybackContext) -> AppResult<()> {
    change(ctx, |now| Shuffle { enabled: !now.enabled, ..now }).await
}

/// Turns shuffle off, or on in the mode picked last.
pub async fn set_enabled(ctx: &PlaybackContext, enabled: bool) -> AppResult<()> {
    change(ctx, |now| Shuffle { enabled, ..now }).await
}

/// Turns shuffle on in `mode`.
pub async fn pick_mode(ctx: &PlaybackContext, mode: ShuffleMode) -> AppResult<()> {
    change(ctx, |_| Shuffle { enabled: true, mode }).await
}

/// Takes shuffle to what `wanted` makes of it. One already there is left alone, a second shuffle
/// throwing away the order the listener is in.
async fn change(ctx: &PlaybackContext, wanted: impl FnOnce(Shuffle) -> Shuffle) -> AppResult<()> {
    let _turn = ctx.shuffle_turn.lock().await;
    let (now, queued) = {
        let s = lock_state(&ctx.player_state);
        (Shuffle::of(&s.queue), s.queue.play_ids())
    };
    let next = wanted(now);
    if next == now {
        return Ok(());
    }

    if next.enabled {
        let order = read_order(ctx, next.mode, &queued).await?;
        with_state_emit(&ctx.player_state, &ctx.sinks, |s| {
            s.shuffle_queue(&order, &mut rand::rng());
        });
    } else {
        with_state_emit(&ctx.player_state, &ctx.sinks, |s| s.queue.unshuffle());
    }
    log::debug!("queue: {next:?}");
    save(ctx, next).await
}

/// Replaces the queue with `track_ids`, shuffled in the mode picked last, from that mode's
/// [`random_start`](ShuffleOrder::random_start). It turns shuffle on where it was off, and does
/// nothing with no ids, a page's Shuffle staying live over a filter that matches nothing.
pub async fn play_shuffled(ctx: &PlaybackContext, track_ids: Vec<i64>) -> AppResult<()> {
    if track_ids.is_empty() {
        return Ok(());
    }
    let queued = queueable(ctx, &track_ids).await?;

    let _turn = ctx.shuffle_turn.lock().await;
    let before = Shuffle::of(&lock_state(&ctx.player_state).queue);
    let order = read_order(ctx, before.mode, &queued).await?;
    let start = order.random_start(&queued, &mut rand::rng()).unwrap_or_default();
    start_queue(ctx, &queued, start, Some(&order)).await?;

    if before.enabled {
        return Ok(());
    }
    save(ctx, Shuffle { enabled: true, ..before }).await
}

/// The order `ids` are shuffled by, `None` while shuffle is off. The caller holds the turn until it
/// has shuffled by it.
pub(super) async fn order_while_on(
    ctx: &PlaybackContext,
    ids: &[i64],
) -> AppResult<Option<ShuffleOrder>> {
    let shuffled_in = lock_state(&ctx.player_state).queue.shuffled_in();
    match shuffled_in {
        Some(mode) => read_order(ctx, mode, ids).await.map(Some),
        None => Ok(None),
    }
}

/// [`order_while_on`] for an undo, which puts its rows back as they were held rather than lose them
/// to a failed read.
pub(super) async fn order_for_undo(ctx: &PlaybackContext, ids: &[i64]) -> Option<ShuffleOrder> {
    order_while_on(ctx, ids).await.unwrap_or_else(|e| {
        log::warn!("queue: undo without shuffling again: {}", describe(&e));
        None
    })
}

/// `mode` with what the library says about `ids`.
async fn read_order(
    ctx: &PlaybackContext,
    mode: ShuffleMode,
    ids: &[i64],
) -> AppResult<ShuffleOrder> {
    Ok(match mode {
        ShuffleMode::AnyOrder => ShuffleOrder::AnyOrder,
        ShuffleMode::SpreadArtists => {
            let credits = queries::track::credited_artists(&ctx.db, ids).await?;
            ShuffleOrder::SpreadArtists(TrackArtists::new(credits))
        }
        ShuffleMode::Albums => {
            let albums = queries::track::albums_in_order(&ctx.db, ids).await?;
            ShuffleOrder::Albums(TrackAlbums::new(albums))
        }
    })
}

async fn save(ctx: &PlaybackContext, shuffle: Shuffle) -> AppResult<()> {
    let paths = Arc::clone(&ctx.paths);
    tokio::task::spawn_blocking(move || {
        mutate_settings(&paths, |s| {
            s.queue.shuffle_enabled = shuffle.enabled;
            s.queue.shuffle_mode = shuffle.mode;
        })
    })
    .await
    .map_err(|e| AppError::io("save shuffle join", e))?
}

#[cfg(test)]
#[path = "tests/shuffle_tests.rs"]
mod tests;
