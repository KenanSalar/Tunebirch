use super::*;
use crate::shortcuts::press::Modifiers;

const C: Key = Key::Char('c');

fn bare(key: Key) -> Press {
    Press::new(key, Modifiers::NONE)
}

#[test]
fn a_second_press_completes_the_first() {
    let mut recorder = Recorder::default();

    let heard = [recorder.hear(bare(C)), recorder.hear(bare(Key::Left))];

    assert_eq!(
        heard,
        [Heard::First(bare(C)), Heard::Complete(Sequence::pair(bare(C), bare(Key::Left))),]
    );
}

#[test]
fn a_recording_that_ends_early_keeps_the_press_it_has() {
    let mut recorder = Recorder::default();
    recorder.hear(bare(C));

    assert_eq!(recorder.finish(), Some(Sequence::from(bare(C))));
    assert_eq!(Recorder::default().finish(), None);
}

/// The row shows the refused key in place of the first one, so a first one kept would come back as
/// half of a pair nobody sees being made.
#[test]
fn a_refused_press_starts_the_recording_over() {
    let mut recorder = Recorder::default();
    recorder.hear(bare(C));

    let refused = recorder.hear(bare(Key::Enter));
    let next = recorder.hear(bare(Key::Left));

    assert_eq!((refused, next), (Heard::Refused(bare(Key::Enter)), Heard::First(bare(Key::Left))));
}

/// Esc is a fixed key too, and refusing it would leave the keyboard no way out of a recording.
#[test]
fn esc_cancels_before_and_after_the_first_press() {
    let mut fresh = Recorder::default();
    let mut halfway = Recorder::default();
    halfway.hear(bare(C));

    assert_eq!(fresh.hear(bare(Key::Escape)), Heard::Cancelled);
    assert_eq!(halfway.hear(bare(Key::Escape)), Heard::Cancelled);
}
