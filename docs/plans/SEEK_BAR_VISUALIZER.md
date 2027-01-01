# Plan: the whole track drawn on the seek bar (#108)

Status: approved, Phase 1 done. Each phase waits for its own go and is ticked here in its own
change. The files and lines below hold at `1d847f9f`. They were read, and the bar heights were tried on
48 library tracks; nothing of Phase 2 was built, and decode times are the issue's own.

- [x] Phase 1: Reading how loud a track is along its length
- [ ] Phase 2: The bars and their switch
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
- The handle, both time labels, clicking, dragging and the keyboard work as they do now.
- A track picked by hand shows the plain bar until it's read. The next one in the queue is normally
  ready when it starts.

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
| "the handle [stays] exactly where it is" | It does, but it is 4 px wide in the accent colour, so among accent bars it vanishes. The seam mask hides that only on a plain background: over the miniplayer's artwork it is transparent (`mini-player.slint:53`). The bars need a real gap around the handle |
| "drawn again with every frame of the window" | True of a `Path`: FemtoVG parses the string and issues a draw call per bar on every frame, 30 times a second under the visualizer. **It can be avoided** with `cache-rendering-hint` (Decisions) |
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

Still open from the issue, and measured in Phase 2: a slow drive, drawing cost beside the visualizer,
memory on and off.

## What is held, and where

| Thing | Content | Size | Lives |
|---|---|---|---|
| Envelope | Mean square per 100 ms, averaged down to at most 2048 values | up to 8 KB | the last 8 tracks, in memory |
| Bar heights | Root of the average over each bar's stretch, divided by the loudest bar | a few hundred values | while the string is built |
| Bar string | One SVG path | about 35 bytes a bar | while the row is mounted |
| Textures | The strip drawn twice, played and unplayed | width × 20 px × 4 bytes each, on the GPU | while the row is mounted |

## Decisions

The first five are product choices. Say so if you want another.

- **The switch reads "Seek Bar Visualizer"**, with "Show how loud the track is along its length".
- **Bars start at 3 px with a 2 px gap, 20 px tall.** The handle stays taller at 24 px. You settle the
  spacing on a real window in Phase 2; it is one constant.
- **A 6 px gap stays clear on each side of the handle**, as wide as today's seam.
- **No fade from the plain bar to the bars.** They swap in one frame.
- **A file that fails to read keeps the plain bar**, without a message. It isn't tried again while it is
  among the last 8.
- **The bars are drawn once into a texture (`cache-rendering-hint`).** Slint redraws it only when
  something inside changes (`render_layer`, `i-slint-core/item_rendering.rs`), and the element's position
  isn't inside, so a position tick or a visualizer frame costs two textured rectangles instead of
  hundreds of draw calls. Nothing in this tree uses the hint yet, so Phase 2 starts by proving it.
- **The string depends on width, height and scale only.** The texture lands on whole pixels wherever the
  row stands, so unlike the live strip a sidebar drag rebuilds nothing.
- **Played and unplayed are two clips, not a gradient.** A plain clip is free; a gradient with moving
  stops builds a texture per position (`slint-pitfalls.md`, Rendering cost).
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
| `playback/bars.rs` (new) | `write_bar_path` and its geometry, moved, plus `bars_across(width, scale, pitch)` |
| `views/seek_bars.rs` (new) | The `SeekBars` global: seed, subscription, the bar string, the switch |
| `ui/components/now-playing/seek-bars-strip.slint` (new) | The two clips and their cached `Path`s |
| `ui/globals/audio.slint` | The `SeekBars` global, beside `Visualizer` |
| `ui/components/slider-track.slint` | `plain-track` (default true) and a `@children` slot under the handle |
| `ui/components/now-playing/seek-row.slint` | Mounts the strip in that slot |
| `ui/views/settings/animations-section.slint` | The switch's row |
| `app/services/settings/playback.rs` | `seek_bars_enabled` in `VisualizerFlags`, default false |

The slider keeps the handle, the pointer and the keyboard and never hears of envelopes, so its other two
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
  at the playhead. Taken. The plain slider stands in until it's ready. Taken.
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

1. **The cached strip first, since the drawing cost rests on it**: the strip with fixed heights in the
   player bar. Seen: crisp bars at 100% and at a fractional scale, no shift by a pixel as the split
   moves, and the `Path` not redrawn on a position tick. The hint goes on the `Path` itself, as Slint ignores
   it on a component's root. If it doesn't hold, the strip draws uncached and step 7 decides whether
   fewer bars are needed.
2. `playback/bars.rs` out of `spectrum.rs`, then `bars_across`: a whole device-pixel pitch first, then as many
   bars as fit, so the ends are short by less than one bar.
3. `SliderTrack`: `plain-track` gates the two bars and the seam mask, and `@children` sits before the handle.
4. The strip: the played clip ends 6 px before the handle's centre, the rest starts 6 px after it, on a
   whole pixel. It pins `x` and `y`, which keeps it out of the slider's own size. It mounts on
   `SeekBars.ready` and not on the string, which depends on the width and could loop the layout.
5. `views/seek_bars.rs`: the string comes from a `pure callback` with a generation, like `bars-figure`
   (`audio.slint:158`). It needs no geometry timer and no `changed` handler, which `SeekRow` can't have.
   The scale factor is a tracked property, so a move to another monitor redraws.
6. The switch: the row, its search term and divider in `animations-section.slint`, the setter beside
   `set_visualizer_enabled`, live first and then persisted. Two new strings in all 15 catalogs.
7. Measured on the 51,012-track dev library, release builds of `main` and of this branch: CPU and GPU with the
   visualizer running and the switch on, anonymous memory on and off after the settle, and the wait for a
   hand-picked track on a USB or network drive. **The limits: no measurable CPU over the switch being off,
   and under 1 MB of memory.**
8. Spacing and height settled with you on a real window, both rows, before the numbers are final.
9. Tests this breaks, fixed here: the `write_bar_path` cases move from `spectrum_tests.rs` to `bars_tests.rs`, and
   `visualizer_tests.rs` imports from the new module.
10. Docs: `ui-patterns.md` gains the strip and the slider's slot; `slint-pitfalls.md` gains what
    `cache-rendering-hint` redraws on and that a component root ignores it; README's feature list gains a
    line; the comments in `spectrum-bars.slint` and `animations-section.slint` that name what moved.

Check by hand: a quiet intro and a loud middle, a track of silence (a row of square marks), a very short
and a two-hour file, a cue album track by track, drag, click, arrow keys and wheel, a hand-picked track
(plain, then bars), radio and back, the switch on and off mid-track and after a restart, sidebar drag and
window resize, a Material You colour change, the miniplayer with and without its artwork background, light
and dark themes, the narrowest window, German, and the volume and preamp sliders unchanged.

## Phase 3: Tests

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
