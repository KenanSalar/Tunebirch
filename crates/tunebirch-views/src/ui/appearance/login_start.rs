//! The Start at Login switch. It shows the login entry as read back, never as last asked for: the
//! entry is the setting, and another tool can switch it off while Tunebirch runs.

use std::cell::Cell;

use slint::ComponentHandle;
use tokio::runtime::Handle;

use tunebirch_app::state::AppState;
use tunebirch_core::error::{AppError, AppResult, describe};
use tunebirch_core::utils::toast::{self, ToastKind};
use tunebirch_platform::services::platform::launch::StartMode;
use tunebirch_platform::services::platform::login_entry;
use tunebirch_ui::{AppWindow, Settings};

use crate::ui::landing::spawn_landing;

/// Numbers each read as it runs, and is held across a write and its read-back, so no read runs
/// between the two.
static READS: parking_lot::Mutex<u64> = parking_lot::Mutex::new(0);

thread_local! {
    /// The read the switch shows, so one that ran earlier and lands later moves nothing.
    static SHOWN: Cell<u64> = const { Cell::new(0) };
}

pub(super) fn wire(ui: &AppWindow, state: &AppState) {
    ui.global::<Settings>().set_start_at_login_supported(login_entry::SUPPORTED);
    if !login_entry::SUPPORTED {
        return;
    }
    let weak = ui.as_weak();
    let runtime = state.runtime.clone();
    ui.global::<Settings>().on_start_at_login_changed(move |on| {
        let Some(ui) = weak.upgrade() else { return };
        land_read_back(&ui, &runtime, move || {
            let written =
                if on { login_entry::enable(StartMode::Hidden) } else { login_entry::disable() };
            if let Err(e) = written {
                log::warn!("login_entry: write failed: {}", describe(&e));
                toast::notify(ToastKind::OperationFailed, describe(&e));
            }
            login_entry::read()
        });
    });
    reread(ui, &state.runtime);
}

/// For the focus arm, so an entry another tool switched shows without a restart.
pub(crate) fn reread(ui: &AppWindow, runtime: &Handle) {
    if login_entry::SUPPORTED {
        land_read_back(ui, runtime, login_entry::read);
    }
}

/// Runs `read` off the UI thread and moves the switch to its answer.
fn land_read_back(
    ui: &AppWindow,
    runtime: &Handle,
    read: impl FnOnce() -> AppResult<Option<StartMode>> + Send + 'static,
) {
    let work = async move {
        tokio::task::spawn_blocking(move || {
            let mut reads = READS.lock();
            *reads += 1;
            (*reads, read())
        })
        .await
        .map_err(|e| AppError::io("login entry task", e))
    };
    let weak = ui.as_weak();
    spawn_landing(runtime, "login entry", work, move |answer| {
        let (number, read) = match answer {
            Some(Ok(numbered)) => numbered,
            Some(Err(e)) => {
                log::warn!("login_entry: {}", describe(&e));
                return;
            }
            // `spawn_landing` has logged a task that didn't finish.
            None => return,
        };
        if number <= SHOWN.get() {
            return;
        }
        SHOWN.set(number);
        let Some(ui) = weak.upgrade() else { return };
        match read {
            Ok(start) => ui.global::<Settings>().set_start_at_login(start.is_some()),
            Err(e) => log::warn!("login_entry: read failed: {}", describe(&e)),
        }
    });
}
