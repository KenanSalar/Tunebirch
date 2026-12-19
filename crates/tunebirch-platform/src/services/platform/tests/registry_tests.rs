use std::io;
use std::process::Command;

use super::{
    FIRST_READ_SIZE, delete_user_value, nul_terminated_wide, read_user_binary, read_user_dword,
    read_user_string, set_user_string,
};

const MISSING_KEY: &str = r"Software\Tunebirch-tests\no-such-key";

/// A key of one test's own under `HKEY_CURRENT_USER`, deleted with its values on drop. `reg.exe`
/// arranges and removes it, leaning neither on the code under test nor on `unsafe`.
struct ScratchKey {
    sub_key: String,
}

impl ScratchKey {
    /// Named for the process as well as the case, so a second test run on the account can't collide.
    fn new(case: &str) -> io::Result<Self> {
        let key =
            Self { sub_key: format!(r"Software\Tunebirch-tests-{}-{case}", std::process::id()) };
        reg(&["add", &key.path(), "/f"])?;
        Ok(key)
    }

    fn add(&self, name: &str, kind: &str, data: &str) -> io::Result<()> {
        reg(&["add", &self.path(), "/v", name, "/t", kind, "/d", data, "/f"])
    }

    fn path(&self) -> String {
        format!(r"HKCU\{}", self.sub_key)
    }
}

impl Drop for ScratchKey {
    fn drop(&mut self) {
        // A failed delete leaves the key behind but changes no test's outcome.
        let _ = reg(&["delete", &self.path(), "/f"]);
    }
}

fn reg(args: &[&str]) -> io::Result<()> {
    let output = Command::new("reg").args(args).output()?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(io::Error::other(format!("reg {}: {}", args.join(" "), stderr.trim())))
}

/// `RegGetValueW` reads a name up to its NUL, so a buffer without one runs on into whatever memory
/// follows it.
#[test]
fn a_name_reaches_the_api_nul_terminated() {
    assert_eq!(nul_terminated_wide("Ab"), [u16::from(b'A'), u16::from(b'b'), 0]);
}

/// The `None` both callers fail open on.
#[test]
fn a_missing_key_reads_as_none() {
    assert_eq!(read_user_dword(MISSING_KEY, "no-such-value"), None);
}

/// 127 characters and the NUL fill the first read exactly, and 128 take the retry: a login entry's
/// command line in a deep enough install folder.
#[test]
fn a_string_reads_back_whole_either_side_of_the_first_read() -> io::Result<()> {
    assert_eq!(FIRST_READ_SIZE, 256, "the rows below straddle a 256-byte first read");
    let key = ScratchKey::new("string-sizes")?;

    for length in [126, 127, 128] {
        let name = length.to_string();
        let value = "a".repeat(length);
        set_user_string(&key.sub_key, &name, &value)?;

        assert_eq!(read_user_string(&key.sub_key, &name), Some(value), "{length} characters");
    }
    Ok(())
}

/// How the Windows app mode and the accent a window border takes are read.
#[test]
fn a_dword_reads_back_as_its_value() -> io::Result<()> {
    let key = ScratchKey::new("dword")?;
    key.add("value", "REG_DWORD", "0x12345678")?;

    assert_eq!(read_user_dword(&key.sub_key, "value"), Some(0x1234_5678));
    Ok(())
}

/// A `StartupApproved` mark as Task Manager writes one: its flags, then when it was switched.
#[test]
fn a_binary_value_reads_back_byte_for_byte() -> io::Result<()> {
    let key = ScratchKey::new("binary")?;
    key.add("mark", "REG_BINARY", "030000009A950B11E28FDD01")?;

    assert_eq!(
        read_user_binary(&key.sub_key, "mark"),
        Some(vec![0x03, 0x00, 0x00, 0x00, 0x9A, 0x95, 0x0B, 0x11, 0xE2, 0x8F, 0xDD, 0x01])
    );
    Ok(())
}

/// What the Start at Login switch shows after turning it off is this read.
#[test]
fn a_deleted_value_reads_as_none() -> io::Result<()> {
    let key = ScratchKey::new("deleted")?;
    key.add("entry", "REG_SZ", "command")?;

    delete_user_value(&key.sub_key, "entry")?;

    assert_eq!(read_user_string(&key.sub_key, "entry"), None);
    Ok(())
}

/// Turning the switch on clears a startup mark, which an entry nobody switched off doesn't have.
#[test]
fn deleting_a_value_never_written_succeeds() -> io::Result<()> {
    let key = ScratchKey::new("never-written")?;

    let deleted = delete_user_value(&key.sub_key, "absent");

    assert!(deleted.is_ok(), "{deleted:?}");
    Ok(())
}

/// `StartupApproved\Run` is Explorer's key rather than Tunebirch's, so clearing a mark can't count
/// on it existing.
#[test]
fn deleting_under_a_missing_key_succeeds() {
    let deleted = delete_user_value(MISSING_KEY, "no-such-value");

    assert!(deleted.is_ok(), "{deleted:?}");
}
