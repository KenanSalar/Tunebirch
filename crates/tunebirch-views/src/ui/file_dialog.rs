//! Opening a native file dialog against the main window. A parentless `rfd` dialog is
//! indistinguishable from a correct one on Linux, the XDG portal parenting OS-side, and opens
//! *behind* the window on Windows and macOS, hence one helper.

use slint::ComponentHandle;

use tunebirch_ui::AppWindow;

/// A native dialog parented to the main window, titled `title`. Chain the rest at the call
/// site.
///
/// **Call from the UI thread**: `Weak::upgrade` is UI-thread-only, and on Linux so is the
/// portal-backed dialog. A dropped window builds the dialog unparented. `set_parent` only stashes
/// the raw handles, so the strong handle taken here may drop as soon as this returns.
// `disallowed_methods` is here for `set_parent` alone, so deleting that call leaves it stale.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the one place that builds a dialog, and it parents it"
)]
pub fn parented(weak: &slint::Weak<AppWindow>, title: &str) -> rfd::AsyncFileDialog {
    let dialog = rfd::AsyncFileDialog::new().set_title(title);
    match weak.upgrade() {
        Some(ui) => dialog.set_parent(&ui.window().window_handle()),
        None => dialog,
    }
}
