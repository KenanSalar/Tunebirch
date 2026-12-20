use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use super::{Launch, StartMode};

fn launch_from(args: &[&str]) -> Launch {
    Launch::from_args(args.iter().map(OsString::from))
}

#[test]
fn the_hidden_flag_starts_hidden_wherever_it_stands() {
    for (args, start) in [
        (&[][..], StartMode::Shown),
        (&["--hidden"][..], StartMode::Hidden),
        (&["--hidden", "a.flac"][..], StartMode::Hidden),
        (&["a.flac", "--hidden"][..], StartMode::Hidden),
    ] {
        assert_eq!(launch_from(args).start, start, "argv {args:?}");
    }
}

/// Boot's refresh rewrites a login entry in the mode read here, so a misread flips the user's pick.
#[test]
fn a_command_line_reads_hidden_only_when_it_carries_the_flag() {
    for (command, start) in [
        (r#""C:\Program Files\Tunebirch\Tunebirch.exe""#, StartMode::Shown),
        (r#""C:\Program Files\Tunebirch\Tunebirch.exe" --hidden"#, StartMode::Hidden),
    ] {
        assert_eq!(StartMode::from_command_line(command), start, "{command}");
    }
}

/// A flag taken for a file would be handed to a running copy to open, raising its window.
#[test]
fn a_launch_keeps_its_library_files_but_not_the_flag() {
    let launch = launch_from(&["--hidden", "a.flac", "notes.txt", "b.cue"]);

    // Names only: each path is made absolute against the working directory.
    let names: Vec<&OsStr> = launch.files.iter().filter_map(|path| path.file_name()).collect();
    assert_eq!(names, [OsStr::new("a.flac"), OsStr::new("b.cue")]);
}

#[test]
fn a_launch_forwards_unless_it_is_hidden_with_nothing_to_open() {
    let one_file = || vec![PathBuf::from("a.flac")];
    for (start, files, forwards) in [
        (StartMode::Shown, Vec::new(), true),
        (StartMode::Shown, one_file(), true),
        (StartMode::Hidden, one_file(), true),
        (StartMode::Hidden, Vec::new(), false),
    ] {
        let file_count = files.len();
        let launch = Launch { files, start };
        assert_eq!(launch.forwards(), forwards, "{start:?} with {file_count} file(s)");
    }
}
