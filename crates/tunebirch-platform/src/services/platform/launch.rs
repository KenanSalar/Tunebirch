//! A launch's command line: the library files it opens and how its window starts.

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use tunebirch_core::utils::audio_ext::is_library_extension;

/// Starts in the tray without drawing the window.
const HIDDEN_FLAG: &str = "--hidden";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartMode {
    Shown,
    /// In the tray, the window drawn only once something raises it.
    Hidden,
}

impl StartMode {
    pub fn from_args<A: AsRef<OsStr>>(args: impl IntoIterator<Item = A>) -> Self {
        if args.into_iter().any(|arg| arg.as_ref() == HIDDEN_FLAG) {
            Self::Hidden
        } else {
            Self::Shown
        }
    }

    /// The mode a [`Self::command_line`] reads back as.
    pub fn from_command_line(command: &str) -> Self {
        Self::from_args(command.split_whitespace())
    }

    /// `program`, already quoted for its command line, then this mode's flag.
    pub fn command_line(self, mut program: String) -> String {
        match self {
            Self::Shown => program,
            Self::Hidden => {
                program.push(' ');
                program.push_str(HIDDEN_FLAG);
                program
            }
        }
    }
}

pub struct Launch {
    /// Audio and cue sheet paths, made absolute against *this* process's working directory, which
    /// a running copy doesn't share.
    pub files: Vec<PathBuf>,
    pub start: StartMode,
}

impl Launch {
    pub fn from_argv() -> Self {
        Self::from_args(std::env::args_os().skip(1))
    }

    /// The extension filter also drops every flag from the files.
    fn from_args(args: impl IntoIterator<Item = OsString>) -> Self {
        let args: Vec<OsString> = args.into_iter().collect();
        let start = StartMode::from_args(&args);
        let files = args
            .into_iter()
            .map(PathBuf::from)
            .filter(|path| {
                path.extension().and_then(|ext| ext.to_str()).is_some_and(is_library_extension)
            })
            .filter_map(|path| std::path::absolute(path).ok())
            .collect();
        Self { files, start }
    }

    /// Whether a running copy has anything to take from this launch. It raises its window on any
    /// connection, so a hidden launch with no files makes none.
    pub fn forwards(&self) -> bool {
        self.start == StartMode::Shown || !self.files.is_empty()
    }
}

#[cfg(test)]
#[path = "tests/launch_tests.rs"]
mod tests;
