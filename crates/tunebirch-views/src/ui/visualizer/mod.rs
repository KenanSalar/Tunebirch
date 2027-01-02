//! The Now-Playing visualizer's Rust half: the `Visualizer` global's seed and callbacks, the
//! per-frame analysis being [`frame`]'s.
//!
//! The bars frame's two real FFTs are cheap enough for the UI thread, which spares a third thread
//! and a second shared cell.
//!
//! The mount tree can't gate the producer, so this is the sole writer of the tap's arm state:
//! `set-active` (the mount), `tick` (the steady state) and `window-hidden` (the one case the tick
//! can't cover, that signal stopping the Timer the tick runs off). Two gaps leave the tap armed
//! with nothing to feed it, which costs nothing: a pause on a settled drawing stops the Timer as a
//! hide does, and a strip mounting over a stopped player has no tick to refine the arm.
//!
//! Nor can the mount tree gate a window open but not shown, Slint timers surviving a close-to-tray
//! hide. [`tray_bridge::is_window_visible`] is the OS saying so and stops the Timer;
//! [`pulse::frames`] is inferred and only slows it.

mod frame;
mod pulse;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use slint::{ComponentHandle, SharedString};

use crate::ui::settings_bind::read_or_default;
use crate::ui::shell::tray_bridge;
use tunebirch_app::library;
use tunebirch_app::state::AppState;
use tunebirch_playback::player::playback::bars::{BarAnchor, bars_across, write_bar_path};
use tunebirch_playback::player::playback::spectrum::{FFT_SIZE, SpectrumAnalyzer};
use tunebirch_playback::player::playback::strip::StripGeometry;
use tunebirch_playback::player::playback::visualizer::{RING_CAP, VisualizerShared};
use tunebirch_playback::player::playback::waveform::{
    WaveformAnalyzer, points_across, write_trace_path,
};
use tunebirch_ui::{AppWindow, Visualizer};

const STYLE_BARS: &str = "bars";
const STYLE_WAVEFORM: &str = "waveform";
const STYLE_MIRRORED: &str = "mirrored";

/// Ticks without a painted frame before the tick concludes nobody is looking. Ticks, not a clock,
/// so a pause that stops the Timer doesn't come back reading minutes; generous, since a false trip
/// re-arms the tap and ramps the drawing back in from silence.
const FRAME_STALL_TICKS: u32 = 60;

/// Named for [`publish_resting`], the one place a drawing is declared settled without a frame
/// deciding it.
const RESTING_IDLE: bool = true;
const RESTING_DORMANT: bool = false;

/// What one tick draws from.
#[derive(Clone, Copy)]
struct Tick {
    style: usize,
    playing: bool,
    /// How many bars or points the strip last drew, each a level.
    count: usize,
}

/// One drawing session: what the shown style draws from, plus the shadow tracking what the window
/// last painted. Built on the first tick after the strip mounts and dropped when it leaves, so a
/// user who never opens Now Playing never pays for the FFT plans.
struct Session {
    analyzer: Analyzer,
    /// Whether the last tick's drawing had settled.
    settled: bool,
    /// What the figure is written into, grown to fit the longest yet and kept there.
    path: String,
    frames: FrameWatch,
}

impl Session {
    fn new(style: usize) -> Self {
        Self {
            analyzer: Analyzer::for_style(style),
            settled: false,
            path: String::new(),
            frames: FrameWatch::new(),
        }
    }

    /// One frame. In a steady state nothing here allocates.
    fn advance(&mut self, viz: &VisualizerShared, tick: Tick) -> Frame {
        if !self.analyzer.draws(tick.style) {
            self.analyzer = Analyzer::for_style(tick.style);
            self.settled = false;
        }

        // Computed rather than returned early on: the decay path below still has to run, so
        // `idle` stays truthful and the Timer can stop.
        let painting = self.frames.painting(pulse::frames());
        let analyzing = tick.playing && painting && tray_bridge::is_window_visible();

        // The steady-state writer of the arm state, so pause, minimise and hide-to-tray all
        // silence the producer as well as the analysis. Arming *discards* the rings, so the
        // drawing ramps back in from silence rather than resuming on a stale shape.
        viz.set_enabled(analyzing);

        // Not `sample_rate()`: the tap sits above the deck's converter, which is where speed
        // is applied. Zero is the "draw nothing new" signal both styles decay on.
        let rate = if analyzing { viz.analysis_rate() } else { 0 };

        let idle = match &mut self.analyzer {
            Analyzer::Bars(analyzer) => frame::bars(viz, analyzer, rate, tick.count),
            Analyzer::Trace(analyzer) => frame::waveform(viz, analyzer, rate, tick.count),
        };
        // Settled levels draw the figure at rest, the same one frame after frame, so a run of them
        // redraws once. A redraw every tick is a repaint `pulse` would count, and a strip playing
        // silence would never go dormant.
        let moved = !(idle && self.settled);
        self.settled = idle;
        // Settled with nothing arriving to unsettle it: the tick is only still here to watch
        // for frames, which it can do far more slowly.
        Frame { idle, dormant: idle && !painting, moved }
    }
}

/// What one tick leaves for the `Visualizer` global.
struct Frame {
    idle: bool,
    dormant: bool,
    moved: bool,
}

/// `Property::set` compares, so the two flags cost a comparison per tick rather than a repaint.
fn publish_frame(global: &Visualizer, frame: &Frame) {
    if frame.moved {
        global.set_generation(global.get_generation().wrapping_add(1));
    }
    global.set_idle(frame.idle);
    global.set_dormant(frame.dormant);
}

/// What one style's levels come from. Only the shown kind is held, so a pick crossing between the
/// bars and the trace rebuilds it from silence, as an arm does.
enum Analyzer {
    Bars(Box<SpectrumAnalyzer>),
    Trace(WaveformAnalyzer),
}

impl Analyzer {
    fn for_style(style: usize) -> Self {
        if is_waveform(style) {
            // A wider window would only be padded with silence.
            Self::Trace(WaveformAnalyzer::new(RING_CAP))
        } else {
            Self::Bars(Box::new(SpectrumAnalyzer::new(FFT_SIZE)))
        }
    }

    /// Whether this is the kind `style` draws from. Bars and Mirrored are one kind.
    fn draws(&self, style: usize) -> bool {
        matches!(self, Self::Trace(_)) == is_waveform(style)
    }

    fn levels(&self) -> &[f32] {
        match self {
            Self::Bars(analyzer) => analyzer.levels(),
            Self::Trace(analyzer) => analyzer.levels(),
        }
    }
}

/// How long the painted-frame count has stood still, in ticks.
struct FrameWatch {
    last: u64,
    stalled_ticks: u32,
}

impl FrameWatch {
    /// Seeded from the count as it stands, so a session opens believing it is drawn.
    fn new() -> Self {
        Self { last: pulse::frames().unwrap_or_default(), stalled_ticks: 0 }
    }

    /// Whether the window has painted recently enough to be worth drawing for.
    ///
    /// Every tick dirties a property, so a shown window paints on every one and a window that
    /// isn't leaves the count where it was. `None` means nothing is counting — no evidence either
    /// way, and that must not be what blanks the strip.
    fn painting(&mut self, frames: Option<u64>) -> bool {
        let Some(frames) = frames else {
            return true;
        };
        if frames == self.last {
            self.stalled_ticks = self.stalled_ticks.saturating_add(1);
        } else {
            self.last = frames;
            self.stalled_ticks = 0;
        }
        self.stalled_ticks < FRAME_STALL_TICKS
    }
}

/// Style keys in picker order, mirrored **by position**, unchecked by the compiler, in the
/// `viz-style-names` `@tr` array in `components/now-playing/flyout-presets.slint` and the branch
/// `visualizer-strip.slint` mounts on the key.
/// [`tunebirch_app::services::settings::DEFAULT_VIZ_STYLE`] has to be index 0, where both
/// fallbacks below land, and stays its own literal so the test pinning the two can fail.
const STYLES: [&str; 3] = [STYLE_BARS, STYLE_MIRRORED, STYLE_WAVEFORM];

/// Picker index for a persisted key. An unrecognized key — a hand-edited file, or one written by a
/// newer build — takes the default rather than leaving the strip blank.
fn style_index(key: &str) -> usize {
    STYLES.iter().position(|&style| style == key).unwrap_or(0)
}

/// Picker index for the index a picker sent, out of range meaning a picker that has drifted out of
/// step with [`STYLES`].
fn style_index_from_i32(index: i32) -> usize {
    usize::try_from(index).ok().filter(|&i| i < STYLES.len()).unwrap_or(0)
}

/// Whether an index selects the waveform. The other two are the same bars under a different
/// anchor, which [`bar_anchor`] resolves.
fn is_waveform(index: usize) -> bool {
    STYLES.get(index).copied() == Some(STYLE_WAVEFORM)
}

/// Which edge an index's bars grow from. Bars is the catch-all, so an index that has drifted out
/// of step with [`STYLES`] degrades to the default anchor rather than drawing nothing.
fn bar_anchor(index: usize) -> BarAnchor {
    if STYLES.get(index).copied() == Some(STYLE_MIRRORED) {
        BarAnchor::Centre
    } else {
        BarAnchor::Baseline
    }
}

/// How many bars or points `style` draws across `strip`.
fn count_across(style: usize, strip: StripGeometry) -> usize {
    if is_waveform(style) { points_across(strip) } else { bars_across(strip) }
}

/// `style`'s figure of `levels`, at rest with none.
fn write_figure(style: usize, levels: &[f32], strip: StripGeometry, out: &mut String) {
    if is_waveform(style) {
        write_trace_path(levels, strip, out);
    } else {
        write_bar_path(levels, strip, bar_anchor(style), out);
    }
}

/// Both halves: the key the strip mounts on, and the index the pickers bind to.
fn publish_style(global: &Visualizer, index: usize) {
    global.set_style(SharedString::from(STYLES[index]));
    global.set_style_idx(i32::try_from(index).unwrap_or_default());
}

/// The state a strip mounts on with no session behind it, where its figure answers at rest. Left at
/// the last tick's, the flags could run the Timer of a strip remounting over a paused player, and
/// build it a session with nothing to draw.
fn publish_resting(global: &Visualizer) {
    global.set_idle(RESTING_IDLE);
    global.set_dormant(RESTING_DORMANT);
}

/// What the strip's callbacks hand one another.
#[derive(Default)]
struct StripState {
    /// How many bars or points the strip last drew, for the next tick to analyse.
    drawn_count: Cell<usize>,
    session: RefCell<Option<Session>>,
}

pub fn install_visualizer(ui: &AppWindow, state: &AppState) {
    // `enabled` only decides whether the strip mounts — the tap stays disarmed until `set-active`
    // says a mounted strip is on screen, so an unreadable file can't leave the two out of step.
    let flags = read_or_default(state, "visualizer").visualizer;
    let selected = style_index(&flags.viz_style);

    let strip_state = Rc::new(StripState::default());

    let viz_global = ui.global::<Visualizer>();
    viz_global.set_enabled(flags.viz_enabled);
    publish_style(&viz_global, selected);
    publish_resting(&viz_global);

    wire_tick(ui, state, &strip_state);
    wire_figure(ui, &strip_state);
    wire_set_active(ui, state, &strip_state);
    wire_window_hidden(ui, state);
    wire_set_enabled(ui, state);
    wire_set_style(ui, state);
}

fn wire_tick(ui: &AppWindow, state: &AppState, strip_state: &Rc<StripState>) {
    let viz = state.visualizer();
    let strip_state = strip_state.clone();
    let weak = ui.as_weak();
    ui.global::<Visualizer>().on_tick(move |playing| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let viz_global = ui.global::<Visualizer>();
        let tick = Tick {
            style: style_index_from_i32(viz_global.get_style_idx()),
            playing,
            count: strip_state.drawn_count.get(),
        };
        let frame = {
            let mut slot = strip_state.session.borrow_mut();
            // The one construction site, so no mount ordering can leave the tick without buffers
            // however `set-active` and the strip interleave.
            let session = slot.get_or_insert_with(|| Session::new(tick.style));
            session.advance(&viz, tick)
        };
        // Past the borrow: `figure` borrows the same cell whenever Slint asks for the drawing.
        publish_frame(&viz_global, &frame);
    });
}

/// The figure for the levels the last tick left, laid out on the strip as Slint has it now, so a
/// relayout at rest re-snaps it with no tick to ask. The generation is only the token that re-runs
/// the binding.
fn wire_figure(ui: &AppWindow, strip_state: &Rc<StripState>) {
    let strip_state = strip_state.clone();
    let weak = ui.as_weak();
    ui.global::<Visualizer>().on_figure(move |_generation, style_idx, x, y, width, height| {
        // A figure's spacing is rounded to the window's device pixels, which takes the scale.
        let scale = weak.upgrade().map_or(1.0, |ui| ui.window().scale_factor());
        let strip = StripGeometry { x, y, width, height, scale };
        let style = style_index_from_i32(style_idx);
        // The count follows the strip's place on the pixel grid, which only this callback is told.
        strip_state.drawn_count.set(count_across(style, strip));

        let mut slot = strip_state.session.borrow_mut();
        if let Some(session) = slot.as_mut().filter(|session| session.analyzer.draws(style)) {
            write_figure(style, session.analyzer.levels(), strip, &mut session.path);
            return SharedString::from(session.path.as_str());
        }
        // No session before the first tick, and one of the other kind until a tick replaces it: at
        // rest either way.
        let mut path = String::new();
        write_figure(style, &[], strip, &mut path);
        SharedString::from(path)
    });
}

/// The mount boundary. Unmounting the strip stops `tick`, so something outside it has to disarm
/// the tap on the way out; on the way in it arms optimistically and the next tick refines it. The
/// session's buffers leave with it, being the feature's resident footprint.
fn wire_set_active(ui: &AppWindow, state: &AppState, strip_state: &Rc<StripState>) {
    let viz = state.visualizer();
    let strip_state = strip_state.clone();
    let weak = ui.as_weak();
    ui.global::<Visualizer>().on_set_active(move |active| {
        viz.set_enabled(active && tray_bridge::is_window_visible());
        if active {
            // The frame counter isn't free — see `pulse` — so it waits here for a strip that
            // will actually read it.
            if let Some(ui) = weak.upgrade() {
                pulse::install(&ui);
            }
            return;
        }
        *strip_state.session.borrow_mut() = None;
        if let Some(ui) = weak.upgrade() {
            publish_resting(&ui.global::<Visualizer>());
        }
    });
}

/// The third writer, and why the tick isn't enough alone. `window-shown` gates the strip's Timer,
/// so a hide landing on an already-settled drawing stops it in the same pass as it drops the gate:
/// `Timer::stop` takes effect at once and the disarming tick never runs.
fn wire_window_hidden(ui: &AppWindow, state: &AppState) {
    let viz = state.visualizer();
    ui.global::<Visualizer>().on_window_hidden(move || viz.set_enabled(false));
}

/// Persist only. Flipping the setting moves `AppWindow.watched-viz-active`, so arming here too
/// would arm the tap for a view that isn't open. No write-back to `enabled` either: the
/// Settings → Appearance toggle two-way binds it, so it has already landed.
fn wire_set_enabled(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    ui.global::<Visualizer>().on_set_enabled(move |on| {
        state.persist_blocking("persist viz_enabled", move |paths| {
            library::settings::set_visualizer_enabled(paths, on)
        });
    });
}

/// Publishes both halves: the flyout, unlike the Settings chips, doesn't write `style-idx` itself.
fn wire_set_style(ui: &AppWindow, state: &AppState) {
    let state = state.clone();
    let weak = ui.as_weak();
    ui.global::<Visualizer>().on_set_style(move |index| {
        let picked = style_index_from_i32(index);
        if let Some(ui) = weak.upgrade() {
            publish_style(&ui.global::<Visualizer>(), picked);
        }
        let key = STYLES[picked].to_owned();
        state.persist_blocking("persist viz_style", move |paths| {
            library::settings::set_visualizer_style(paths, key)
        });
    });
}

#[cfg(test)]
#[path = "tests/visualizer_tests.rs"]
mod tests;
