use std::path::Path;

use super::{approved, command_for, start_of};
use crate::services::platform::launch::StartMode;

#[test]
fn an_entry_with_no_startup_mark_reads_on() {
    assert!(approved(None), "no mark means no tool ever switched the entry off");
}

/// Marks seen on Windows 11, the format being undocumented. The zeroed `03` keeps a read of any
/// later byte from passing.
#[test]
fn a_startup_mark_reads_off_by_the_low_bit_of_its_first_byte() {
    for (mark, on) in [
        ([0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], true),
        ([0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], true),
        ([0x01, 0x00, 0x00, 0x00, 0x6F, 0xD7, 0x7B, 0x5F, 0x65, 0x17, 0xDC, 0x01], false),
        ([0x03, 0x00, 0x00, 0x00, 0x9A, 0x95, 0x0B, 0x11, 0xE2, 0x8F, 0xDD, 0x01], false),
        ([0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00], false),
    ] {
        assert_eq!(approved(Some(mark.as_slice())), on, "mark {mark:02X?}");
    }
}

/// The MSI installs under `Program Files`, so the shipped path carries a space.
#[test]
fn the_command_quotes_the_program_and_carries_the_flag_only_when_hidden() {
    let exe = Path::new(r"C:\Program Files\Tunebirch\Tunebirch.exe");
    for (start, command) in [
        (StartMode::Shown, r#""C:\Program Files\Tunebirch\Tunebirch.exe""#),
        (StartMode::Hidden, r#""C:\Program Files\Tunebirch\Tunebirch.exe" --hidden"#),
    ] {
        assert_eq!(command_for(exe, start), command, "{start:?}");
    }
}

/// Boot's refresh rewrites the entry in the mode read here, so a misread flips the user's pick.
#[test]
fn a_command_reads_hidden_only_when_it_carries_the_flag() {
    for (command, start) in [
        (r#""C:\Program Files\Tunebirch\Tunebirch.exe""#, StartMode::Shown),
        (r#""C:\Program Files\Tunebirch\Tunebirch.exe" --hidden"#, StartMode::Hidden),
    ] {
        assert_eq!(start_of(command), start, "{command}");
    }
}
