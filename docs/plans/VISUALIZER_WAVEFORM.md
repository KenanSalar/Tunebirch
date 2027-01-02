# Plan: a waveform that holds still, drawn as one line

Status: approved, Phases 1 to 2 done. Phase 3 waits for your go. Each phase is ticked here in its own change. The files
and lines below hold at `5abacd66`. The trace's maths was replayed on library tracks.

- [x] Phase 1: The trace holds still and follows the loudness
- [x] Phase 2: One line, drawn the way the bars are
- [ ] Phase 3: Tests

It lands on `feat/waveform-seek-bar`. The Tests phases of `VISUALIZER_BARS.md` and `SEEK_BAR_VISUALIZER.md` come after
Phase 2, which moves functions they would test.

## Context: what changes for the user

Today, in the Waveform style:
- **It flickers.** Each of the 30 pictures a second has almost nothing to do with the one before.
- **Its height follows the volume of the file.** With ReplayGain taking 9 dB off, it uses about a fifth of the strip.
- **Loud files draw past the strip's edge**, since nothing stops a sample above full scale.
- **It is an outlined ribbon**, two lines with a tint between them, the longest path of the three styles.

After Phase 1, the wave stands in place and changes shape with the music. It fills the strip for quiet and loud
files alike, and passes its edge by no more than the line's own thickness.

After Phase 2, it is one clean line, which should also be less to draw.

What keeps working: the strip's size and place, both pickers and the saved style, the fall to a flat line on pause,
the tray and minimize gates, Bars, Mirrored and the seek bar.

## Why it flickers

The trace starts at the newest upward zero crossing in a 20 ms stretch (`waveform.rs:66`). That works for a test
tone. Music crosses zero many times in 20 ms, so each tick lands on an unrelated one.

How alike two pictures in a row are (1 = the same, 0 = unrelated), median of 32 tracks:

| Start of the trace | Alike | Direction changes per picture |
|---|---|---|
| No trigger at all (35 tracks) | -0.02 | |
| **Today**, a column every 2 px | 0.05 | 125 |
| Best match with the last picture, a point every 2 px | 0.55 | 124 |
| **Best match, a point every 3 px** | **0.55** | **81** |
| Best match, a point every 4 px | 0.58 | 66 |

Picking the best of the zero crossings instead gave 0.43 where matching everywhere gave 0.53 (35 tracks), so the
crossings go altogether. Steady tones from 55 to 997 Hz stay at 0.996 or better from one picture to the next, and
41 Hz improves from 0.915 to 0.992. The cost: a pure tone can creep sideways slowly, where today it stands still.

## What it may cost

**About what today's waveform costs, and cheaper where that comes for free.** The looks decide, not the last percent.
"About" is read as within 2% of today's instructions per second on the UI thread, in both phases; anything above that
comes back to you with the numbers. No new dependency, no FFT, no shader, no extra thread, still 30 pictures a second.

## What carries over from the bars

| Bars and Mirrored | For the waveform |
|---|---|
| Height follows the loudest of late | **Yes**, the same rule and limits, Phase 1 |
| Count from the strip's width, geometry asked for live | **Yes**, Phase 2. Same callback for all three styles |
| Short relative path in device pixels | **Yes**, Phase 2. Today's string is about 9,300 bytes a tick; a line with more points than planned (320) took about 2,100 |
| Runs of 16 in one outline | Not needed, a line is one outline |
| Whole pixels, no anti-aliasing | Across only. A slanted line needs both the anti-aliasing and the tenths of a pixel |

## Decisions

The first three are product choices. Say so if you want another.

- **One line instead of the outlined ribbon.** It is what MilkDrop, corrscope, foobar2000, fooyin and Strawberry draw
  at a span this short. The tint goes. If you miss the body after seeing it, Phase 1 stands without Phase 2.
- **A point every 3 px**, each the average of the samples it covers. Fewer points and a calmer line than at 2 px, with
  sharp hits about 14% lower, which the following height makes up for. One constant, settled on a real window.
- **Quiet passages are drawn large**, as in the bars now. A fade-out still falls, the scale following at 1.5 dB a second.
- **The span stays 40 ms, the search 20 ms.** corrscope shows 40 ms, cava and Friture 50. Searching 30 ms matched
  slightly better (0.58 against 0.52) but lets the trace run later behind the sound.
- **No blending of pictures over time.** It scores higher (0.84) by smearing, and costs height.
- **No pitch detection.** rox and Furnace run an FFT for it, and matching does without one.
- **On equal matches the newest wins**, so the trace is never later than it has to be. With no last picture it takes
  the newest.

## Structure

`playback/` is `crates/tunebirch-playback/src/player/playback/`, `views/` is `crates/tunebirch-views/src/ui/visualizer/`,
`now-playing/` is `crates/tunebirch-ui/ui/components/now-playing/`.

| File | Owns |
|---|---|
| `playback/dsp.rs` | Gains `follow_loudest` and its limits, out of `spectrum.rs` (Phase 1) |
| `playback/strip.rs` (new) | `StripGeometry`, `GridAxis` and `level_at`, out of `bars.rs`: where a strip stands on the pixel grid (Phase 2) |
| `playback/waveform.rs` | The averages, the best match, the trace's levels, its point count and its line |
| `views/mod.rs` | One session shape and one figure callback for all three styles (Phase 2) |
| `views/frame.rs` | One tick per style, neither writing a path (Phase 2) |
| `now-playing/strip-figure.slint` (renamed from `bars-figure.slint`) | The `Path` setup all strips mount; the trace turns anti-aliasing on (Phase 2) |
| `now-playing/visualizer-figure.slint` (new) | The one request for a figure, whatever the style (Phase 2) |

Goes away in Phase 1: `find_trigger` and its hysteresis. In Phase 2: `Column`, `min_max_columns`, `XPrefixes`,
`write_path_commands`, `columns_for_width` and its limits, `MIN_HALF_THICKNESS`, the `wave-path` property,
`resting_wave_path`, the width handed to `tick`. Every file stays under 500 lines.

Memory: Phase 1 adds about 3 KB of averages. Phase 2 shrinks the trace's buffers from about 127 KB to about 16 KB at
48 kHz. They are held only while the strip shows.

## Prior art

Ideas only: rox is AGPLv3, fooyin and Strawberry GPLv3.
- **rox** `crates/rox-panels/src/oscilloscope.rs:272-285`: first rising crossing, and an optional pitch lock because
  that jitters. Fixed height. Not taken.
- **fooyin** `src/plugins/oscilloscope/oscilloscopewidget.cpp:649-680`: one averaged point per pixel, 1 px line, no
  trigger. The averaging is taken.
- **Strawberry** `src/analyzer/waverubberanalyzer.cpp:67-81`: one segment per sample, no trigger. Not taken.
- **MilkDrop / projectM** (`WaveformAligner.cpp`) and **corrscope** (`triggers.py`): line each picture up with the last
  one. Only that idea is taken, written as a short search of our own. None of their code, effects or libraries.
- **cava** had our trigger and replaced it in December 2026 (PR #827), because it "frequently inverts the waveform"
  (issue #826). It is also the only one found with a live automatic height.
- sonora, nori and termusic have no live waveform.

## Phase 1: The trace holds still and follows the loudness

1. `dsp.rs`: `follow_loudest(ceiling_db, loudest)` with its limits moves in. It takes the peak rather than a slice, so
   the trace can hand it an absolute one. `spectrum.rs` calls it.
2. `waveform.rs`: the 60 ms window is averaged into one and a half times as many points as are drawn. `best_match` slides
   the last trace along them, divides by each candidate's own loudness and returns the start. `find_trigger` goes. The
   columns are read from that start as before.
3. Every point is compared. Comparing one in three was meant to save work, but kept the compiler from using wide
   instructions and took five times as many on top of the old code.
4. The columns are scaled by the ceiling and held inside the strip. On pause the ceiling holds while they fall.
5. The last trace is looked up by place (`level_at`) after a resize, so a drag doesn't lose the match.
6. Measured outside the app, the old and the new code fed the same 10 s clips of 32 library tracks, 320 columns at
   30 ticks a second. Medians, with the quartiles:

   | | Before | After |
   |---|---|---|
   | Two pictures in a row alike | 0.05 (0.02 to 0.08) | 0.56 (0.49 to 0.65) |
   | Height, as recorded | 61% (46 to 82) | 72% (63 to 84) |
   | Height, 9 dB quieter | 21% (16 to 29) | 64% (59 to 77) |
   | Ticks with a sample past the strip's edge | 16% | none |
   | Analysis and path string, instructions a second | 13.0 M | 16.6 M |

   The analysis adds 3.6 M. The whole of Phase 1 added about 43 M in the app (Phase 2, step 5), over the limit: the
   taller ribbon is what costs, and it is gone again with Phase 2.
7. Tests this breaks, fixed here: in `waveform_tests.rs` the crossing ones go with their function, and the
   shifted-window one draws both frames with one analyzer.
8. Docs: the header and doc comments of `waveform.rs`, and the line on the order of the Tests phases in
   `VISUALIZER_BARS.md`.

Check by hand: a bass line, a vocal, drums, a loud master, a quiet passage, a fade-out, ReplayGain on and off, a held
synth note (the creep), a track change, a crossfade, pause and resume, a seek, a resize, a 96 kHz file, half speed.

## Phase 2: One line, drawn the way the bars are

1. `strip.rs` comes out of `bars.rs`, before its second user exists.
2. `waveform.rs`: the levels are the averages themselves, and what the next trace is matched with, so the copy Phase 1
   kept for that goes. `points_across(strip)` gives the count, and `write_trace_path`
   writes one open line: a start, then `l` with whole device pixels across and tenths down (`push_fixed::<1>`). No
   levels draw the flat line. Slint already leaves room for half the stroke, so the loudest peak's line stays inside.
3. `views/mod.rs`: `Figure` becomes the analyzer alone, the path and `settled` moving to `Session`. `wire_bars_figure`
   becomes `wire_figure` for all styles, `bars-generation` becomes `generation`, and `tick` takes only whether it plays.
   Resting needs no seed any more: with no session, the callback answers the flat line.
4. `strip-figure.slint` for every strip. `visualizer-figure.slint` asks Rust for the figure on top of it, for the
   visualizer's two kinds of drawing, and `spectrum-bars.slint` and `waveform-trace.slint` only add the paint. The trace
   keeps its stroke width and loses its fill.
5. Measured in the app, release builds of `5abacd66`, of Phase 1 and of this phase, all three carrying Slint's MCP
   server to drive them by. One passage of a 48 kHz song, a 1600 x 1000 window at 100%, the strip at 640 px, the seek
   bar's bars off. Medians of windows of 5 s, two launches a case in alternating order and one for Bars, in M of the UI
   thread's instructions per second, with the range:

   | | `5abacd66` | Phase 1 | This phase |
   |---|---|---|---|
   | Waveform | 134.6 (130.2 to 147.0) | 177.8 (165.2 to 182.0) | 135.9 (135.1 to 136.7) |
   | Mirrored | 148.4 (148.0 to 149.5) | | 148.0 (147.5 to 148.3) |
   | Bars | 141.2 (141.2 to 142.2) | | 141.3 (141.1 to 142.3) |
   | Pictures a second, Waveform | 21 | | 31 |

   **So the waveform costs 1% more than it did, and paints all its pictures where it dropped a third of them.** Bars and
   Mirrored always painted theirs. A picture takes 4.4 M instructions against 6.4 M. Why the old one dropped them wasn't
   looked into. The page these were taken on has no cover and an empty Up Next, hence less than in `VISUALIZER_BARS.md`.

   The repaints are what shows elsewhere. In the same passage the UI thread takes 2.6 to 2.7% of a core against 2.4%.
   On a fuller page, with a cover and a full Up Next, `scripts/measure-footprint.py` and its own waits give, two
   launches each, Playing, visualizer live:

   | | `5abacd66` | This phase |
   |---|---|---|
   | Anonymous memory | 39.4 and 39.4 MiB | 32.2 and 32.2 MiB |
   | GPU memory | 59 and 59 MiB | 67 and 67 MiB |
   | CPU, the whole app, of one core | 3.5 and 3.5% | 4.3 and 4.3% |

   The trace's own buffers explain 0.1 MiB of the 7. What else moved wasn't traced. In the runs above, Mirrored sat at
   the same GPU memory as the new line in both builds.
6. Tests this breaks, fixed here: the column, prefix and path ones in `waveform_tests.rs`, `push_fixed`'s move to
   `dsp_tests.rs`, `bars_tests.rs`' imports, the resting trace in `visualizer_tests.rs`.
7. Docs: `unsafe-rust.md` on the trace's two vertices per column, `frame.rs` and `audio.slint` comments, the
   `bars-figure.slint` rows in the other two plan docs.

Check by hand: the line's look at the narrowest window and maximized, 125% and 150% scaling, a resize and a sidebar drag
while playing and paused, a style switch while playing and paused, leaving and reopening Now Playing while paused,
minimize and tray, a light theme, a theme change, Bars, Mirrored and the seek bar unchanged.

## Phase 3: Tests

## Out of scope

- A tint between the line and the centre. A few lines after Phase 2, at the price of a second fill.
- Settings for span, height or line width. rox, fooyin and foobar2000 have them; here each is one more row.
- A higher rate than 30 Hz, which multiplies the repaints of the whole window.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
