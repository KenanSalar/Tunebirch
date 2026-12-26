//! Everything a shortcut can run, with the keys each has out of the box.

use super::press::{Key, Modifiers, Press};
use super::sequence::Sequence;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    PlayPause,
    Previous,
    Next,
    SeekBack,
    SeekForward,
    SeekBackFar,
    SeekForwardFar,
    SeekTo0,
    SeekTo10,
    SeekTo20,
    SeekTo30,
    SeekTo40,
    SeekTo50,
    SeekTo60,
    SeekTo70,
    SeekTo80,
    SeekTo90,
    VolumeUp,
    VolumeDown,
    VolumeUpFine,
    VolumeDownFine,
    Mute,
    Favorite,
    Shuffle,
    Repeat,
    Queue,
    QueueSelectAll,
    QueueRemove,
    Undo,
    NowPlaying,
    Back,
    Forward,
    Search,
    Settings,
    NewPlaylist,
    Sidebar,
    Maximize,
    ShortcutList,
}

impl ShortcutAction {
    pub const ALL: [Self; 38] = [
        Self::PlayPause,
        Self::Previous,
        Self::Next,
        Self::SeekBack,
        Self::SeekForward,
        Self::SeekBackFar,
        Self::SeekForwardFar,
        Self::SeekTo0,
        Self::SeekTo10,
        Self::SeekTo20,
        Self::SeekTo30,
        Self::SeekTo40,
        Self::SeekTo50,
        Self::SeekTo60,
        Self::SeekTo70,
        Self::SeekTo80,
        Self::SeekTo90,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::VolumeUpFine,
        Self::VolumeDownFine,
        Self::Mute,
        Self::Favorite,
        Self::Shuffle,
        Self::Repeat,
        Self::Queue,
        Self::QueueSelectAll,
        Self::QueueRemove,
        Self::Undo,
        Self::NowPlaying,
        Self::Back,
        Self::Forward,
        Self::Search,
        Self::Settings,
        Self::NewPlaylist,
        Self::Sidebar,
        Self::Maximize,
        Self::ShortcutList,
    ];

    /// Whether holding its key keeps it going. The rest are switches and one-way trips, which a held
    /// key would flip back and forth or run again on whatever the first run opened.
    pub fn repeats(self) -> bool {
        matches!(
            self,
            Self::Previous
                | Self::Next
                | Self::SeekBack
                | Self::SeekForward
                | Self::SeekBackFar
                | Self::SeekForwardFar
                | Self::VolumeUp
                | Self::VolumeDown
                | Self::VolumeUpFine
                | Self::VolumeDownFine
        )
    }

    pub fn default_shortcuts(self) -> Vec<Sequence> {
        self.default_presses().into_iter().map(Sequence::from).collect()
    }

    fn default_presses(self) -> Vec<Press> {
        match self {
            Self::PlayPause => vec![bare(Key::Space)],
            Self::Previous => vec![control(Key::Left), typed('p')],
            Self::Next => vec![control(Key::Right), typed('n')],
            Self::SeekBack => vec![bare(Key::Left)],
            Self::SeekForward => vec![bare(Key::Right)],
            Self::SeekBackFar => vec![shift(Key::Left)],
            Self::SeekForwardFar => vec![shift(Key::Right)],
            Self::SeekTo0 => vec![typed('0')],
            Self::SeekTo10 => vec![typed('1')],
            Self::SeekTo20 => vec![typed('2')],
            Self::SeekTo30 => vec![typed('3')],
            Self::SeekTo40 => vec![typed('4')],
            Self::SeekTo50 => vec![typed('5')],
            Self::SeekTo60 => vec![typed('6')],
            Self::SeekTo70 => vec![typed('7')],
            Self::SeekTo80 => vec![typed('8')],
            Self::SeekTo90 => vec![typed('9')],
            Self::VolumeUp => vec![bare(Key::Up)],
            Self::VolumeDown => vec![bare(Key::Down)],
            Self::VolumeUpFine => vec![control(Key::Up)],
            Self::VolumeDownFine => vec![control(Key::Down)],
            Self::Mute => vec![typed('m')],
            Self::Favorite => vec![typed('l')],
            Self::Shuffle => vec![typed('s')],
            Self::Repeat => vec![typed('r')],
            Self::Queue => vec![typed('q')],
            Self::QueueSelectAll => vec![control(Key::Char('a'))],
            // Backspace too, being the key a Mac labels delete.
            Self::QueueRemove => vec![bare(Key::Delete), bare(Key::Backspace)],
            Self::Undo => vec![control(Key::Char('z'))],
            Self::NowPlaying => vec![typed('f')],
            // Option with an arrow moves by words in a Mac's text fields.
            Self::Back if cfg!(target_os = "macos") => vec![control(Key::Char('['))],
            Self::Back => vec![alt(Key::Left)],
            Self::Forward if cfg!(target_os = "macos") => vec![control(Key::Char(']'))],
            Self::Forward => vec![alt(Key::Right)],
            Self::Search => vec![control(Key::Char('f'))],
            Self::Settings => vec![control(Key::Char(','))],
            Self::NewPlaylist => vec![control(Key::Char('n'))],
            Self::Sidebar => vec![control(Key::Char('b'))],
            Self::Maximize => vec![bare(Key::Function(11))],
            Self::ShortcutList => vec![typed('?')],
        }
    }
}

fn bare(key: Key) -> Press {
    Press::new(key, Modifiers::NONE)
}

fn typed(character: char) -> Press {
    bare(Key::Char(character))
}

fn control(key: Key) -> Press {
    Press::new(key, Modifiers::CONTROL)
}

fn alt(key: Key) -> Press {
    Press::new(key, Modifiers::ALT)
}

fn shift(key: Key) -> Press {
    Press::new(key, Modifiers::SHIFT)
}
