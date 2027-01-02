//! Tests for the parts of the visualizer no compiler checks: the style table's
//! mirrors, the strip Timer's gate, and the stall rule behind `dormant`.
//!
//! `STYLES` is mirrored by two things the compiler can't see — the translated name array
//! both pickers render, and the key `VisualizerStrip` branches on — and both drift
//! silently: a reordered picker repoints every install's saved style, a renamed key
//! leaves the strip blank.
//!
//! The Timer's `running` and `interval` are worse when they drift. Rust still publishes
//! every property, the strip still looks right, and the only symptom is a tick running
//! at 60 Hz for a window nobody is looking at.
//!
//! [`FrameWatch`] is here for the opposite reason: ordinary logic, whose only route in
//! the running app is to stop painting the window. And the resting drawing is what a
//! strip remounting over a paused player comes up on, which never ticks — so nothing
//! downstream would correct a wrong one.

use std::f32::consts::TAU;
use std::sync::Arc;

use super::*;
use tunebirch_app::services::settings::{DEFAULT_VIZ_STYLE, VisualizerFlags};

const ANIMATIONS_SECTION: &str =
    include_str!("../../../../../tunebirch-ui/ui/views/settings/animations-section.slint");
const FLYOUT_PRESETS: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/now-playing/flyout-presets.slint");
const STRIP: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/now-playing/visualizer-strip.slint");
const SPECTRUM_BARS: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/now-playing/spectrum-bars.slint");
const VIZ_FLYOUT: &str =
    include_str!("../../../../../tunebirch-ui/ui/components/now-playing/visualizer-flyout.slint");
const NOW_PLAYING_VIEW: &str =
    include_str!("../../../../../tunebirch-ui/ui/views/now-playing-view.slint");

#[test]
fn the_picker_names_one_style_per_key() {
    // `None` when the array is renamed or removed, which fails loudly.
    let names = FLYOUT_PRESETS
        .split_once("property <[string]> viz-style-names: [")
        .and_then(|(_, tail)| tail.split_once("];"))
        .map(|(body, _)| body.matches("@tr(").count());

    assert_eq!(names, Some(STYLES.len()));
}

#[test]
fn the_settings_picker_renders_the_shared_name_list() {
    // Both pickers have to name the same styles in the same order, which they can only
    // do by rendering the one array — a local copy here would drift silently.
    assert!(
        ANIMATIONS_SECTION.contains("options: VizStylePresets.viz-style-names;"),
        "the Settings style picker no longer binds the shared name list"
    );
}

#[test]
fn the_view_flyout_renders_the_shared_name_list() {
    // The other picker, pinned the same way. It takes each row's index straight off the
    // loop, which keeps its leading "Off" row from shifting the rest out of step.
    assert!(
        VIZ_FLYOUT.contains("for name[i] in VizStylePresets.viz-style-names:"),
        "the Now-Playing style flyout no longer renders the shared name list"
    );
}

const MEASURED: StripGeometry =
    StripGeometry { x: 0.0, y: 0.0, width: 600.0, height: 56.0, scale: 1.0 };
const UNMEASURED: StripGeometry =
    StripGeometry { x: 0.0, y: 0.0, width: 0.0, height: 0.0, scale: 1.0 };

#[test]
fn the_resting_figure_is_what_a_decayed_trace_settles_to() {
    // A strip with no session draws no levels, and one that just fell silent draws levels
    // that decayed. The two have to be one figure, or a paused strip remounts on another line.
    const RATE: u32 = 44_100;
    let style = style_index(STYLE_WAVEFORM);
    let figure = |levels: &[f32]| {
        let mut path = String::new();
        write_figure(style, levels, MEASURED, &mut path);
        path
    };

    let mut analyzer = WaveformAnalyzer::new(RING_CAP);
    let window = analyzer.window_mut(RATE);
    let (first_half, _) = window.split_at_mut(window.len() / 2);
    first_half.fill(1.0);
    let points = count_across(style, MEASURED);
    let loud = figure(analyzer.analyze(RATE, points));
    assert_ne!(
        loud,
        figure(&[]),
        "a full-scale trace has to start somewhere other than rest, or this proves nothing"
    );

    // Comfortably past the point the decay takes a full-scale level under a tenth of a pixel.
    for _ in 0..200 {
        analyzer.analyze(0, points);
    }

    assert_eq!(figure(analyzer.levels()), figure(&[]), "a decay settles on another figure");
}

#[test]
fn resting_bars_stand_at_their_floor_rather_than_collapsing() {
    // Rest is a strip with no levels behind it, which still has to draw every bar a measured
    // strip seats, where a sizeless one draws nothing.
    let mut measured = String::new();
    write_bar_path(&[], MEASURED, BarAnchor::Baseline, &mut measured);
    let mut unmeasured = String::new();
    write_bar_path(&[], UNMEASURED, BarAnchor::Baseline, &mut unmeasured);

    // One move along the top of each 3 px bar, so a bar can't quietly drop out of the figure.
    assert_eq!(measured.matches("h-3").count(), 120, "a bar went missing from the resting figure");
    assert_ne!(
        measured, unmeasured,
        "the resting bars no longer floor against the strip, so a silent strip draws nothing"
    );
}

#[test]
fn the_strip_branches_on_a_key_the_table_knows() {
    assert!(STYLES.contains(&STYLE_WAVEFORM));
    assert!(
        STRIP.contains(&format!("Visualizer.style == \"{STYLE_WAVEFORM}\"")),
        "the strip's mount branch no longer matches STYLE_WAVEFORM"
    );
    // The other branch is the catch-all, so an unrecognized key still draws.
    assert!(
        STRIP.contains(&format!("Visualizer.style != \"{STYLE_WAVEFORM}\"")),
        "the strip lost its fallback branch"
    );
    // Mirrored has no component of its own, riding the catch-all branch and only flipping
    // the anchor Rust writes the figure against. The key reaches that decision through
    // `STYLES`, so a reordered table repoints it with nothing failing to compile.
    assert!(STYLES.contains(&STYLE_MIRRORED));
    assert_eq!(
        bar_anchor(style_index(STYLE_MIRRORED)),
        BarAnchor::Centre,
        "STYLE_MIRRORED no longer resolves to the centred anchor"
    );
    assert_eq!(
        bar_anchor(style_index(STYLE_BARS)),
        BarAnchor::Baseline,
        "STYLE_BARS no longer resolves to the baseline anchor"
    );
    // The figure is one path now, so the anchor never crosses into Slint and the strip must
    // not grow a second opinion about it. The needle is the declaration rather than the word,
    // which prose in the file is free to use.
    assert!(
        !SPECTRUM_BARS.contains("property <bool> centred"),
        "SpectrumBars is taking an anchor flag again; the anchor is `bar_anchor`'s"
    );
}

#[test]
fn every_index_but_mirrored_grows_its_bars_from_the_baseline() {
    // Bars is the catch-all, so an index past the table draws the default figure rather than
    // nothing.
    for index in [style_index(STYLE_BARS), style_index(STYLE_WAVEFORM), STYLES.len(), usize::MAX] {
        assert_eq!(bar_anchor(index), BarAnchor::Baseline, "index {index}");
    }
}

#[test]
fn the_strips_height_comes_from_the_panel_rather_than_a_literal() {
    // Both ends, either alone still building and drawing: a strip that re-pins its own
    // height ignores what the view passes, a view that stops passing one leaves the
    // strip on its fallback. Neither shows on a small window — the fallback *is* the
    // small-window height — so the symptom is a maximized window drawing a sliver.
    assert!(
        STRIP.contains("min-height: root.strip-height;")
            && STRIP.contains("max-height: root.strip-height;"),
        "the strip no longer takes its height from the host"
    );
    assert!(
        NOW_PLAYING_VIEW.contains("strip-height: root.strip-h;"),
        "the Now Playing view no longer sizes the strip against the panel"
    );
}

#[test]
fn the_strip_stops_ticking_for_a_window_the_os_calls_hidden() {
    // The certain half of the gate. `idle` has to stay in it or a pause would
    // freeze the drawing mid-shape instead of letting it fall.
    assert!(
        STRIP.contains(
            "running: (Player.vm.is_playing && Visualizer.window-shown) || !Visualizer.idle;"
        ),
        "the strip's Timer no longer gates on Visualizer.window-shown"
    );
}

#[test]
fn a_dormant_strip_polls_rather_than_running_at_frame_rate() {
    // The inferred half. Nothing can wake this one, so it slows the Timer rather than
    // stopping it — drop the arm and it is back at frame rate for a window Wayland
    // never admitted was minimized.
    assert!(
        STRIP.contains("Visualizer.dormant ? 500ms"),
        "the strip's Timer lost its dormant polling interval"
    );
}

/// A count of the wrong kind still draws, each bar or point taking a level by its place, so nothing
/// but the coarser figure would say so.
#[test]
fn a_strip_seats_bars_or_points_by_its_style() {
    // 600 px hold a 3 px bar every 5, or a point every 3 and the one that closes the line.
    let rows = [
        (style_index(STYLE_BARS), 120),
        (style_index(STYLE_MIRRORED), 120),
        (style_index(STYLE_WAVEFORM), 201),
        (STYLES.len(), 120),
    ];
    for (style, count) in rows {
        assert_eq!(count_across(style, MEASURED), count, "style {style}");
    }
}

/// A session in `style` that has drawn one frame of a tone, and the tap it reads. The first tick
/// arms the tap, which drops what came before it.
fn drawing_a_tone(style: usize) -> (Session, Arc<VisualizerShared>) {
    const RATE: u16 = 44_100;
    let viz = VisualizerShared::new(false);
    let run = viz.begin_run(0);
    run.set_sample_rate(u32::from(RATE));
    let mut session = Session::new(style);
    session.advance(&viz, playing(style));
    for frame in 0..RATE {
        run.push((TAU * 1_000.0 * f32::from(frame) / f32::from(RATE)).sin());
    }
    session.advance(&viz, playing(style));
    (session, viz)
}

fn playing(style: usize) -> Tick {
    Tick { style, playing: true, count: count_across(style, MEASURED) }
}

fn paused(style: usize) -> Tick {
    Tick { playing: false, ..playing(style) }
}

/// Every redraw is a repaint of the whole window, and one a tick would count as a painted frame
/// and keep a strip playing silence from going dormant. The frame that settles still redraws, or
/// the figure would stay a step above rest.
#[test]
fn a_falling_drawing_redraws_until_it_has_settled_and_then_stops() {
    for style in [style_index(STYLE_BARS), style_index(STYLE_WAVEFORM)] {
        let (mut session, viz) = drawing_a_tone(style);

        let frames: Vec<Frame> = (0..64).map(|_| session.advance(&viz, paused(style))).collect();

        let falling = frames.iter().take_while(|frame| !frame.idle).count();
        let redrawn = frames.iter().filter(|frame| frame.moved).count();
        assert!((1..63).contains(&falling), "style {style} fell for {falling} of 64 frames");
        assert_eq!(redrawn, falling + 1, "style {style}");
    }
}

/// Bars and Mirrored draw the same levels from another edge. Dropping them on a pick between the
/// two would blank a paused strip.
#[test]
fn only_a_pick_between_the_bars_and_the_trace_starts_over() {
    let (bars, mirrored, waveform) =
        (style_index(STYLE_BARS), style_index(STYLE_MIRRORED), style_index(STYLE_WAVEFORM));
    let rows = [
        (bars, mirrored, 120),
        (mirrored, bars, 120),
        (mirrored, waveform, 0),
        (waveform, bars, 0),
    ];
    for (from, to, levels_kept) in rows {
        let (mut session, viz) = drawing_a_tone(from);

        session.advance(&viz, paused(to));

        let kept = (session.analyzer.draws(to), session.analyzer.levels().len());
        assert_eq!(kept, (true, levels_kept), "{from} to {to}");
    }
}

/// A watch that has never seen a frame, so a test controls the whole count.
fn watch() -> FrameWatch {
    FrameWatch { last: 0, stalled_ticks: 0 }
}

#[test]
fn a_standing_frame_count_reads_as_painting_until_the_stall_threshold() {
    let mut watch = watch();
    // The count never moves, so every tick is a stalled one. The last tick that
    // still counts as painting is the one *before* the threshold.
    for tick in 1..FRAME_STALL_TICKS {
        assert!(watch.painting(Some(0)), "stood down after only {tick} stalled tick(s)");
    }
    assert!(!watch.painting(Some(0)));
    // And it stays down rather than oscillating.
    assert!(!watch.painting(Some(0)));
}

#[test]
fn one_painted_frame_resets_the_stall() {
    let mut watch = watch();
    for _ in 0..FRAME_STALL_TICKS {
        watch.painting(Some(0));
    }
    assert!(!watch.painting(Some(0)));
    // A window that started being drawn again has to be believed on the first
    // frame — `ATTACK` is 0, so the strip repaints within that same tick.
    assert!(watch.painting(Some(1)));
}

#[test]
fn an_uncounted_window_is_assumed_to_be_painting() {
    let mut watch = watch();
    // No notifier means no evidence either way, and an inference with none
    // behind it must not be what blanks the strip — however long it runs.
    for _ in 0..FRAME_STALL_TICKS * 2 {
        assert!(watch.painting(None));
    }
    // Nor may those ticks have accrued against a later real count.
    assert!(watch.painting(Some(0)));
}

#[test]
fn every_style_key_round_trips_through_its_index() {
    for (i, key) in STYLES.iter().enumerate() {
        assert_eq!(style_index(key), i);
    }
}

#[test]
fn an_unknown_style_key_falls_back_to_the_default() {
    assert_eq!(style_index("not-a-style"), 0);
    assert_eq!(style_index(""), 0);
    assert_eq!(STYLES[style_index("not-a-style")], STYLE_BARS);
}

#[test]
fn only_the_waveform_index_selects_the_waveform() {
    assert!(!is_waveform(style_index(STYLE_BARS)));
    assert!(is_waveform(style_index(STYLE_WAVEFORM)));
    // Mirrored takes the bars path, so it must not answer here.
    assert!(!is_waveform(style_index(STYLE_MIRRORED)));
    // Past the end of the table, so it draws the default rather than nothing.
    assert!(!is_waveform(STYLES.len()));
}

#[test]
fn a_picker_index_outside_the_table_falls_back_the_same_way() {
    // Both fallbacks have to agree, or a drifted picker and a hand-edited file
    // would land on different styles.
    for (i, _) in STYLES.iter().enumerate() {
        assert_eq!(style_index_from_i32(i32::try_from(i).unwrap_or(0)), i);
    }
    assert_eq!(style_index_from_i32(-1), 0);
    assert_eq!(style_index_from_i32(i32::MIN), 0);
    assert_eq!(style_index_from_i32(i32::MAX), 0);
    assert_eq!(style_index_from_i32(i32::try_from(STYLES.len()).unwrap_or(0)), 0);
}

#[test]
fn the_persisted_default_is_the_tables_first_entry() {
    // `style_index`'s miss and `style_index_from_i32`'s both answer 0, so the
    // key `VisualizerFlags` ships with has to be the key at that index — else a
    // fresh install and a corrupt one would disagree about the default style.
    // The two are spelled out independently, in `data.rs` and in the table, so
    // this compares literals rather than restating one of them.
    assert_eq!(STYLES.first().copied(), Some(DEFAULT_VIZ_STYLE));
    assert_eq!(VisualizerFlags::default().viz_style, DEFAULT_VIZ_STYLE);
}
