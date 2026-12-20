//! The `.desktop` entry every Linux package ships, rendered to run the binary at a given path: the
//! launcher a tarball install deploys and the entry that starts Tunebirch at login.

use std::path::Path;

use super::launch::StartMode;

const DESKTOP_ENTRY: &str =
    include_str!(concat!("../../../../../packaging/", tunebirch_core::brand_app_id!(), ".desktop"));

/// The command a package puts on `$PATH` and its field code, which each render replaces.
const PACKAGED_EXEC: &str = concat!("Exec=", tunebirch_core::brand_slug!(), " %F");

/// Set `true` in the login entry, to tell it from the launcher a desktop's autostart settings copy
/// in under the same file name once its `Exec=` carries no flag.
pub(super) const LOGIN_MARK: &str = concat!("X-", tunebirch_core::brand_name!(), "-Login");

/// Hands the binary the files it opens, by its path: a tarball install isn't on `$PATH`.
pub(super) fn for_launcher(exe: &Path) -> String {
    let command = quote_exec(&exe.display().to_string());
    DESKTOP_ENTRY.replace(PACKAGED_EXEC, &format!("Exec={command} %F"))
}

/// The login entry for `exe`. `TryExec=` has the session skip it once the binary is gone:
/// removing a system package or deleting an `AppImage` leaves it in the user's config.
pub(super) fn for_login(exe: &Path, start: StartMode) -> String {
    let path = exe.display().to_string();
    let command = start.command_line(quote_exec(&path));
    // A plain string, so a literal backslash takes only the string type's escape.
    let try_exec = path.replace('\\', r"\\");
    DESKTOP_ENTRY
        .replace(PACKAGED_EXEC, &format!("Exec={command}\nTryExec={try_exec}\n{LOGIN_MARK}=true"))
}

/// `Exec=` is parsed with shell-like quoting, so a home directory with a space would split in two.
/// Quoted only when needed, an unquoted command being what the packaged entry ships;
/// `install-linux.sh` makes the same call.
fn quote_exec(command: &str) -> String {
    const RESERVED: &[char] = &[
        ' ', '\t', '\n', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(',
        ')', '`',
    ];

    if !command.contains(RESERVED) {
        return command.to_owned();
    }

    let mut quoted = String::with_capacity(command.len() + 2);
    quoted.push('"');
    for ch in command.chars() {
        match ch {
            // Two layers unescape this, the desktop-entry string type before the shell-like
            // quoting, so a literal backslash owes an escape to each and lands as four.
            '\\' => quoted.push_str(r"\\\\"),
            '"' | '$' | '`' => {
                quoted.push('\\');
                quoted.push(ch);
            }
            _ => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
#[path = "tests/desktop_entry_tests.rs"]
mod tests;
