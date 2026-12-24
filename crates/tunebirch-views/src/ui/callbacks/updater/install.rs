//! `UpdaterUi.install()`: one install at a time, its progress and its end painted on the panel.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, Weak};
use tokio::sync::watch;

use tunebirch_app::services::update_install::run_install;
use tunebirch_app::state::AppState;
use tunebirch_core::error::{AppResult, describe};
use tunebirch_platform::services::platform::install_kind::install_target;
use tunebirch_ui::{AppWindow, UpdaterUi};
use tunebirch_updater::event::UpdaterEvent;
use tunebirch_updater::install::InstallOutcome;

use super::paint::{
    hand_install_back, paint_install_started, paint_restart_needed, report_failure,
};

/// Whether a [`run_install`] is in flight. The UI gates the Install button on
/// `is-installing`, but a toast tap and the Settings button in one tick could still
/// double-spawn. Held through [`InstallGuard`].
static INSTALL_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

/// [`INSTALL_IN_PROGRESS`], released on drop on every exit, a panic included.
struct InstallGuard;

impl InstallGuard {
    /// `None` while another install is in flight, whose download would clobber the same `.new`
    /// sibling.
    fn acquire() -> Option<Self> {
        INSTALL_IN_PROGRESS
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
            .then_some(Self)
    }
}

impl Drop for InstallGuard {
    fn drop(&mut self) {
        INSTALL_IN_PROGRESS.store(false, Ordering::Release);
    }
}

pub(super) fn spawn_install(
    state: AppState,
    weak: Weak<AppWindow>,
    event_tx: watch::Sender<Option<UpdaterEvent>>,
) {
    let Some(guard) = InstallGuard::acquire() else {
        log::info!("updater: install already in progress; ignoring re-trigger");
        return;
    };
    paint_install_started(&weak);
    let runtime = state.runtime.clone();
    runtime.spawn(async move {
        let _guard = guard;

        // Captured *before* `run_install` renames the running binary to
        // `<target>.old`, after which the OS reports the stale path; the respawn in
        // `shutdown::respawn_if_requested` uses this one. `window_chrome::set_respawn_exe`
        // says why the unlinking installs need no capture.
        let install_target = install_target();

        match run_install(&state, progress_painter(weak.clone())).await {
            Ok(Some(InstallOutcome::Installed)) => {
                finish_installed(&weak, &event_tx, &install_target);
            }
            // Neither earns a toast: the user dismissed the elevation prompt, or the release was
            // withdrawn under the click.
            Ok(Some(InstallOutcome::Cancelled) | None) => hand_install_back(&weak),
            Err(e) => {
                log::warn!("updater: install failed ({:?}): {}", e.kind, describe(&e));
                hand_install_back(&weak);
                report_failure(&weak, &event_tx, describe(&e), e.kind);
            }
        }
    });
}

fn progress_painter(weak: Weak<AppWindow>) -> impl Fn(u8) + Send + Sync {
    move |pct: u8| {
        let pct_i = i32::from(pct);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.global::<UpdaterUi>().set_download_progress(pct_i);
        });
    }
}

fn finish_installed(
    weak: &Weak<AppWindow>,
    event_tx: &watch::Sender<Option<UpdaterEvent>>,
    install_target: &AppResult<PathBuf>,
) {
    match install_target {
        Ok(target) => {
            crate::ui::window_chrome::set_respawn_exe(target.clone());
        }
        Err(e) => log::warn!(
            "updater: install_target lookup failed; \
             restart may relaunch the wrong binary: {}",
            describe(&e)
        ),
    }
    paint_restart_needed(weak);
    let _ = event_tx.send(Some(UpdaterEvent::Installed));
}
