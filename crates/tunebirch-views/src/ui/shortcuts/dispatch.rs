//! Slint's key events in, `ShortcutActions.run` out, with the timer behind a two-press shortcut.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use slint::language::{KeyEvent, KeyboardModifiers};
use slint::platform::Key as SlintKey;
use slint::{ComponentHandle, Timer, TimerMode, Weak};

use super::letter;
use tunebirch_core::shortcuts::action::ShortcutAction;
use tunebirch_core::shortcuts::keymap::Keymap;
use tunebirch_core::shortcuts::press::{Key, Modifiers, Press};
use tunebirch_core::shortcuts::resolver::{Followed, Resolved, Resolver, SEQUENCE_WAIT};
use tunebirch_ui::{AppWindow, ShortcutAction as SlintAction, ShortcutActions};

/// Where Slint spells the arrow, function and navigation keys.
const PRIVATE_KEYS: std::ops::RangeInclusive<char> = '\u{F700}'..='\u{F7FF}';

const NAMED_KEYS: [(SlintKey, Key); 16] = [
    (SlintKey::Space, Key::Space),
    (SlintKey::Return, Key::Enter),
    (SlintKey::Tab, Key::Tab),
    (SlintKey::Escape, Key::Escape),
    (SlintKey::Backspace, Key::Backspace),
    (SlintKey::Delete, Key::Delete),
    (SlintKey::Insert, Key::Insert),
    (SlintKey::Home, Key::Home),
    (SlintKey::End, Key::End),
    (SlintKey::PageUp, Key::PageUp),
    (SlintKey::PageDown, Key::PageDown),
    (SlintKey::UpArrow, Key::Up),
    (SlintKey::DownArrow, Key::Down),
    (SlintKey::LeftArrow, Key::Left),
    (SlintKey::RightArrow, Key::Right),
    (SlintKey::Menu, Key::Menu),
];

pub(super) struct Dispatcher {
    app: Weak<AppWindow>,
    keymap: Keymap,
    /// Borrowed for the lookup alone, never while an action runs.
    resolver: RefCell<Resolver>,
    wait: Timer,
    /// Whether the last press that wasn't a repeat was used.
    press_used: Cell<bool>,
}

impl Dispatcher {
    pub(super) fn new(app: Weak<AppWindow>) -> Self {
        Self {
            app,
            keymap: Keymap::default(),
            resolver: RefCell::default(),
            wait: Timer::default(),
            press_used: Cell::new(false),
        }
    }

    /// Answers a press ahead of the focused item: the one after a waiting press, and one that runs
    /// over a text field.
    pub(super) fn capture(self: &Rc<Self>, event: &KeyEvent) -> bool {
        let Some(press) = press_of(event) else { return false };
        let waiting = self.resolver.borrow().is_waiting();
        // While it waits, a repeat is the waiting key still held, which is no second press.
        if waiting && event.repeat {
            return true;
        }
        if waiting && press.key() == Key::Escape {
            self.stop_waiting();
            return true;
        }
        if waiting && self.completes_a_pair(press) {
            return true;
        }
        runs_over_a_field(press) && self.resolve(press, event.repeat)
    }

    /// Answers a press the focused item left, less those [`Self::capture`] has answered already.
    pub(super) fn press(self: &Rc<Self>, event: &KeyEvent) -> bool {
        press_of(event)
            .is_some_and(|press| !runs_over_a_field(press) && self.resolve(press, event.repeat))
    }

    pub(super) fn stop_waiting(&self) {
        self.wait.stop();
        self.resolver.borrow_mut().cancel();
    }

    /// Ends the wait, running the pair `press` completes or else the waiting press alone, and answers
    /// whether it was the pair.
    fn completes_a_pair(&self, press: Press) -> bool {
        self.wait.stop();
        let followed = self.resolver.borrow_mut().follow(&self.keymap, press);
        match followed {
            Followed::Completed(action) => {
                self.run(action);
                true
            }
            Followed::Apart(alone) => {
                if let Some(action) = alone {
                    self.run(action);
                }
                false
            }
        }
    }

    fn resolve(self: &Rc<Self>, press: Press, repeat: bool) -> bool {
        if repeat {
            return self.resolve_held(press);
        }
        let resolved = self.resolver.borrow_mut().press(&self.keymap, press);
        let used = match resolved {
            Resolved::Unbound => false,
            Resolved::Run(action) => self.run(action),
            Resolved::Waiting => {
                self.start_waiting();
                true
            }
        };
        self.press_used.set(used);
        used
    }

    /// A held key whose action doesn't repeat is used wherever its press was, or the field that press
    /// ran over would take the rest.
    fn resolve_held(&self, press: Press) -> bool {
        match self.keymap.action_for(press.into()) {
            Some(action) if action.repeats() => self.run(action),
            _ => self.press_used.get(),
        }
    }

    fn start_waiting(self: &Rc<Self>) {
        let dispatcher = Rc::downgrade(self);
        self.wait.start(TimerMode::SingleShot, SEQUENCE_WAIT, move || {
            let Some(dispatcher) = dispatcher.upgrade() else { return };
            let alone = dispatcher.resolver.borrow_mut().expire(&dispatcher.keymap);
            if let Some(action) = alone {
                dispatcher.run(action);
            }
        });
    }

    fn run(&self, action: ShortcutAction) -> bool {
        self.app
            .upgrade()
            .is_some_and(|ui| ui.global::<ShortcutActions>().invoke_run(slint_action(action)))
    }
}

/// Nobody types with Alt, so its shortcuts run over a text field too, except on macOS, where Option
/// types.
fn runs_over_a_field(press: Press) -> bool {
    !cfg!(target_os = "macos") && press.modifiers().contains(Modifiers::ALT)
}

/// `None` for a modifier on its own and for a key no shortcut can name.
fn press_of(event: &KeyEvent) -> Option<Press> {
    let mut characters = event.text.chars();
    let typed = characters.next().filter(|_| characters.next().is_none())?;
    let key = named_key(typed).or_else(|| typed_key(typed, event.modifiers.alt))?;
    Some(Press::new(key, held(event.modifiers)))
}

fn named_key(typed: char) -> Option<Key> {
    let first_function_key = char::from(SlintKey::F1);
    if (first_function_key..=char::from(SlintKey::F24)).contains(&typed) {
        let number = u32::from(typed) - u32::from(first_function_key) + 1;
        return u8::try_from(number).ok().map(Key::Function);
    }
    NAMED_KEYS.iter().find(|(slint_key, _)| char::from(*slint_key) == typed).map(|(_, key)| *key)
}

fn typed_key(typed: char, alt_held: bool) -> Option<Key> {
    // Slint spells the modifiers as control characters.
    let types_nothing = typed.is_control() || PRIVATE_KEYS.contains(&typed);
    (!types_nothing).then(|| Key::Char(letter::counts_as(typed, alt_held)))
}

fn held(modifiers: KeyboardModifiers) -> Modifiers {
    [
        (modifiers.control, Modifiers::CONTROL),
        (modifiers.alt, Modifiers::ALT),
        (modifiers.shift, Modifiers::SHIFT),
        (modifiers.meta, Modifiers::META),
    ]
    .into_iter()
    .filter(|(is_held, _)| *is_held)
    .fold(Modifiers::NONE, |all, (_, modifier)| all.with(modifier))
}

fn slint_action(action: ShortcutAction) -> SlintAction {
    match action {
        ShortcutAction::PlayPause => SlintAction::PlayPause,
        ShortcutAction::Previous => SlintAction::Previous,
        ShortcutAction::Next => SlintAction::Next,
        ShortcutAction::SeekBack => SlintAction::SeekBack,
        ShortcutAction::SeekForward => SlintAction::SeekForward,
        ShortcutAction::SeekBackFar => SlintAction::SeekBackFar,
        ShortcutAction::SeekForwardFar => SlintAction::SeekForwardFar,
        ShortcutAction::SeekTo0 => SlintAction::SeekTo0,
        ShortcutAction::SeekTo10 => SlintAction::SeekTo10,
        ShortcutAction::SeekTo20 => SlintAction::SeekTo20,
        ShortcutAction::SeekTo30 => SlintAction::SeekTo30,
        ShortcutAction::SeekTo40 => SlintAction::SeekTo40,
        ShortcutAction::SeekTo50 => SlintAction::SeekTo50,
        ShortcutAction::SeekTo60 => SlintAction::SeekTo60,
        ShortcutAction::SeekTo70 => SlintAction::SeekTo70,
        ShortcutAction::SeekTo80 => SlintAction::SeekTo80,
        ShortcutAction::SeekTo90 => SlintAction::SeekTo90,
        ShortcutAction::VolumeUp => SlintAction::VolumeUp,
        ShortcutAction::VolumeDown => SlintAction::VolumeDown,
        ShortcutAction::VolumeUpFine => SlintAction::VolumeUpFine,
        ShortcutAction::VolumeDownFine => SlintAction::VolumeDownFine,
        ShortcutAction::Mute => SlintAction::Mute,
        ShortcutAction::Favorite => SlintAction::Favorite,
        ShortcutAction::Shuffle => SlintAction::Shuffle,
        ShortcutAction::Repeat => SlintAction::Repeat,
        ShortcutAction::Queue => SlintAction::Queue,
        ShortcutAction::QueueSelectAll => SlintAction::QueueSelectAll,
        ShortcutAction::QueueRemove => SlintAction::QueueRemove,
        ShortcutAction::Undo => SlintAction::Undo,
        ShortcutAction::NowPlaying => SlintAction::NowPlaying,
        ShortcutAction::Back => SlintAction::Back,
        ShortcutAction::Forward => SlintAction::Forward,
        ShortcutAction::Search => SlintAction::Search,
        ShortcutAction::Settings => SlintAction::Settings,
        ShortcutAction::NewPlaylist => SlintAction::NewPlaylist,
        ShortcutAction::Sidebar => SlintAction::Sidebar,
        ShortcutAction::Maximize => SlintAction::Maximize,
        ShortcutAction::ShortcutList => SlintAction::ShortcutList,
    }
}
