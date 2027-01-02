//! The seek bar's strip of bars: the `SeekBars` global's seed, its switch, and the figure and
//! playhead both seek rows draw. Reading the tracks is [`tunebirch_app::tasks::seek_bars`]'s.

use std::cell::RefCell;
use std::mem;
use std::rc::Rc;
use std::time::Duration;

use async_compat::Compat;
use slint::{ComponentHandle, EventLoopError, SharedString, Weak};
use tokio::time::timeout;

use crate::ui::settings_bind::read_or_default;
use tunebirch_app::library;
use tunebirch_app::state::{AppState, PlayingEnvelope};
use tunebirch_playback::player::playback::bars::{
    BarAnchor, bar_playhead, bars_across, write_bar_path, write_one_bar,
};
use tunebirch_playback::player::playback::strip::{StripGeometry, level_at};
use tunebirch_ui::{AppWindow, SeekBars, SeekPlayhead};

/// How long the last track's bars stand in for one still being read, before they drop to rest. Long
/// enough for a song's bars to move straight to the next one's, short enough that a track taking
/// longer isn't drawn as another.
const HELD_FOR: Duration = Duration::from_secs(1);

/// What the strip draws, which trails the playing track by up to [`HELD_FOR`].
type Shown = Rc<RefCell<PlayingEnvelope>>;

pub fn install(ui: &AppWindow, state: &AppState) -> Result<(), EventLoopError> {
    let enabled = read_or_default(state, "seek bars").visualizer.seek_bars_enabled;
    ui.global::<SeekBars>().set_enabled(enabled);

    let shown = Shown::default();
    let heights = Rc::new(RefCell::new(BarHeights::of(&shown)));
    wire_figure(ui, &heights);
    wire_playhead(ui, &heights);
    wire_set_enabled(ui, state);
    follow_playing_track(ui, state, &shown)
}

fn wire_figure(ui: &AppWindow, heights: &Rc<RefCell<BarHeights>>) {
    let heights = Rc::clone(heights);
    let weak = ui.as_weak();
    ui.global::<SeekBars>().on_figure(move |generation, to_go, width, height| {
        let strip = strip_geometry(&weak, width, height);
        let mut path = String::new();
        let mut heights = heights.borrow_mut();
        let levels = heights.on_strip(strip, generation, to_go);
        write_bar_path(levels, strip, BarAnchor::ExactCentre, &mut path);
        SharedString::from(path)
    });
}

fn wire_playhead(ui: &AppWindow, heights: &Rc<RefCell<BarHeights>>) {
    let heights = Rc::clone(heights);
    let weak = ui.as_weak();
    ui.global::<SeekBars>().on_playhead(move |played, generation, to_go, width, height| {
        let strip = strip_geometry(&weak, width, height);
        let playhead = bar_playhead(strip, played);
        let mut path = String::new();
        let mut heights = heights.borrow_mut();
        let levels = heights.on_strip(strip, generation, to_go);
        write_one_bar(playhead.playing_bar, levels, strip, BarAnchor::ExactCentre, &mut path);
        SeekPlayhead {
            played_end: playhead.played_end,
            playing_figure: SharedString::from(path),
            playing_share: playhead.playing_share,
        }
    });
}

/// The strip from its own corner rather than the window's: it is drawn into a texture that lands on
/// whole device pixels wherever the row stands.
fn strip_geometry(ui: &Weak<AppWindow>, width: f32, height: f32) -> StripGeometry {
    let scale = ui.upgrade().map_or(1.0, |ui| ui.window().scale_factor());
    StripGeometry { x: 0.0, y: 0.0, width, height, scale }
}

/// The bars' heights on their way from one generation's to the next's. The figure and the playhead
/// share one, whichever asks second in a frame getting the same answer.
struct BarHeights {
    shown: Shown,
    generation: i32,
    /// How far this generation had to go as it began: more than one where it cut another short.
    distance: f32,
    from: Vec<f32>,
    drawn: Vec<f32>,
}

impl BarHeights {
    fn of(shown: &Shown) -> Self {
        Self {
            shown: Rc::clone(shown),
            generation: 0,
            distance: 0.0,
            from: Vec::new(),
            drawn: Vec::new(),
        }
    }

    /// The heights of the bars `strip` seats, with `to_go` left of the way to `generation`'s.
    fn on_strip(&mut self, strip: StripGeometry, generation: i32, to_go: f32) -> &[f32] {
        let count = bars_across(strip);
        let target = match &*self.shown.borrow() {
            PlayingEnvelope::Read(envelope) => envelope.bar_levels(count),
            PlayingEnvelope::Reading | PlayingEnvelope::Unavailable => vec![0.0; count],
        };
        self.approach(target, generation, to_go)
    }

    /// `target` with `to_go` left of the way there, off the heights drawn as `generation` began.
    fn approach(&mut self, mut target: Vec<f32>, generation: i32, to_go: f32) -> &[f32] {
        if generation != self.generation {
            self.generation = generation;
            self.distance = to_go;
            self.from = mem::take(&mut self.drawn);
        }
        // A strip that mounts on a generation is there already.
        if self.distance > 0.0 {
            let left = (to_go / self.distance).clamp(0.0, 1.0);
            let count = target.len();
            for (i, level) in target.iter_mut().enumerate() {
                *level += (level_at(&self.from, i, count) - *level) * left;
            }
        }
        self.drawn = target;
        &self.drawn
    }
}

/// The Settings toggle two-way binds `enabled`, so that half has landed.
fn wire_set_enabled(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    ui.global::<SeekBars>().on_set_enabled(move |on| {
        state.seek_bars.set_enabled(on);
        state.persist_blocking("persist seek_bars_enabled", move |paths| {
            library::settings::set_seek_bars_enabled(paths, on)
        });
    });
}

fn follow_playing_track(
    ui: &AppWindow,
    state: &AppState,
    shown: &Shown,
) -> Result<(), EventLoopError> {
    let mut playing = state.seek_bars.subscribe_playing();
    let shown = Rc::clone(shown);
    let weak = ui.as_weak();
    slint::spawn_local(Compat::new(async move {
        loop {
            let next = playing.borrow_and_update().clone();
            let can_hold = matches!(next, PlayingEnvelope::Reading)
                && matches!(*shown.borrow(), PlayingEnvelope::Read(_));
            if can_hold && let Ok(changed) = timeout(HELD_FOR, playing.changed()).await {
                if changed.is_err() {
                    break;
                }
                continue;
            }

            let Some(ui) = weak.upgrade() else { break };
            show(&ui, &shown, next);
            drop(ui);
            if playing.changed().await.is_err() {
                break;
            }
        }
    }))
    .map(|_| ())
}

fn show(ui: &AppWindow, shown: &Shown, next: PlayingEnvelope) {
    let has_bars = !matches!(next, PlayingEnvelope::Unavailable);
    shown.replace(next);
    let seek_bars = ui.global::<SeekBars>();
    seek_bars.set_generation(seek_bars.get_generation().wrapping_add(1));
    seek_bars.set_has_bars(has_bars);
}

#[cfg(test)]
#[path = "tests/seek_bars_tests.rs"]
mod tests;
