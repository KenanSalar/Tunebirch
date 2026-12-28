//! Everything a shortcut can run, with the keys each has out of the box.

use super::press::{Key, Modifiers, Press};
use super::sequence::Sequence;

/// What the actions are listed under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutGroup {
    Playback,
    Seeking,
    Volume,
    Lists,
    Navigation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    Pick,
    SelectAll,
    Remove,
    Undo,
    Queue,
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
    /// In the order a group lists them.
    pub const ALL: [Self; 39] = [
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
        Self::Pick,
        Self::SelectAll,
        Self::Remove,
        Self::Undo,
        Self::Queue,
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

    pub fn group(self) -> ShortcutGroup {
        match self {
            Self::PlayPause
            | Self::Previous
            | Self::Next
            | Self::Favorite
            | Self::Shuffle
            | Self::Repeat => ShortcutGroup::Playback,
            Self::SeekBack
            | Self::SeekForward
            | Self::SeekBackFar
            | Self::SeekForwardFar
            | Self::SeekTo0
            | Self::SeekTo10
            | Self::SeekTo20
            | Self::SeekTo30
            | Self::SeekTo40
            | Self::SeekTo50
            | Self::SeekTo60
            | Self::SeekTo70
            | Self::SeekTo80
            | Self::SeekTo90 => ShortcutGroup::Seeking,
            Self::VolumeUp
            | Self::VolumeDown
            | Self::VolumeUpFine
            | Self::VolumeDownFine
            | Self::Mute => ShortcutGroup::Volume,
            Self::Pick | Self::SelectAll | Self::Remove => ShortcutGroup::Lists,
            Self::Undo
            | Self::Queue
            | Self::NowPlaying
            | Self::Back
            | Self::Forward
            | Self::Search
            | Self::Settings
            | Self::NewPlaylist
            | Self::Sidebar
            | Self::Maximize
            | Self::ShortcutList => ShortcutGroup::Navigation,
        }
    }

    /// What `settings.json` keeps the action's keys under.
    pub fn key(self) -> &'static str {
        match self {
            Self::PlayPause => "play_pause",
            Self::Previous => "previous",
            Self::Next => "next",
            Self::SeekBack => "seek_back",
            Self::SeekForward => "seek_forward",
            Self::SeekBackFar => "seek_back_far",
            Self::SeekForwardFar => "seek_forward_far",
            Self::SeekTo0 => "seek_to_0",
            Self::SeekTo10 => "seek_to_10",
            Self::SeekTo20 => "seek_to_20",
            Self::SeekTo30 => "seek_to_30",
            Self::SeekTo40 => "seek_to_40",
            Self::SeekTo50 => "seek_to_50",
            Self::SeekTo60 => "seek_to_60",
            Self::SeekTo70 => "seek_to_70",
            Self::SeekTo80 => "seek_to_80",
            Self::SeekTo90 => "seek_to_90",
            Self::VolumeUp => "volume_up",
            Self::VolumeDown => "volume_down",
            Self::VolumeUpFine => "volume_up_fine",
            Self::VolumeDownFine => "volume_down_fine",
            Self::Mute => "mute",
            Self::Favorite => "favorite",
            Self::Shuffle => "shuffle",
            Self::Repeat => "repeat",
            Self::Pick => "pick",
            Self::SelectAll => "select_all",
            Self::Remove => "remove",
            Self::Undo => "undo",
            Self::Queue => "queue",
            Self::NowPlaying => "now_playing",
            Self::Back => "back",
            Self::Forward => "forward",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::NewPlaylist => "new_playlist",
            Self::Sidebar => "sidebar",
            Self::Maximize => "maximize",
            Self::ShortcutList => "shortcut_list",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.key() == key)
    }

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
            // Control there too, Cmd with Space opening Spotlight.
            Self::Pick if cfg!(target_os = "macos") => vec![meta(Key::Space)],
            Self::Pick => vec![control(Key::Space)],
            Self::SelectAll => vec![control(Key::Char('a'))],
            // Backspace too, being the key a Mac labels delete.
            Self::Remove => vec![bare(Key::Delete), bare(Key::Backspace)],
            Self::Undo => vec![control(Key::Char('z'))],
            Self::Queue => vec![typed('q')],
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

fn meta(key: Key) -> Press {
    Press::new(key, Modifiers::META)
}

fn shift(key: Key) -> Press {
    Press::new(key, Modifiers::SHIFT)
}

#[cfg(test)]
#[path = "tests/action_tests.rs"]
mod tests;
