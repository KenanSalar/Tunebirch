//! Slint's key events in, `ShortcutActions.run` out, with the timer behind a two-press shortcut.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use slint::language::KeyEvent;
use slint::{ComponentHandle, Timer, TimerMode, Weak};

use super::convert::{press_of, slint_action};
use super::hold::{self, Hold, Pressed};
use tunebirch_app::state::AppState;
use tunebirch_core::shortcuts::action::ShortcutAction;
use tunebirch_core::shortcuts::press::{Key, Modifiers, Press};
use tunebirch_core::shortcuts::resolver::{Followed, Resolved, Resolver, SEQUENCE_WAIT};
use tunebirch_ui::{AppWindow, Player, ShortcutActions};

pub(super) struct Dispatcher {
    app: Weak<AppWindow>,
    /// For its keymap, locked for the lookup alone, never while an action runs.
    state: AppState,
    /// Borrowed as briefly.
    resolver: RefCell<Resolver>,
    wait: Timer,
    hold: Hold,
    last_press: Cell<LastPress>,
}

/// What the last press that wasn't a repeat came to, which its repeats go by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LastPress {
    /// Left to the focused item.
    Unused,
    /// It ran an action by itself, which its repeats may run again.
    Ran,
    /// It waits for a second press or its release, was a second press, or was recorded. Its repeats
    /// run nothing, or holding the key just given to an action would start running it.
    Taken,
}

impl Dispatcher {
    pub(super) fn new(app: Weak<AppWindow>, state: AppState) -> Self {
        Self {
            app,
            state,
            resolver: RefCell::default(),
            wait: Timer::default(),
            hold: Hold::default(),
            last_press: Cell::new(LastPress::Unused),
        }
    }

    /// Answers a press ahead of the focused item: the one after a waiting press, and one that runs
    /// over a text field.
    pub(super) fn capture(self: &Rc<Self>, event: &KeyEvent) -> bool {
        let Some(press) = press_of(event) else { return false };
        if event.repeat && self.last_press.get() == LastPress::Taken {
            return true;
        }
        if !event.repeat {
            self.last_press.set(LastPress::Unused);
        }
        let waiting = self.resolver.borrow().is_waiting();
        if waiting && press.key() == Key::Escape {
            self.stop_waiting();
            self.take_press();
            return true;
        }
        if waiting && self.completes_a_pair(press) {
            self.take_press();
            return true;
        }
        runs_over_a_field(press) && self.resolve(press, event.repeat)
    }

    /// Leaves the repeats of the press at hand nothing to run.
    pub(super) fn take_press(&self) {
        self.last_press.set(LastPress::Taken);
    }

    /// Answers a press the focused item left, less those [`Self::capture`] has answered already.
    pub(super) fn press(self: &Rc<Self>, event: &KeyEvent) -> bool {
        press_of(event)
            .is_some_and(|press| !runs_over_a_field(press) && self.resolve(press, event.repeat))
    }

    /// Runs the action of a key let go before its hold was up.
    pub(super) fn key_moved(&self) {
        if let Some(action) = self.hold.let_go() {
            self.run(action);
        }
    }

    pub(super) fn stop_waiting(&self) {
        self.wait.stop();
        self.resolver.borrow_mut().cancel();
        self.hold.cancel();
    }

    /// Ends the wait, running the pair `press` completes or else the waiting press alone, and answers
    /// whether it was the pair.
    fn completes_a_pair(self: &Rc<Self>, press: Press) -> bool {
        self.wait.stop();
        let followed = self.resolver.borrow_mut().follow(&self.state.shortcuts.picked(), press);
        match followed {
            Followed::Completed(action) => {
                self.begin(action);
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
        let resolved = self.resolver.borrow_mut().press(&self.state.shortcuts.picked(), press);
        let came_to = match resolved {
            Resolved::Unbound => LastPress::Unused,
            Resolved::Run(action) => self.begin(action),
            Resolved::Waiting => {
                self.start_waiting();
                LastPress::Taken
            }
        };
        self.last_press.set(came_to);
        came_to != LastPress::Unused
    }

    /// Runs `action`, or leaves it to the key's release where holding the key does something else.
    fn begin(self: &Rc<Self>, action: ShortcutAction) -> LastPress {
        if self.starts_a_hold(action) {
            return LastPress::Taken;
        }
        if self.run(action) { LastPress::Ran } else { LastPress::Unused }
    }

    fn starts_a_hold(self: &Rc<Self>, action: ShortcutAction) -> bool {
        let Some(key) = hold::key_down() else { return false };
        let Some(ui) = self.app.upgrade() else { return false };
        if !ui.global::<ShortcutActions>().invoke_has_hold(slint_action(action)) {
            return false;
        }
        let delay = Duration::from_millis(ui.global::<Player>().get_hold_delay().unsigned_abs());
        let dispatcher = Rc::downgrade(self);
        self.hold.start(Pressed { key, action }, delay, move || {
            let Some(dispatcher) = dispatcher.upgrade() else { return };
            dispatcher.hold.finish();
            dispatcher.run_held(action);
        });
        true
    }

    /// A held key whose action doesn't repeat is used wherever its press was, or the field that press
    /// ran over would take the rest.
    fn resolve_held(&self, press: Press) -> bool {
        if self.last_press.get() != LastPress::Ran {
            return false;
        }
        let action = self.state.shortcuts.picked().action_for(press.into());
        match action {
            Some(action) if action.repeats() => self.run(action),
            _ => true,
        }
    }

    fn start_waiting(self: &Rc<Self>) {
        let key = hold::key_down();
        let dispatcher = Rc::downgrade(self);
        self.wait.start(TimerMode::SingleShot, SEQUENCE_WAIT, move || {
            let Some(dispatcher) = dispatcher.upgrade() else { return };
            let alone =
                dispatcher.resolver.borrow_mut().expire(&dispatcher.state.shortcuts.picked());
            let Some(action) = alone else { return };
            // The wait outlasts a hold, so a key still down has been held.
            if key.is_some_and(hold::is_down) && dispatcher.run_held(action) {
                return;
            }
            if dispatcher.run(action) {
                dispatcher.last_press.set(LastPress::Ran);
            }
        });
    }

    fn run(&self, action: ShortcutAction) -> bool {
        self.app
            .upgrade()
            .is_some_and(|ui| ui.global::<ShortcutActions>().invoke_run(slint_action(action)))
    }

    fn run_held(&self, action: ShortcutAction) -> bool {
        self.app
            .upgrade()
            .is_some_and(|ui| ui.global::<ShortcutActions>().invoke_run_held(slint_action(action)))
    }
}

/// Nobody types with Alt, so its shortcuts run over a text field too, except on macOS, where Option
/// types.
fn runs_over_a_field(press: Press) -> bool {
    !cfg!(target_os = "macos") && press.modifiers().contains(Modifiers::ALT)
}

#[cfg(test)]
#[path = "tests/dispatch_tests.rs"]
mod tests;
