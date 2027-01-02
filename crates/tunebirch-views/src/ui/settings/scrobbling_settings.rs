//! The Scrobbling card and its two login dialogs. The rows are seeded from
//! `ScrobbleService::status()` and kept current by a `watch<ScrobbleStatus>` subscriber, so an
//! auto-disconnect, which the submitter reports by clearing an invalid credential, flips the row
//! live. Each sign-in runs on the service, off the UI thread, and leaves the repaint to that watch.
//!
//! A keyless build shows Last.fm as not configured and never opens its dialog, so
//! `lastfm-open-auth` / `lastfm-finish` return early on the missing keys.

use std::sync::Arc;

use async_compat::Compat;
use slint::{ComponentHandle, SharedString};

use crate::ui::launcher;
use crate::ui::util::opt_shared;
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_core::config::Paths;
use tunebirch_core::entities::integrations::ScrobbleFlags;
use tunebirch_core::error::{AppError, describe};
use tunebirch_core::utils::toast::{self, ToastKind};
use tunebirch_integrations::services::integrations::scrobble::{
    LASTFM_LOVES_ACCEPTED, LastfmApproval, LoginError, LoveTarget, ScrobbleService, ScrobbleStatus,
    lastfm_configured,
};
use tunebirch_ui::{AppWindow, Dialog, ScrobbleUi, Settings};

/// The one writer of each service's rows, for the seed and every status change.
fn paint_status(ui: &AppWindow, status: &ScrobbleStatus) {
    let g = ui.global::<Settings>();
    g.set_scrobble_lastfm_connected(status.lastfm.connected);
    g.set_scrobble_lastfm_username(opt_shared(status.lastfm.username.as_deref()));
    g.set_scrobble_lastfm_enabled(status.lastfm.enabled);
    g.set_scrobble_listenbrainz_connected(status.listenbrainz.connected);
    g.set_scrobble_listenbrainz_username(opt_shared(status.listenbrainz.username.as_deref()));
    g.set_scrobble_listenbrainz_enabled(status.listenbrainz.enabled);
    g.set_scrobble_lastfm_love(LASTFM_LOVES_ACCEPTED && status.lastfm.love_enabled);
    g.set_scrobble_listenbrainz_love(status.listenbrainz.love_enabled);
}

/// The flags as they stand, so one toggle can move without clobbering the others, the service
/// taking only a whole `ScrobbleFlags`.
fn current_flags(service: &ScrobbleService) -> ScrobbleFlags {
    let s = service.status();
    ScrobbleFlags {
        lastfm_enabled: s.lastfm.enabled,
        listenbrainz_enabled: s.listenbrainz.enabled,
        lastfm_love_enabled: s.lastfm.love_enabled,
        listenbrainz_love_enabled: s.listenbrainz.love_enabled,
    }
}

/// Loves the existing favorites on `target`. `backfill_loves` gates itself on the provider's love
/// toggle, so a toggle turning on and a connect both fire it unconditionally.
fn spawn_love_backfill(state: &AppState, target: LoveTarget) {
    let rt = state.runtime.clone();
    let state = state.clone();
    rt.spawn(async move {
        library::favorites::backfill_loves(&state, target).await;
    });
}

/// One toggle's handler: the field flipped in a fresh flags snapshot and applied synchronously,
/// so the detector and the submitter see it at once, `on_enable` run, then persisted.
/// `set_flags` publishes the status, so the row repaints with it.
fn scrobble_toggle_binding(
    state: &AppState,
    label: &'static str,
    set_field: fn(&mut ScrobbleFlags, bool),
    persist: fn(&Paths, bool) -> Result<(), AppError>,
    on_enable: Option<fn(&AppState)>,
) -> impl FnMut(bool) + 'static {
    let state = state.clone();
    move |on| {
        let mut flags = current_flags(&state.scrobble);
        set_field(&mut flags, on);
        state.scrobble.set_flags(flags);
        if on && let Some(effect) = on_enable {
            effect(&state);
        }
        state.persist_blocking(label, move |paths| persist(paths, on));
    }
}

fn enable_lastfm_love(state: &AppState) {
    spawn_love_backfill(state, LoveTarget::Lastfm);
}

fn enable_listenbrainz_love(state: &AppState) {
    spawn_love_backfill(state, LoveTarget::ListenBrainz);
}

/// A disconnect: the provider's stored credential cleared off the UI thread, a failure toasted.
/// Clearing persists and publishes the status, which repaints the row. `disconnect` takes an
/// owned `Arc<ScrobbleService>` so the future owns everything it awaits.
fn spawn_disconnect<F, Fut>(
    state: &AppState,
    target: LoveTarget,
    disconnect: F,
) -> impl Fn() + 'static
where
    F: Fn(Arc<ScrobbleService>) -> Fut + Clone + Send + 'static,
    Fut: std::future::Future<Output = Result<(), AppError>> + Send + 'static,
{
    let state = state.clone();
    move || {
        let rt = state.runtime.clone();
        let scrobble = state.scrobble.clone();
        let disconnect = disconnect.clone();
        rt.spawn(async move {
            if let Err(e) = disconnect(scrobble).await {
                let provider = target.name();
                log::warn!("{provider} disconnect: {}", describe(&e));
                toast::notify(ToastKind::OperationFailed, format!("{provider}: {}", describe(&e)));
            }
        });
    }
}

fn begin_busy(weak: &slint::Weak<AppWindow>) {
    if let Some(ui) = weak.upgrade() {
        let su = ui.global::<ScrobbleUi>();
        su.set_busy(true);
        su.set_error(SharedString::new());
    }
}

/// A connect landed: the existing favorites go to the new provider and the dialog closes.
fn finish_connected(weak: &slint::Weak<AppWindow>, state: &AppState, target: LoveTarget) {
    spawn_love_backfill(state, target);
    let _ = weak.upgrade_in_event_loop(|ui| {
        ui.global::<ScrobbleUi>().set_busy(false);
        ui.global::<Dialog>().set_open(false);
    });
}

pub fn install_scrobbling(ui: &AppWindow, state: &AppState) {
    let settings = ui.global::<Settings>();
    settings.set_scrobble_lastfm_configured(lastfm_configured());
    settings.set_scrobble_lastfm_loves_accepted(LASTFM_LOVES_ACCEPTED);

    // Subscribed ahead of the seed, so a change between the two still wakes `changed()`.
    let mut rx = state.scrobble.subscribe_status();
    paint_status(ui, &state.scrobble.status());
    {
        let weak = ui.as_weak();
        let _ = slint::spawn_local(Compat::new(async move {
            loop {
                if rx.changed().await.is_err() {
                    break;
                }
                let snapshot = rx.borrow_and_update().clone();
                let Some(ui) = weak.upgrade() else { break };
                paint_status(&ui, &snapshot);
            }
        }));
    }

    wire_enable_toggles(ui, state);
    wire_disconnect(ui, state);
    wire_login_flows(ui, state);
}

fn wire_enable_toggles(ui: &AppWindow, state: &AppState) {
    let settings = ui.global::<Settings>();

    settings.on_scrobble_lastfm_enabled_changed(scrobble_toggle_binding(
        state,
        "persist scrobble lastfm_enabled",
        |f, on| f.lastfm_enabled = on,
        library::settings::set_scrobble_lastfm_enabled,
        None,
    ));
    settings.on_scrobble_listenbrainz_enabled_changed(scrobble_toggle_binding(
        state,
        "persist scrobble listenbrainz_enabled",
        |f, on| f.listenbrainz_enabled = on,
        library::settings::set_scrobble_listenbrainz_enabled,
        None,
    ));
    settings.on_scrobble_lastfm_love_changed(scrobble_toggle_binding(
        state,
        "persist scrobble lastfm_love",
        |f, on| f.lastfm_love_enabled = on,
        library::settings::set_scrobble_lastfm_love_enabled,
        Some(enable_lastfm_love),
    ));
    settings.on_scrobble_listenbrainz_love_changed(scrobble_toggle_binding(
        state,
        "persist scrobble listenbrainz_love",
        |f, on| f.listenbrainz_love_enabled = on,
        library::settings::set_scrobble_listenbrainz_love_enabled,
        Some(enable_listenbrainz_love),
    ));
}

fn wire_disconnect(ui: &AppWindow, state: &AppState) {
    let settings = ui.global::<Settings>();

    settings.on_scrobble_lastfm_disconnect(spawn_disconnect(
        state,
        LoveTarget::Lastfm,
        |s: Arc<ScrobbleService>| async move { s.set_lastfm_credentials(None).await },
    ));
    settings.on_scrobble_listenbrainz_disconnect(spawn_disconnect(
        state,
        LoveTarget::ListenBrainz,
        |s: Arc<ScrobbleService>| async move { s.set_listenbrainz_credentials(None).await },
    ));
}

/// The three login callbacks. On success the credential setter persists and publishes, which
/// repaints the row, and the dialog closes; a failure shows inline and leaves it open.
fn wire_login_flows(ui: &AppWindow, state: &AppState) {
    wire_listenbrainz_verify(ui, state);
    wire_lastfm_open_auth(ui, state);
    wire_lastfm_finish(ui, state);
}

/// `ListenBrainz`: validate a pasted token.
fn wire_listenbrainz_verify(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    let weak = ui.as_weak();
    ui.global::<ScrobbleUi>().on_listenbrainz_verify(move |token| {
        let token = token.trim().to_owned();
        if token.is_empty() {
            return;
        }
        begin_busy(&weak);
        let rt = state.runtime.clone();
        let state = state.clone();
        let weak = weak.clone();
        rt.spawn(async move {
            let outcome = state.scrobble.connect_listenbrainz(token).await;
            settle_login(&weak, &state, LoveTarget::ListenBrainz, outcome);
        });
    });
}

/// Last.fm step 0: fetch a token + open the approval page.
fn wire_lastfm_open_auth(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    let weak = ui.as_weak();
    ui.global::<ScrobbleUi>().on_lastfm_open_auth(move || {
        if !lastfm_configured() {
            return;
        }
        begin_busy(&weak);
        let rt = state.runtime.clone();
        let state = state.clone();
        let weak = weak.clone();
        rt.spawn(async move {
            match state.scrobble.begin_lastfm_login().await {
                Ok(LastfmApproval { token, page }) => {
                    launcher::open_target(page, "Last.fm auth").await;
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        let su = ui.global::<ScrobbleUi>();
                        su.set_lastfm_token(token.into());
                        su.set_lastfm_step(1);
                        su.set_busy(false);
                    });
                }
                Err(e) => login_failed(&weak, LoveTarget::Lastfm, e),
            }
        });
    });
}

/// Last.fm step 1: exchange the approved token for a session.
fn wire_lastfm_finish(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    let weak = ui.as_weak();
    ui.global::<ScrobbleUi>().on_lastfm_finish(move |token| {
        if !lastfm_configured() {
            return;
        }
        let token = token.to_string();
        if token.is_empty() {
            return;
        }
        begin_busy(&weak);
        let rt = state.runtime.clone();
        let state = state.clone();
        let weak = weak.clone();
        rt.spawn(async move {
            let outcome = state.scrobble.finish_lastfm_login(&token).await;
            settle_login(&weak, &state, LoveTarget::Lastfm, outcome);
        });
    });
}

fn settle_login(
    weak: &slint::Weak<AppWindow>,
    state: &AppState,
    target: LoveTarget,
    outcome: Result<(), LoginError>,
) {
    match outcome {
        Ok(()) => finish_connected(weak, state, target),
        Err(e) => login_failed(weak, target, e),
    }
}

/// Shows `error` inline and leaves the dialog open for another try. An unreachable service and a
/// failed save are toasted too, their inline lines leaving out the cause.
fn login_failed(weak: &slint::Weak<AppWindow>, target: LoveTarget, error: LoginError) {
    let provider = target.name();
    let reason = describe(&error);
    if matches!(error, LoginError::NotSaved(_)) {
        log::warn!("{provider} connect: save failed: {reason}");
    } else {
        log::info!("{provider} connect failed: {reason}");
    }
    if matches!(error, LoginError::Unreachable(_) | LoginError::NotSaved(_)) {
        toast::notify(ToastKind::OperationFailed, format!("{provider}: {reason}"));
    }

    let _ = weak.upgrade_in_event_loop(move |ui| {
        let su = ui.global::<ScrobbleUi>();
        let message = match error {
            LoginError::InvalidToken => su.invoke_err_invalid_token(),
            LoginError::NotApproved(_) => su.invoke_err_not_authorized(),
            LoginError::Unreachable(_) => su.invoke_err_network(),
            LoginError::NotSaved(_) => su.invoke_err_save_failed(),
        };
        su.set_error(message);
        su.set_busy(false);
    });
}
