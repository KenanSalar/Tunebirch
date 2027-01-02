# Plan: the whole track drawn on the seek bar (#108)

Status: approved, Phases 1 to 2.6 done. Each phase waits for its own go and is ticked here in its own
change. The files and lines below hold at `1d847f9f`. They were read, and the bar heights were tried on
48 library tracks.

- [x] Phase 1: Reading how loud a track is along its length
- [x] Phase 2: The bars and their switch
- [x] Phase 2.5: The switch on the welcome card
- [x] Phase 2.6: The bar playing fills evenly
- [ ] Phase 3: Tests

All of it ships in one PR, which you open once every phase has landed on `feat/waveform-seek-bar`.
Phase 1 shows nothing by itself.

## Context: what changes for the user

Today the seek bar is a flat line, in the player bar and in the miniplayer. It says where you are and
nothing about the track, so finding a remembered spot is click, listen, click again. The visualizer
draws the audio well, but only the moment playing and only on Now Playing.

After Phase 1, nothing looks different. With the setting on in `settings.json`, the log names each track
read and how long it took.

After Phase 2:
- **A "Seek Bar Visualizer" switch** stands in Settings, Appearance, under the visualizer's own rows. Off
  by default.
- With it on, the seek bar is a strip of still, centred bars, each as tall as the track is loud there.
  The played part is in the accent colour, the rest in the track colour.
- There is no handle: the bar between the two colours is where the track is. The plain bar keeps its own.
- Both time labels, dragging and the keyboard work as they do now. A click always seeks, where beside the
  plain bar's handle it grabs that instead.
- At a track change each bar moves from its old height to its new one, up or down. For a track picked by
  hand they wait as they are until it's read, and shrink to their smallest if that takes over a second.
  The next one in the queue is normally ready at its start.

After Phase 2.5, the welcome card's Appearance step ends with the same switch, so a new user meets it.

After Phase 2.6, no bar is cut in two colours. The bar playing turns from the track colour to the accent as a
whole, by the same amount every second.

What keeps working: the visualizer on Now Playing, the volume and Settings sliders (they share the seek
bar's slider), radio's row, playback. Switched off, no file is read, no shape is held and the same
elements are drawn as today.

## Does it fit, and is the issue correct?

It fits: no network, no migration, no new crate edge, and off it costs one parked task. The issue holds
up, its choice of averages over peaks included. These points need correcting or adding:

| Issue says | What the source says |
|---|---|
| "the same centre-anchored bars the visualizer draws" | The writer can be shared: `write_bar_path` with `BarAnchor::Centre` takes any levels (`spectrum.rs:445`). **The height scale can't.** Mirrored is in dB (`spectrum.rs:129`), which over a whole track gives the solid block the issue warns of. Heights here are linear |
| "one bar every few pixels" | The live strip has a fixed 64 bands and only fattens them (`spectrum.rs:24`). A count from the width is new, and has to be worked out in device pixels: `band_pitch` rounds the pitch down and parks the rest at both ends (`spectrum.rs:499`), which at 125% scaling would leave a 1000 px strip about 20 px short on each side |
| "the handle [stays] exactly where it is" | On the plain bar only. The bars show the position themselves by where the colour changes, so a handle among them repeats it. Your decision, once Phase 2 was built |
| "drawn again with every frame of the window" | True of a `Path`: the string is parsed and every bar drawn again on every frame, 30 times a second under the visualizer. **It can be avoided** with `cache-rendering-hint` (Decisions) |
| "anything else that can't be seeked" | Radio is the only such source (`types.rs:54`) and its row isn't mounted. A track with no known length disables the slider (`seek-row.slint:51`), so that one keeps the plain bar too |
| (missing) | **When the queue moves, the next track's record may not be loaded yet.** `tasks/queue_window.rs:71-74` is the one place that knows it is |
| (missing) | **What plays can change without the queue moving**: a start that waited for its record (`tasks/queue_window.rs:78`), and a station or a return from one (`state/station.rs:19`). So what to read is asked of the player on each of its publishes |
| (missing) | **ReplayGain's measuring can't supply this.** It is opt-in, skips tagged tracks and reads each file once ever |
| (missing) | **A read can't be stopped while the file is opening**, or while an MP3 cue image is walked to its track. So reads never overlap, or skipping on a network drive would pile up threads |

An earlier plan for this issue (`git show 71d217f9:docs/plans/STATIC_SEEK_VISUALIZER.md`) was dropped. It had
a disk cache, a library-wide pass and a second band of bars, all of which the issue now rules out.

"Drawn from the peaks instead, a lot of modern masters come out as one solid block": checked on 48
library tracks of 1 to 10 minutes, 300 bars each against the track's loudest, decoded with ffmpeg.

| Bar height from | Typical bar | Tracks with over half their bars above 90% |
|---|---|---|
| Average, linear | 0.58 | 0 of 48 |
| Peak | 0.75 | 10 of 48 |
| Average, 60 dB scale | 0.92 | 32 of 48 |

So averages on a linear scale, with no curve on top.

Open from the issue and measured in Phase 2 (its step 7): a slow drive, drawing cost beside the visualizer,
memory on and off.

## What is held, and where

| Thing | Content | Size | Lives |
|---|---|---|---|
| Envelope | Mean square per 100 ms, averaged down to at most 2048 values | up to 8 KB | the last 8 tracks, in memory |
| Bar heights | Root of the average over each bar's stretch, divided by the loudest bar | a few hundred values | two lists, the last drawn and the ones it moves from, kept once a strip has been drawn |
| Bar string | One SVG path | at most about 20 bytes a bar | while the row is mounted |
| Textures | Three of the strip: all the bars, the played ones, and the bar playing | width × 28 px × 4 bytes each, on the GPU | while the row is mounted |

## Decisions

The first five are product choices. Say so if you want another.

- **The switch reads "Seek Bar Visualizer"**, with "Show how loud the track is along its length".
- **Bars start at 3 px with a 2 px gap, 28 px tall.** 28 px is what the miniplayer's row has anyway beside
  its buttons, so neither player moves. You settle the spacing on a real window in Phase 2; it is one constant.
- **Every bar is centred on the same point to the pixel** (`BarAnchor::ExactCentre`), one row given up where
  the height and the bar width aren't both odd or both even. Mirrored keeps its own half-pixel lean.
- **No handle and no gap among the bars.** The plain bar, the volume and the Settings sliders keep theirs.
- **The bar look stays while a track is being read**, where the issue has the plain slider show until then.
  Seen in the app, that slider was up for a split second on every song picked by hand and looked like a bug.
  The bars rest at their smallest instead, so the task tells "being read" from "can't be read".
- **Each bar moves from its old height to its new one over 0.2 s**, up or down, from wherever it is when a
  change cuts another short. The old heights are held while the new track is read, so a song makes one move
  rather than a shrink and a growth, but for a second at most: a long file would show the wrong song's bars.
- **A file that fails to read goes to the plain bar**, without a message. It isn't tried again while it is
  among the last 8.
- **The bars are drawn once into a texture (`cache-rendering-hint`).** Slint redraws it only when
  something inside changes (`render_layer`, `i-slint-core/item_rendering.rs`), and the element's position
  isn't inside, so a position tick or a visualizer frame costs three textured rectangles instead of
  hundreds of draw calls. Nothing else in this tree uses the hint, so Phase 2 counts the redraws. Counted,
  every position tick did redraw it: the elapsed label was measured by its text, and re-laying the row marks
  the bars' width changed at the same value. Both labels now have a width of their own. The bar playing has a
  texture to itself, and a tick redraws that one, a single rectangle.
- **The string depends on width, height and scale only.** The texture lands on whole pixels wherever the
  row stands, so unlike the live strip a sidebar drag rebuilds nothing.
- **The played bars are drawn over all of them, under one clip from the strip's left edge.** So every copy
  starts at the same place and they can't round to different pixels, as a clip moved along with the position
  would at 125%, 150% and 175%. A plain clip is free; a gradient with moving stops builds a texture per
  position (`slint-pitfalls.md`, Rendering cost).
- **The bar playing is a figure of its own, faded through its colour** (Phase 2.6). Cut from all the bars by a
  clip from the left edge, it would lie under the played ones too, and the miniplayer's colour is translucent on
  the aurora: they would brighten as each bar filled and drop back at the next.
- **The position is counted in bars, and the bar playing changes colour as a whole** (Phase 2.6). Measured in
  pixels, two fifths of the time went by in the gaps with nothing to colour. A bar's height stands for its gap's
  stretch of the track too, so its colour now covers the same stretch.
- **It moves on the one-second position tick and isn't eased**, as the plain bar's handle.
- **One read at a time, on its own low-priority thread.** The playing track goes first. A track left
  behind is told to stop, and the next read starts once it has. `spawn_blocking` can't be cancelled
  and isn't for CPU work (`tokio.md`).
- **The decoder is the one playback uses** (`FileDecoder::open_track`), so a cue track gives its own part
  with no extra code.
- **Loudness is averaged over the channels' energy, not a mono mix**, which would cancel out-of-phase
  stereo and draw it silent (`silence.rs:55`).
- **Named `TrackEnvelope`**: `Shape` is already channels and rate (`source/audio.rs:21`), and "waveform" is a
  visualizer style.
- **No delay before reading.** A skipped track costs an open and a block or two.

## Structure

`audio/` is `crates/tunebirch-audio/src/`, `core/` is `crates/tunebirch-core/src/`, `app/` is `crates/tunebirch-app/src/`,
`playback/` is `crates/tunebirch-playback/src/player/playback/`, `views/` is `crates/tunebirch-views/src/ui/`, `ui/` is
`crates/tunebirch-ui/ui/`.

| File | Owns |
|---|---|
| `core/entities/envelope.rs` (new) | `TrackEnvelope`: the cap of 2048, and `bar_levels(count)` |
| `audio/blocks.rs` (new) | `Blocks`: a decoder read a block at a time with the stop check, and `Stopped` |
| `audio/envelope.rs` (new) | `read_envelope(track, stop)`: one mean square per 100 ms |
| `app/state/seek_bars.rs` (new) | `SeekBarsControl`: the switch and the playing track's envelope |
| `app/tasks/seek_bars.rs` (new) | The worker: what to read next, the thread, the last 8 |
| `playback/bars.rs` (new) | `write_bar_path`, moved, plus `bars_across(strip)`, `bar_playhead(strip, played)` and `write_one_bar` |
| `playback/strip.rs` (new) | The strip's geometry and its pixel grid, shared with the visualizer |
| `views/seek_bars.rs` (new) | The `SeekBars` global: seed, subscription, the bar string, the playhead, the switch |
| `ui/components/now-playing/seek-bars-strip.slint` (new) | The three cached figures and the clip over the played one |
| `ui/components/now-playing/strip-figure.slint` (new) | The `Path` setup it shares with the visualizer |
| `ui/globals/audio.slint` | The `SeekBars` global, beside `Visualizer` |
| `ui/components/slider-track.slint` | `plain-look` (default true) and a `@children` slot for a look that replaces it |
| `ui/components/now-playing/seek-row.slint` | Mounts the strip in that slot |
| `ui/views/settings/animations-section.slint` | The switch's row |
| `ui/globals/seek-bars-text.slint` (new) | `SeekBarsText`: the words both of the switch's rows print |
| `ui/components/onboarding/appearance-panel.slint` | The switch's row on the welcome card |
| `app/services/settings/playback.rs` | `seek_bars_enabled` in `VisualizerFlags`, default false |

The slider keeps the pointer and the keyboard and never hears of envelopes, so its other two
mounts change nothing. Both seek bars get the look from the one `SeekRow`. #211's chapter marks can go in
the same slot, over either look.

Collapsed first, in the phase that needs it:
- The stop, fill, empty loop is written in `loudness/mod.rs:96-108` and `silence.rs:163-174`, and this would
  be the third. It moves to `audio/blocks.rs` and all three share it, `Stopped` with it (Phase 1).
- The bar writer moves out of `spectrum.rs` (lines 374 to 524) before its second user arrives (Phase 2).

Line cap (700): `spectrum.rs` (528) loses about 150 lines. `settings.slint` (669) isn't touched and
`app-window.slint` (655) only gets a name on two existing lines. No other file this plan grows is over 500.

## Prior art

Ideas only: fooyin, strawberry and sonora are GPLv3, rox and nori AGPLv3.
- **strawberry** `src/waveform/waveformproxystyle.cpp:281-302`: draws the strip once per colour and clips the two
  at the playhead. Taken. The plain slider stands in until it's ready. Not taken, once seen (Decisions).
- **fooyin** `src/plugins/wavebar/waveformgenerator.cpp:209-222`: seeks to the cue track's offset and asks for a
  stop between buffers. Taken. Ignores clicks until there is data. Not taken: seeking never depends on it.
- **rox** `crates/rox-design/src/tokens.rs:28-29`: 3 px bars, 2 px gaps. Taken as the starting point. Curves
  the heights. Not taken: the table above doesn't need it.
- **sonora** `crates/views/src/screens/song/waveform.rs:869`: stretches each song over its own quiet-to-loud range.
  Not taken: a steady track would look as varied as a changing one.
- fooyin, strawberry and rox keep their shapes on disk or in a database. Not taken, as the issue says. None
  of the three reads the next track ahead; the issue asks for it.

## Phase 1: Reading how loud a track is along its length

1. `audio/blocks.rs`: `Blocks` and `Stopped`, with `loudness` and `silence` moved onto it. Their results stay
   identical, which their existing tests hold. The engine's `silence_scan.rs` and the loudness pass take
   `Stopped` from there too.
2. `TrackEnvelope` in core. One averaging function serves both the cap and the bars. A silent track gives
   all zeros rather than dividing by zero, a track shorter than its bars repeats values, and a stretch
   that isn't finite counts as silence, a float file being able to hold a NaN.
3. `read_envelope` in audio. Anything but a clean finish (`Ended::Finished`) gives no envelope.
4. The setting in `VisualizerFlags`, and `SeekBarsControl` on `AppState`, seeded from it at boot. The switch is
   a `watch<bool>`, so its value and the worker's wake are one thing.
5. `playing_and_next(state)` beside `window_ungained` in the engine's `summary_sync.rs`: empty when a station or
   nothing is on the deck, the playing track twice under Repeat One. `queue_window` bumps
   `AppState::queue_window_filled` after every fetch, the next track's record landing without a player publish.
6. The worker in `app/tasks/seek_bars.rs`, spawned in `boot/tasks.rs`. It wakes on the switch, a player publish,
   that bump and the end of a read, and on the switch alone while off. On every wake: publish the playing
   track's envelope or nothing, then compare the running read with the first wanted track not held. Stop
   it if they differ, start one if none runs. Switched off, it stops the read and drops what it holds.
   The thread is `seek-bars`, lowered through `background_priority`. Needs `lru` in the app's manifest and `Hash`
   on `TrackAudio`.
7. A debug log line per read: the track, how long it took, or that it was stopped.
8. Test this breaks, fixed here: the `Stopped` import in `silence_tests.rs`.
9. Docs: `unsafe-rust.md`'s `background_priority` row names the loudness pass alone; `audio/lib.rs`'s header lists
   what is measured off the decode; the app manifest's note on `tunebirch-audio`.

Check by hand, with `seek_bars_enabled` and `verbose_logging` set to true in the dev data folder's
`settings.json` and the log open: a track start reads it and then the next, the next start reads only one
more, going back reads nothing, ten quick skips stop the reads left behind and read the track they land on,
a cue track reads in a fraction of its whole file's time, radio reads nothing new, a launch with a station
restored reads the library track once the station is stopped and play pressed, a shuffle toggle reads the
new next, and set back to false nothing is read.

## Phase 2: The bars and their switch

1. **The cached strip, since the drawing cost rests on it.** Seen in the running app: crisp bars at 100% and
   at a fractional scale, no shift by a pixel as the split moves, and the `Path` not redrawn on a position
   tick, counted as calls to `render_into_layer` under gdb (Slint's own layer count skips a texture it
   reuses). If it doesn't hold, the hint is one line to drop, and step 7 decides whether fewer bars are needed.
2. `playback/bars.rs` out of `spectrum.rs`, then `bars_across`: a whole device-pixel pitch first, then as many
   bars as fit, so the ends are short by less than one bar.
3. `SliderTrack`: `plain-look` gates the two bars, the handle and its mask, and with it off every press seeks.
4. The strip: all the bars in the track colour, and over them the played ones, clipped at the position. The
   clip reaches a pixel past the bars, or the texture's rounded position would shave a row off the loudest.
   The mount pins `x` and `y`, which keeps the strip out of the slider's own size. It mounts on
   `SeekBars.has-bars` and not on the string, which depends on the width and could loop the layout.
5. `views/seek_bars.rs`: the string comes from a `pure callback` with a generation, like the
   visualizer's `figure` (`audio.slint`). It needs no geometry timer and no `changed` handler, which `SeekRow` can't have.
   The scale factor is a tracked property, so a move to another monitor redraws.
6. The switch: the row, its search term and divider in `animations-section.slint`, the setter beside
   `set_visualizer_enabled`, live first and then persisted. Two new strings in all 15 catalogs.
7. Measured on the 51,012-track dev library, release builds of `main` and of this branch: CPU and GPU with the
   visualizer running and the switch on, anonymous memory on and off after the settle, and the wait for a
   hand-picked track on a USB or network drive. **The limits: no measurable CPU over the switch being off,
   and under 1 MB of memory.** Both met, same song, same view, at 144 Hz:

   | | `main` | Switch off | Seek bar on |
   |---|---|---|---|
   | Playlist view, CPU of one core (3 to 4 runs of 50 s) | 0.41% | 0.39% | 0.40% |
   | Playlist view, anonymous memory | 36.4 MiB | 36.7 MiB | 36.7 MiB |
   | Beside the visualizer, UI thread's instructions per second (3 runs of 40 s) | 215 M | 212 M | 211 M |
   | Beside the visualizer, UI thread's CPU | 2.55% | 2.56% | 2.52% |
   | Beside the visualizer, anonymous memory | 37.7 MiB | 38.2 MiB | 37.7 MiB |

   GPU load shows no rise over a noisy 0.5 to 3.2%; GPU memory is about 2 MiB higher in the playlist view. A
   seek is heard after 82 to 83 ms here and 83 to 85 ms on `main` (medians of two runs of 20), and one made
   while the track is still being read after 60 to 112 ms, against 64 to 111 ms. A song reads in about 0.15 s and
   a two-hour MP3 in 5.2 s. The slow drives were imitated by limiting the app's read speed: a 9 MB song takes
   0.37 s at 30 MB/s and a 3 MB one 0.8 s at 5 MB/s, so past about 4 MB on such a share the bars rest first.
8. Spacing and height settled with you on a real window, both rows, before the numbers are final.
9. Tests this breaks, fixed here: the `write_bar_path` cases move from `spectrum_tests.rs` to `bars_tests.rs`, and
   `visualizer_tests.rs` imports from the new module.
10. Docs: `ui-patterns.md` gains the strip and the slider's slot; `slint-pitfalls.md` gains what
    `cache-rendering-hint` redraws on; README's feature list gains a line; the comments in
    `spectrum-bars.slint` and `animations-section.slint` that name what moved.

Check by hand: a quiet intro and a loud middle, a track of silence (a row of square marks), a very short
and a two-hour file, a cue album track by track, drag, click, arrow keys and wheel, a hand-picked track
(the old bars, then its own), a file that can't be read (plain), radio and back, the switch on and off
mid-track and after a restart, sidebar drag and window resize, a Material You colour change, the
miniplayer with and without its artwork background, light and dark themes, the narrowest window, German,
and the volume and preamp sliders unchanged.

## Phase 2.5: The switch on the welcome card

- **It stands on the Appearance step**, where Settings has it too. The features step holds only what uses
  the network.
- **Installs that have seen the card aren't shown it again**: `ONBOARDING_VERSION` stays, as it did for the
  Startup step.

1. `SeekBarsText` takes the label and the description out of `animations-section.slint`, before the card
   becomes their second reader.
2. The row in `appearance-panel.slint`, on the same `SeekBars.enabled` and `set-enabled` as the Settings row,
   so no Rust changes.
3. The catalogs' source references, no text being new.
4. Docs: README's first-run card and seek bar lines.

Check by hand, the card opened from Settings, About: the row's divider in line with the others, the switch
flipped with a track playing, the same state in Settings both ways round and after a restart, the Settings
search for "seek bar", Tab from the accent dots and Space, a short window, German, a light theme.

## Phase 2.6: The bar playing fills evenly

Seen in use: some bars took three ticks to fill and some two, and between two bars nothing moved for seconds.
On a 289 px strip in a 6:15 song, each bar filled in three steps of a pixel and then stood still for 4 s. The clip
followed the position in pixels, and a tick moves it by less than one there.

1. `BarRow` in `bars.rs`: the count and the first bar's place, which `bars_across` and `write_bar_path` each
   worked out.
2. `bar_playhead(strip, played)`: where the bars played through end, which bar is playing, and how much of it is
   behind. The end stands halfway into a gap, so the clip touches no bar.
3. `write_one_bar`, and the `playhead` callback, which hands over the bar playing as a figure at the heights
   `figure` draws. A third layer in the strip draws it, as strong as the share behind.
4. Docs: the `cache-rendering-hint` entry in `slint-pitfalls.md`.

Check by hand: a track's start and end, drag and click, a track change, pause and resume, the miniplayer without
its artwork background and with it, on the aurora and on the blurred cover, a light theme, 125% and 150%.

## Phase 3: Tests

After Phase 2 of `VISUALIZER_BARS.md`, which changes the bar writer both strips share, and Phase 2 of
`VISUALIZER_WAVEFORM.md`, which moves `StripGeometry` and `level_at` out of `bars.rs`.

## Out of scope

- From the issue: remembering shapes between sessions, reading the library ahead, more styles, per-track
  colours.
- #211's chapter marks. Not in the tree yet, so there is nothing to carry over; the slot is ready for them.
- Pausing the reads while the window is hidden in the tray. The app crate can't see that today, and it
  would save one short read per song.
- A time shown while hovering the bar. The issue doesn't ask for it.
- Noticing a file replaced at the same path during a session. Its old bars stay until it leaves the
  last 8 or the app restarts.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and every catalog finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
