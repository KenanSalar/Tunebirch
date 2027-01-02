# Plan: twice the bars in the visualizer, drawn with less work each

Status: approved, Phases 1 to 2 done. Phase 3 waits for your go. Each phase is ticked here in its own change. The
files and lines below hold at `c2fdd2f8`.

- [x] Phase 1: The bar count follows the strip's width
- [x] Phase 1.5: Bar heights follow the music
- [x] Phase 2: Bars drawn as joined outlines, in whole pixels
- [ ] Phase 3: Tests

It lands on `feat/waveform-seek-bar`, since `bars.rs` exists only there. The Tests phase of
`SEEK_BAR_VISUALIZER.md` comes after Phase 2, which changes the functions it would test. Phase 3 here comes after
Phase 2 of `VISUALIZER_WAVEFORM.md` for the same reason.

## Context: what changes for the user

Today Bars and Mirrored always draw 64 bars. A wider window only makes each one fatter, up to 8 px with a
2 px gap on a 640 px strip, while the seek bar below draws 3 px bars with the same gap.

After Phase 1 both styles draw 3 px bars with 2 px gaps, as many as fit: **128 at full width**, 96 on a
480 px strip. Below 320 px there are fewer than today (40 on the narrowest, 200 px), each wider than now.

After Phase 1.5 the bars stand lower and differ more from each other, where loud music filled the strip nearly
edge to edge. They keep their height with ReplayGain or a preamp turning the music down.

After Phase 2 nothing looks different. Each bar costs less to draw.

What keeps working: the strip's size and place, the three styles and both pickers, the fall on pause, the tray
and minimize gates, the seek bar, the Waveform style (untouched).

## What carries over from the seek bar

| Seek bar | For the visualizer |
|---|---|
| Bar count from the width (`bars_across`) | **Yes**, Phase 1. The fixed 64 is the only reason bars get fat |
| One shared bar writer | Already shared. **It can be cheaper for both**, Phase 2 |
| Bars kept in a texture (`cache-rendering-hint`) | **No.** It saves only when the window repaints and the bars didn't change. Here each tick changes them, so it would add a texture pass per tick |
| Track read ahead | No. A spectrum is of this moment |
| `animate` between heights | No. Rust smooths already, and it would repaint at the display's rate instead of 30 Hz |
| Linear heights | No. The dB scale is tuned for a live spectrum |

**The bars are not the main cost.** FemtoVG repaints the whole window on every tick, and Phase 1 measured the
split: 128 bars are about a fifth of the UI thread's work, the rest of the window the other four. So Phase 2
is there to pay for the extra bars, not to promise a big drop.

## Decisions

The first two are product choices. Say so if you want another.

- **Same bar as the seek bar, 3 px and a 2 px gap, one pair of constants.** Settled on a real window in
  Phase 1.
- **The strip stays at most 640 px wide.** Wider would add bars the bass can't fill: at 128 bars and
  44.1 kHz, the 19 below 117 Hz are already narrower than one bin of the long FFT.
- **Heights follow the music** (Phase 1.5). The top of the scale is the loudest band of late rather than a
  fixed -15 dB, and a bar is empty 50 dB under it rather than 60. So whatever lifts or lowers every band alike
  cancels out, and a single pure tone fills its bar at any count.
- **The bass keeps its height beside the rest.** A band half as wide holds half the energy, 3 dB less, except
  the lowest ones: under a bin of the long FFT a band reads one bin's worth however narrow it is. Left alone
  they would stand up to 3 dB too tall on a wide strip, so each band's gain gives back only what it lost.
- **The crossover rule is unchanged, and this is the trade to look at.** More bars means more of them too
  narrow for the short FFT: at 44.1 kHz the 186 ms window reaches up to 467 Hz instead of 228 Hz (50 of 128
  bars, today 17 of 64). If drums look late there, it is one threshold in `crossover_band`.
- **The figure decides the count and the tick analyses that many.** Only the figure knows the strip's exact
  place on the pixel grid. For the one tick after a resize each bar takes the level at its place along the
  old ones, as the seek bar's do between two songs.
- **Joined outlines are kept only if they measure lower.**

## Structure

`playback/` is `crates/tunebirch-playback/src/player/playback/`, `views/` is `crates/tunebirch-views/src/ui/`,
`ui/` is `crates/tunebirch-ui/ui/`.

| File | Owns |
|---|---|
| `playback/bars.rs` | The bar width, the count for a strip, the outline |
| `playback/strip.rs` | A level by its place |
| `playback/dsp.rs` | How the ceiling follows the loudest band |
| `playback/spectrum.rs` | Bands for the count it is asked for, the gain that keeps the bass level with the rest, and the ceiling they are read under |
| `views/visualizer/mod.rs` | The count last drawn, handed from the figure to the tick |
| `views/seek_bars.rs` | Loses its bar width and its own by-place lookup |
| `ui/globals/audio.slint`, `ui/views/now-playing-view.slint` | Lose `band-count`; the strip's cap is a plain 640 px |
| `ui/components/now-playing/strip-figure.slint` (new) | The one `Path` setup both strips mount, its viewbox in device pixels |

Goes away: `bar_pitch` with its squeezing for narrow strips, `RESTING_LEVELS`, `set_band_count`, the
`band-count` property, `NUM_BANDS` as a public constant. Every file stays under 500 lines.

Memory: the analyzer's band buffers grow by a few KB, and leave with the strip as now. The path string ends up
about as long for 128 bars as it was for 64.

## Prior art

Ideas only: rox is AGPLv3, strawberry and fooyin GPLv3.
- **rox** `crates/rox-panels/src/spectrum.rs:736-737`: the count is the width over bar and gap. Taken, and the
  same 3 px and 2 px (`crates/rox-design/src/tokens.rs:28-29`).
- **strawberry** `src/analyzer/blockanalyzer.cpp:84`: the count from the width, at most 256. The cap is not
  taken: the strip's own width bounds it.
- **fooyin** `src/plugins/spectrum/spectrumsettings.h`: the band count is a setting. Not taken (Out of scope).

## Phase 1: The bar count follows the strip's width

1. `bars.rs`: the bar's width moves in from `seek_bars.rs:20`, so `bars_across` takes the strip alone.
   `level_at(levels, place, count)` in `strip.rs` is the lookup from `seek_bars.rs`'s `approach`, 0 where there
   are no levels.
2. `write_bar_path` draws `bars_across(strip)` bars through `level_at`. An empty slice is then the resting
   strip, and `bar_pitch` goes, every count now fitting.
3. `spectrum.rs`: `analyze(sample_rate, bands)`, the band map rebuilt when either changes. `NUM_BANDS` becomes
   the private `TUNED_BANDS`, the count the dB constants were set at, read by the new gain.
4. `visualizer/mod.rs`: `StripState::drawn_count`, written by `wire_figure` and read by `wire_tick`, passed
   through `Session::advance` and `frame::bars`.
5. `audio.slint` and `now-playing-view.slint`: `band-count` out, `strip-w-max: 640px` with its new reason.
6. Measured in release builds of `c2fdd2f8` and of this phase, on the 51,012-track dev library: the same
   passage of one 48 kHz song, a 1600 x 1000 window at 100% on the 144 Hz screen, the strip at 640 px. Two
   launches per case in alternating order, three windows of 20 s in each. Medians, with the range:

   | | 64 bars | 128 bars |
   |---|---|---|
   | Mirrored, UI thread's instructions per second | 231 M (230 to 231) | 259 M (259 to 260) |
   | Bars, UI thread's instructions per second | 230 M (230 to 231) | 259 M (259 to 260) |
   | UI thread's CPU, of one core, both styles | 2.65% (2.60 to 2.68) | 2.77% (2.72 to 2.82) |
   | Anonymous memory, both styles | 37.2 to 37.4 MiB | 37.2 to 37.4 MiB |

   GPU load shows no difference over a noisy 0.5 to 4.6%, and GPU memory is 64 to 66 MiB in both. Where the
   extra 28 M go, from one instruction profile of each build in Bars:

   | | 64 bars | 128 bars |
   |---|---|---|
   | FemtoVG comparing each outline with all the others | 3.1 M | 11.2 M |
   | Parsing the path's numbers | 6.9 M | 13.2 M |
   | Writing the path's numbers | 7.4 M | 13.0 M |
   | The rest of FemtoVG's path setup, for the whole window | 28.5 M | 32.1 M |
   | The GPU driver, for the whole window | 39.6 M | 41.1 M |
7. Tests this breaks, fixed here: `bars_tests.rs` (the 64-bar widths and the squeezed strips),
   `spectrum_tests.rs` (`NUM_BANDS`, `analyze`), `visualizer_tests.rs` (the resting figure).
8. Docs: the headers and doc comments of `spectrum.rs` and `bars.rs`, the note on the strip's cap, and the
   `bars.rs` row in `SEEK_BAR_VISUALIZER.md`.

Check by hand: Bars and Mirrored at full width and on the narrowest window, a drum-heavy track (the crossover),
a bass line, heights against today's at both widths, a sidebar drag and a window resize while playing and
while paused, maximize, pause and resume, style switches, a 96 kHz file, 125% and 150% scaling, a theme
change, the seek bar's bars unchanged.

## Phase 1.5: Bar heights follow the music

1. `spectrum.rs`: `bands_from_spectrum` gives magnitudes, `follow_loudest` in `dsp.rs` moves the ceiling to the
   loudest of them at once and lets it fall 1.5 dB a second, and `level_from_magnitude` reads each band over the
   50 dB under it. No new-track signal from the audio thread: the fall covers a change of track. The ceiling stays
   between -40 dB, for near-silence, and 0 dB, for a corrupt sample in a float file, which nothing clamps
   ahead of the tap while no effect runs.
2. Measured on 48 library tracks, 25 s of each at 83 bars, through the app's own analyzer and a copy of its
   maths that matched it bar for bar:

   | | Typical bar, loud music | Typical bar, vocal | Nearly empty bars, vocal |
   |---|---|---|---|
   | -75 to -15 dB, as it was | 68% | 51% | 8% |
   | -60 to -10 dB, fixed | 52% | 32% | 19% |
   | Following, 50 dB | 55% | 34% | 18% |
   | -60 to -10 dB, fixed, music 9 dB down | 35% | 16% | 29% |
   | Following, 50 dB, music 9 dB down | 55% | 34% | 18% |

   So the range is what lowers the bars, and following keeps them there when something ahead of the tap turns
   the music down. It costs 210 instructions on the 219,650 of one analysis at 128 bands, and no memory.
3. Tests this breaks, fixed here: `spectrum_tests.rs`, where a level takes its ceiling and a band is a
   magnitude.

Check by hand: a loud track, a vocal one, a quiet passage and a fade-out, a loud track into a quiet one, silence,
pause and resume, ReplayGain on and off.

## Phase 2: Bars drawn as joined outlines, in whole pixels

`write_bar_path` closed a rectangle per bar, and FemtoVG looks for holes by comparing every outline of a path
with every other (`contour_sides` in `path/cache.rs`), so that cost grew with the square of the count. Writing
and parsing the path's numbers was the other large part.

1. `StripFigure` in `strip-figure.slint`: both strips set the same `Path` up the same way, so that is one
   component. The seek bar adds its texture hint on top.
2. **The path in whole device pixels.** An edge was a fraction of the strip, `0.4203`. Now each outline opens at
   a pixel of the window and every move after it is relative, `h-3`: shorter to write and to parse, and whole
   numbers add up exactly. The viewbox is the strip in device pixels, which `.slint` works out itself with
   `1phx`, so the callbacks still answer a plain string. This goes ahead of the joining, which only whole
   numbers let be written this way.
3. **Bars go out in runs of 16, each run one outline**: level with the first bar's foot to the last bar, then back
   around each in turn. The stretch between two bars is walked both ways, so it encloses nothing. 128 bars become
   8 outlines. Not one for all: FemtoVG fills an outline as triangles reaching back to its first corner, so the
   area the GPU touches grows with the run.
4. Wound lower edge first and closed on a vertical edge, or Slint takes it for a hole (`slint-pitfalls.md`, Paths
   and gradients). A lone bar, which the seek bar draws every second, stays a plain rectangle.
5. Measured as in Phase 1, but with windows of 5 s, the seek bar's bars off, and builds carrying Slint's MCP
   server to drive them by. The same 64-bar commit reads about 1 M above Phase 1's figure that way. Medians of two
   launches, in M of the UI thread's instructions per second, the range beside the ones that decide:

   | | 64 bars | 128, Phase 1.5 | Step 2 alone | Runs of 8 | Runs of 16 | Runs of 32 |
   |---|---|---|---|---|---|---|
   | Bars | 231.3 (230.6 to 232.1) | 259.8 | 245.9 | 226.9 | 226.1 (224.8 to 226.2) | 226.1 |
   | Mirrored | 232.4 (231.0 to 232.7) | 261.1 | 245.8 | 233.8 | 233.4 (232.6 to 233.5) | 233.5 |

   One launch of the finished code reads 227.7 in Bars and 233.4 in Mirrored. **So 128 bars cost about 4 to 5 M less
   than 64 did in Bars and 1 M more in Mirrored**, where a bar around a centre line takes up to six numbers and one
   on the baseline four. You kept it at that. Little of what is left is the writer's, from one profile in each style:

   | | 128 bars, Phase 1 | Now, Bars | Now, Mirrored |
   |---|---|---|---|
   | FemtoVG comparing each outline with all the others | 11.2 M | 0.7 M | 0.8 M |
   | Parsing the path's numbers | 13.2 M | 5.3 M | 6.8 M |
   | Writing the path's numbers | 13.0 M | 0.6 M | 1.0 M |

   The seek bar reads 9.2 M before and after, in the playlist view. CPU time and GPU load show no difference over
   their noise, and GPU memory is 63 to 65 MiB in both. Anonymous memory is the same in both. With the graphics
   driver's shader cache on, as in normal use, this phase's code reads 37 to 38 MiB at its lowest, as in Phase 1,
   but a fresh build can stand at 57 to 87 MiB for many launches, whatever its code. So the two were compared with
   that cache off, for the test alone: 75.4 and 75.5 MiB. Release builds without the MCP server, after a
   reboot and with `scripts/measure-footprint.py`, agree: with the visualizer live, 38.7 MiB before this phase and
   38.0 and 39.6 MiB after it, with startup, idle and the list view within 0.1 MiB of each other in the two full
   runs. What they read above the README's November figures is mostly notify 9's folder bookkeeping (`43e4777c`).
6. The same pixels: 180,000 random figures, all three anchors at scales from 100% to 200%, filled from the old
   string and the new one. They part only on a strip whose end lies within float noise of a pixel line, where
   the old one went by the same noise. In the app, paused captures of the whole window match to the pixel at 100%,
   125% and 150%.
7. Tests this breaks, fixed here: `path_bars` in `bars_tests.rs`, which read one rectangle per `Z`, the literals
   beside it, and the `Z` count in `visualizer_tests.rs`.
8. Docs: the comments on the writer and both strips, `unsafe-rust.md`'s note on who writes through `push_fixed`,
   and the bar string and the new file in `SEEK_BAR_VISUALIZER.md`.

Check by hand: both styles, a style switch while paused, a resize, a sidebar drag, silence and a full-scale track,
the seek bar at a track change and while seeking, the miniplayer on the aurora.

## Phase 3: Tests

## Out of scope

- **Keeping the still panels beside the visualizer in textures.** This is the seek bar's trick aimed at what
  doesn't move, and likely the larger saving: everything but the bars is about four fifths of the work. It
  costs GPU memory, about 1.3 MB for a 420 x 800 px list at 100% and four times that at 200%, against your
  rule that speed never costs memory.
- A higher frame rate than 30 Hz, which would multiply the repaints.
- A setting for the bar width or count. rox and fooyin have one; here it would be one more row.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
