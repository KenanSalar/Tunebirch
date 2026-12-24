# Plan: tighter crate boundaries

Status: Phases 1 to 8 are done, Phase 9 is next. Each phase is ticked here in its own change.

- [x] Phase 1: banned calls, held by Clippy
- [x] Phase 2: the crate graph and the player's lock rule
- [x] Phase 3: online clients handed out behind their switch
- [x] Phase 4: the player's vocabulary in `tunebirch-core`
- [x] Phase 5: `tunebirch-thumbnails`, and a backend without Slint
- [x] Phase 6: `tunebirch-media`, and a database only its own crate can open
- [x] Phase 7: `tunebirch-updater`
- [x] Phase 8: `tunebirch-lyrics`
- [ ] Phase 9: Tests

## What changes for the user

Nothing in the app: no screen, setting, file on disk or network request changes. What changes is
what a contributor can get wrong.

Today:
- A call the tree bans (`open::that`, a hand-built file dialog, a second image resampler) compiles.
  A test that reads the source as text finds it later, and misses it under a renamed import.
  `Response::bytes()` and `.json()` are left to review.
- Adding `tunebirch-store` to the `tunebirch-views` manifest passes every gate, and that line is
  the whole of "the UI can't reach the database".
- `execute_actions`, half of a pair that is only safe under one lock, is public.
- Any `reqwest::Client` can ask the radio directory, AutoEq or the lyrics directory, whatever the
  user's switch says. Three tests look for the module names instead.
- A radio stream opens on a client no switch was asked for. What stops one with Radio off is a check
  further up, and the player having been stopped when the switch moved.
- Scrobbling, Discord and the OS media controls depend on the audio engine for a few plain types.
- The database and everything built on it carry the UI toolkit, through two files in
  `tunebirch-artwork`.
- The tag reader, the scanner and the file watcher share a crate with the database, so any of them
  could open a transaction. None does.

After this lands:
- A banned call fails Clippy at its own line, with the replacement named. The places allowed to make
  one say why, and that note fails once it's stale.
- A new edge between two crates fails until the graph's table says it's meant, and so does one
  nothing uses.
- The lock pair, the online switches and the integrations' reach are held by types and manifests.
- A fetch behind the Radio, AutoEq, lyrics lookup or artist pictures switch needs a client only that
  switch hands out, and off it hands out none. Opening a radio stream is one of them.
- Everything below the UI builds without Slint, so another front end could sit on it.
- The crate that reads and writes music files can't reach the database.
- The updater can't see the library or its database, and a lyrics parser can't see the app.

What keeps working:
- Every rule held today, by the same test or by something stricter.
- One command as the gate, and zero Cargo features (ADR 18).
- No crate re-exports another's items (ADR 17), so some imports change path.
- Every update, the first one across this change included: the manifest, the signatures, the file
  names and `--version` stay as they are.

## Decisions

- **The strongest tool that can hold a rule holds it**: a missing manifest line, then visibility or a
  type, then Clippy, then a walk over the text. ADR 36 already says so for the compiler. It rules
  out a lint because writing one needs nightly or a driver crate, which doesn't hold for the ones
  Clippy lets a config fill in: `disallowed-methods`, `disallowed-types` and `disallowed-macros` run
  on the pinned 1.100.1.
- **One `clippy.toml`, at the root.** A file inside a crate replaces the root's rather than adding to
  it, so the thresholds and the bans would have to be copied into each.
- **An allowed site carries `#[expect]` with its reason, on the statement**, so a second call in the
  same function still fails. It replaces the walks' exact counts, and fails once its call is gone.
  Deleting the two together passes, so a call that must stay needs more than that. There are two:
  - `set_parent`: `file_dialog::parented` carries its `#[expect]` on the function, which it has to
    anyway, its return type naming a banned type. Deleting the call alone then fails.
  - the decode cap: `capped_limits` becomes private, so no reader is left outside `image_decode` to
    forget it.
- **A ban that stops resolving fails.** Clippy only warns about one, and still exits 0 under
  `-D warnings`. A ban with an allowed site fails anyway, its `#[expect]` going stale. One with none
  would go quiet, so two things catch it:
  - the composite both Clippy jobs run fails on `allow-invalid = true`, the hint Clippy prints
    whether the path is missing or names the wrong kind of item;
  - a test holds each ban's first segment to `std`, a workspace dependency or a member, Clippy
    printing nothing at all for a crate it doesn't know.
- **`reqwest::Client::new` isn't banned.** Tests build their own client at dozens of sites, each of
  which would need an `#[expect]`. The two "builds no client of its own" walks stay.
- **The graph is an equality per crate**, in `workspace_shape.rs`: exactly these members, and Slint
  where a crate names it. Every dependency table counts but the dev ones, tests being free to reach
  further. An equality with the manifest can't see an edge nothing uses, so the test also looks for
  each edge's name in the crate's own source.
- **A fetch behind a switch takes `SwitchedClient<S>`, and only the switch hands one out.** `S` names
  the switch: `Radio`, `AutoEq`, `LyricsLookup` or `ArtistPictures`. So a client let through by one
  switch can't ask another's directory.
  - The switch is a type too: `OnlineSwitch<S>`, around the `SharedFlag` it is today. Both sit in
    `tunebirch-core`, where views can name them and `tunebirch-net` can take one.
  - `SwitchedClient`'s one constructor takes the `OnlineSwitch<S>` and the shared client's cell, and
    answers `None` with the switch off. So a second reader of the flag is harmless, and a lookup that
    is off never builds the client.
  - What the type leaves open is a switch built on. `clippy.toml` bans `OnlineSwitch::new`, and only
    `AppState` and the tests carry an `#[expect]` for it.
  - It owns its clone of the client, which is a refcount: a stream reconnects from its feed thread,
    and artist pictures fetch from spawned tasks.
- **The player's published types move down to `tunebirch-core`, not into a crate of their own.** They
  hold only `TrackSummary` and convert from `RadioStation`, both there already, and everything that
  reads them depends on it. The state, the queue and the sinks stay in the engine. The cost is that
  an edit to a view model rebuilds everything above core, where today it starts at the engine.
- **The thumbnail cache keeps its Slint buffers and moves out whole.** ADR 33's reason for them
  stands: a hit costs a refcount, not a copy. What changes is who sits above them: only the UI and
  the binary, where the database does today. The palette goes with the cache, the UI being all that
  reads it.
- **It gets a crate of its own rather than a folder in `tunebirch-views`**, though only views and the
  binary use it. Inside views the cache could reach the application state, and its tests would wait
  for the Slint build.
- **The Material You task moves up to `tunebirch-views`.** It is the one background task that reads
  a thumbnail, and its only listener is `ui::appearance`, which then spawns it itself.
- **`tunebirch-media` sits below the store.** The write carves an image's cue sheet inside its own
  transaction, so the database has to see the sheets, and nothing about a file needs the database.
  It isn't called ingest, `queries/ingest.rs` being the half that writes.
- **A cue plan is readable from outside the crate and can't be built there.** The store needs what
  is crate-private today, and `tunebirch-app` sees whatever the store does. So the fields stay
  private behind read-only methods, and `settle` stays the one way to a plan.
- **`run_check` stays in `tunebirch-app`.** It is the only updater file that reads settings, and it
  ties a check to what gets recorded. Everything it calls moves, so the new crate needs no trait and
  no callback to reach settings.
- **The lyrics draft splits where the disk starts, into two types.** `Draft` is the text, its layout
  and every edit, and moves with the parser, which keeps the layout types private to the new crate.
  `OpenDraft` stays in `tunebirch-app`: a `draft` field, what it expects to find on disk and the kept
  nudge, with opening, resuming and saving.
- **The lyrics crate is for what the parser can reach.** `tunebirch-app`'s manifest argues against
  one, on the ground that a private module is already unreachable from outside. That is about who can
  reach the parser. Inside the app the parser can name the state, the database and the network, and
  no visibility stops it.
- **New crates are flat**: `tunebirch_updater::check`, not `tunebirch_updater::services::updater`.
  The longer paths elsewhere date from before the split. A walk then reads their files as
  `tunebirch-media/scan_pool.rs`, the crate's name standing in for the folder, so an exemption naming
  one changes shape and not only prefix.

## Structure

Paths are under `crates/` unless they start at the root.

| File | Owns |
|---|---|
| `clippy.toml` (root) | every banned call, type and macro, each with its reason and replacement |
| `.github/actions/cargo-clippy/` (new) | the gate as CI runs it, failing on a ban that doesn't resolve |
| `tunebirch/tests/workspace_shape.rs` | the allowed edges, one entry per crate, and each ban naming a crate that exists |
| `tunebirch-artwork/src/media/image/image_decode.rs` | every decode under the cap, the one that also answers the format included |
| `tunebirch-engine/src/player/engine/actions.rs` | `execute_actions`, `pub(crate)` |
| `tunebirch-engine/src/player/engine/state/mod.rs` | `republish`, the publish with no change behind it |
| `tunebirch-core/src/utils/shared_flag.rs` (new, from `state/signal.rs`) | `SharedFlag` |
| `tunebirch-core/src/utils/online_switch.rs` (new) | `OnlineSwitch<S>` and the four switches `S` can name |
| `tunebirch-net/src/services/net/switched_client.rs` (new) | `SwitchedClient<S>`, built only from a switch that is on |
| `tunebirch-app/src/library/{radio,correction,lyrics}/mod.rs` | what each says when its switch is off |
| `tunebirch-app/src/state/contexts.rs` | Radio's switch, carried beside the client's cell for the stream |
| `tunebirch-core/src/player/mod.rs` (new) | what the folder is, and its modules |
| `tunebirch-core/src/player/status.rs` (new) | `PlaybackStatus`, `RepeatMode` |
| `tunebirch-core/src/player/now_playing.rs` (new) | `RadioNowPlaying`, `SourceId`, `SourceSummary`, `Announcement` |
| `tunebirch-core/src/player/view_model.rs` (new) | `PlayerViewModel`, `QueueViewModel`, `PositionTick` |
| `tunebirch-core/src/player/events.rs` (new) | `PlayerEvent`, `EventSink`, `MediaControlsSync` |
| `tunebirch-core/src/player/levels.rs` (new) | the volume and speed bounds, the volume conversion both ways |
| `tunebirch-core/src/player/fixtures.rs` (new) | `test_track`, `test_station`, `test_view_model`, `#[doc(hidden)]` as the engine's are |
| `tunebirch-engine/src/player/engine/{types,sinks,fixtures,state/view_model}.rs` | what's left: `PlaybackSource`, the persisted queue, `PlayerSinks`, the queue fixtures, building a view model from the state. `sinks.rs` is `event_sink.rs` renamed, and `now_playing.rs` empties and goes |
| `tunebirch-thumbnails/` (new) | the decoded cover cache and the palette read from a cover, on Slint's pixel buffers |
| `tunebirch-artwork/` | decoding, resizing, storing and sweeping covers, with no toolkit |
| `tunebirch-views/src/ui/appearance/cover_palette.rs` (from `tasks/material_you.rs`) | the task that turns the playing cover into a palette |
| `tunebirch-views/src/ui/appearance/install.rs` | spawning that task, with the state it shares with the pickers |
| `tunebirch-media/` (new) | reading and writing tags, finding and watching music files, cue sheets |
| `tunebirch-store/` | the database: its schema, its queries and every write |
| `tunebirch-core/src/utils/path_case.rs` (new) | whether two spellings of a path name one file |
| `tunebirch-media/src/fixtures.rs` (new) | `make_test_metadata`, `#[doc(hidden)]` like the player's |
| `tunebirch-updater/` (new) | checking, downloading, verifying and installing a release |
| `tunebirch-app/src/services/update_check.rs` (from `updater/run.rs`) | `run_check`: one check and what gets recorded |
| `tunebirch-platform/src/services/platform/install_kind/` | `can_self_update`, beside `is_system_install` |
| `tunebirch-lyrics/` (new) | reading and rewriting LRC and TTML, romanizing, `Draft` and its edits |
| `tunebirch-app/src/library/lyrics/timing/` | `OpenDraft`: opening a draft, checking it against the disk, saving it |

The edges that change, by phase:

| Phase | Crate | Change |
|---|---|---|
| 4 | `tunebirch-integrations` | loses `tunebirch-engine`, and playback and audio behind it |
| 5 | `tunebirch-thumbnails` | new: `artwork`, `core` |
| 5 | `tunebirch-views`, `tunebirch` | gain `tunebirch-thumbnails` |
| 5 | `tunebirch` | loses `tunebirch-artwork`, a dev-dependency from here for `cross_tier.rs` |
| 5 | `tunebirch-artwork` | loses Slint, and `tunebirch-store` and `tunebirch-app` with it |
| 6 | `tunebirch-media` | new: `artwork`, `audio`, `core` |
| 6 | `tunebirch-store` | gains `tunebirch-media`, loses `tunebirch-artwork`, a dev-dependency from here |
| 6 | `tunebirch-app` | gains `tunebirch-media` |
| 7 | `tunebirch-updater` | new: `core`, `net`, `platform` |
| 7 | `tunebirch-app`, `tunebirch-views`, `tunebirch` | gain `tunebirch-updater` |
| 8 | `tunebirch-lyrics` | new: `core` |
| 8 | `tunebirch-app`, `tunebirch-views` | gain `tunebirch-lyrics` |

Lines now (`wc -l`): the files that grow are `workspace_shape.rs` 484, `lyrics/mod.rs` 285,
`state/mod.rs` 302, which loses the levels in Phase 4, and `radio_browser/mod.rs` 318. The largest
that moves is `ingest/metadata.rs`, 601, and it doesn't grow. Nothing comes near 800. `CLAUDE.md`
is at 199 of its 200, so every edit to it keeps or lowers its length.

Duplication collapsed first:
- **The exemption list each walk restates**, replaced by a note at the call it allows (Phase 1).
- **The no-op publish**: `discord_settings.rs:43` and `boot/ui_setup/install.rs:328` each spell
  `with_state_emit` with an empty closure. Both call `republish` (Phase 2).
- **The cover embed's own decode**: `cover_embed.rs` builds a reader and caps it by hand, only to
  learn the format. `image_decode` answers both (Phase 1).
- **The two raw clients in lyrics**: `online.rs:30` and `finder.rs:89` take `state.http_client()`,
  the first after a check its caller made and the second after one of its own, where radio and AutoEq
  have one function doing both (Phase 3).
- **The two test builders** four integrations suites borrow from the engine, moved with the types
  they build (Phase 4).
- **`buffer_from_rgb`**, spelled the same in `cover_thumbs.rs:553` and `ui/util.rs:34`. The new crate
  exports the one that stays (Phase 5).

## Prior art

- **winit** bans calls in `clippy.toml` as `{ path, reason }`.
  - Taken: the entry's shape, the reason saying what to do instead.
- **`cargo-deny`'s `[bans]`** can say which crate may depend on which.
  - Not taken: it's a new tool and config in CI for one table, where `workspace_shape.rs` already
    reads every manifest.

## Phase 1: banned calls, held by Clippy

1. **Two calls that needn't be allowed**, removed first:
   - `image_decode` gains a capped decode from memory that also answers the format. `cover_embed.rs`
     takes it and builds no reader, and `capped_limits` becomes private. Its "Unrecognized image
     format" message goes, an in-memory read raising no error there: an unknown format already fails
     as "Failed to decode cover".
   - `material_you::extract_source_rgb` goes with its two tests. Nothing but them calls it, and it
     holds the tree's one `resize_exact`.
2. **`clippy.toml`**: `disallowed-methods`, `disallowed-types` and `disallowed-macros`, each entry
   with a `reason`.
   - `std::env::current_exe`, `open::{that, with}`, both of which wait on the launcher;
   - `reqwest::Response::{bytes, json, text, chunk, bytes_stream}`, and `reqwest::get`, which builds
     a client of its own;
   - `image::ImageReader::{new, open, with_format}`, `image::{open, load, load_from_memory,
     load_from_memory_with_format}`, `image::DynamicImage`'s `from_decoder` and its `thumbnail` and
     `resize` families, and `image::imageops::{resize, thumbnail}`;
   - `lofty::{read_from, read_from_path}`, `lofty::probe::Probe::{new, open, with_file_type}`,
     `lofty::file::AudioFile::read_from`, and `lofty::file::BoundTaggedFile::read_from`, an inherent
     function the trait's ban doesn't reach;
   - `stream_download::StreamDownload::{new, new_http}`;
   - `rfd::AsyncFileDialog::set_parent`, and the types `rfd::{FileDialog, AsyncFileDialog,
     MessageDialog, AsyncMessageDialog}`;
   - the macro `slint::slint`, which `CLAUDE.md` forbids and nothing holds.
3. **The allowed sites**, the same on every OS:

   | File | Calls |
   |---|---|
   | `tunebirch-core/src/utils/exe.rs` | `current_exe`, twice |
   | `tunebirch-net/src/services/net/mod.rs` | `bytes_stream`, in `read_capped` |
   | `tunebirch-app/src/services/updater/install/download.rs` | `bytes_stream`, to a file |
   | `tunebirch-artwork/src/media/image/image_decode.rs` | three readers |
   | `tunebirch-platform/src/services/platform/tray/mod.rs` | `load_from_memory_with_format`, on the icon we ship |
   | `tunebirch-store/src/media/ingest/metadata.rs` | `Probe::open`, and `FlacFile::read_from` in `parse_flac`, which both FLAC readers share |
   | `tunebirch-views/src/ui/file_dialog.rs` | `AsyncFileDialog` twice and `set_parent`, one `#[expect]` on the function |

   `cover_embed_tests.rs:71` decodes through `image_decode` instead of joining them.
4. **The walks this replaces**, deleted: `launcher.rs`, `binary_path.rs`, `lofty_open.rs`,
   `file_dialog.rs`, `resampler.rs`, `bounded_decode.rs`, `stream_client.rs`, and the body-read half
   of `net_primitives.rs`. Its URL scheme half stays: that one matches a string literal. Three of them
   also count the callers of the call they want instead, which goes: with the banned one failing at
   its line, that count said only that the walk still found something. `stream_client.rs` names
   `new_http_with_middleware` too, which stays out of `clippy.toml`: it sits behind a Cargo feature
   we leave off, so it can't be called and its ban wouldn't resolve.
5. **`.github/actions/cargo-clippy`** (new): the gate, failing when the output holds
   `allow-invalid = true`. Both Clippy jobs in `pr-validation.yml` run it. Its `shell: bash` turns on
   `pipefail` (without it a pipe swallows Clippy's own failure) and keeps Windows off PowerShell. The
   Linux job's "Mirrors the local gate" comment says what it adds.
6. **`workspace_shape.rs`**: each ban's first segment is `std`, a workspace dependency or a member.
7. **Docs**:
   - `CLAUDE.md`'s Facades and primitives: each rule names `clippy.toml` where it named a walk,
     `bytes()` and `.json()` stop being review's, and the image rule's exception is the tray icon;
   - `testing.md`'s Corpus walks: a ban on a call or a type goes to `clippy.toml` first;
   - `lofty.md:15-16` recommends `read_from_path()` and `Probe::open()`, where the tree wants
     `read_tags`;
   - ADR 36 gets a dated amendment: Clippy's configurable bans hold what a custom lint was wanted for;
   - the comments pointing at a deleted walk: `net/mod.rs:4`, `net/tests/mod_tests.rs:3`,
     `install_kind/tests/target_tests.rs:205`, `stream_source.rs:98`, `ui/file_dialog.rs:3`,
     `image_decode_tests.rs:1`, and in the binary's tests `radio_facade.rs:90`,
     `tooltip_mounts.rs:39`, `nav_transition.rs:11` and `hero_teardown.rs:17`.

**Hand checks:**
- `open::that("x")` added to `ui/launcher.rs`, then again under `use open::that as launch`: Clippy
  fails at the line both times and names `open::that_detached`.
- One allowed call deleted: its `#[expect]` fails. `set_parent` deleted from `file_dialog.rs` alone
  fails too.
- One path in `clippy.toml` misspelled, then one pointed at a type under `disallowed-methods`: the CI
  step's command fails on both. One crate name misspelled: the test fails.
- The PR's `clippy-windows` job is green, the Windows-only code being unmeasured here.
- Choosing a folder and a cover still open a dialog, and a cover picked as a PNG, a JPEG and a WebP
  each embed.
- The tray still shows its icon.

## Phase 2: the crate graph and the player's lock rule

1. **`workspace_shape.rs`**: a table of every crate, the members it may depend on, and `slint` for the
   four that name it. It is compared with every dependency table of the manifest but the dev ones,
   the target-specific and build ones included, and each edge has to be named in the crate's
   non-test source. It starts as the graph is today, where both hold.
2. **`actions.rs` and `state/mod.rs`**: `execute_actions`, `lock_exec` and `try_lock_exec` become
   `pub(crate)`. Nothing outside the engine calls any of them.
3. **`state/mod.rs`**: `republish(state, sinks)`, called by `discord_settings.rs` and
   `boot/ui_setup/install.rs`.
4. **Two dependencies nothing uses**: `dunce` leaves `tunebirch-store`'s manifest and
   `unicode-normalization` leaves `tunebirch-app`'s, each with its line in `Cargo.lock`.
5. **Docs**:
   - `CLAUDE.md`: the layering rules name `workspace_shape.rs` for the graph. The lock rule says the
     compiler holds one half, and that the other stays review's: `with_state_emit` is public, a
     favorite and a rating being written through it, so its actions can still be carried off and run
     late;
   - ADR 16 gets a dated amendment, its three properties held by a test being four;
   - `workspace_shape.rs`'s `//!`, which counts them too, the ban check from Phase 1 included;
   - the manifest comments in `net`, `platform`, `views`, `app`, `core` and `tunebirch` that restate
     the graph, which the table now owns.

**Hand checks:**
- `tunebirch-store` added to `tunebirch-views`' manifest: the test fails and names the edge. Added to
  its table entry too, it still fails, nothing in views naming it.
- Discord's switches in Settings still show and clear the card while a track plays.
- On Windows, the media panel fills in once the window opens with a restored queue.

## Phase 3: online clients handed out behind their switch

1. **The switches**, in `tunebirch-core`: `SharedFlag` moves down, and `OnlineSwitch<S>` wraps one,
   lending the flag to whatever only reads or sets it. `AppState`'s `radio_enabled`,
   `correction_online`, `lyrics_online_enabled` and `artist_images_online` become one each. The other
   flags stay plain, `radio_send_clicks` and `lyrics_auto_lookup` choosing among what a switch
   already allows.
2. **`switched_client.rs`** (new): `SwitchedClient<S>`, its one constructor taking `&OnlineSwitch<S>`
   and the shared client's cell. It lends the raw client, `stream_source` handing a clone to
   `IcyClient` from another crate.
3. **The fetches** take `&SwitchedClient<S>` in place of the raw client:
   - `radio_browser`'s five, `station_logo::fetch`, `logo_discovery::icon_url` and `stream_source`'s
     `probe` and `open` take `Radio`;
   - `autoeq`'s two take `AutoEq`;
   - `lyrics_directory`'s two take `LyricsLookup`;
   - `deezer::{search_artist_image_url, download_artist_image}` take `ArtistPictures`.

   `hls` becomes private to `tunebirch-audio`'s `source`: its `open` takes the raw client, and
   `stream_source` is all that calls it.
4. **The stream**: `PlaybackContext` carries Radio's switch beside the cell, and
   `open_and_start_station` asks it. That is the one path a play, a restored station and a resumed
   one all share. Refused there, the station fails as an unreachable one does. `ensure_enabled` stays
   ahead of the play count, so a play with Radio off still writes nothing.
5. **The facades**:
   - `directory_client` and `autoeq_client` return the new type, and keep the message each refuses
     with. `directory_client` becomes private to `library/radio`;
   - lyrics gains `lookup_client`, taken by `online::look_up` and `finder::search`, and
     `online_lookup_enabled` goes. `look_up` asks after its early returns, so a track it can't search
     for still builds no client. `pacer` goes too, having been there for a walk step 6 deletes;
   - `artist_images` asks once per batch, as it reads the flag today.
6. **The walks**:
   - deleted, the type holding each: "only this facade reaches the directory" in all three files, the
     client taken from behind the switch, the switch read in one place, and a station reaching the
     deck only from behind it;
   - kept: a play counted before the stream opens and refused before it is counted, which the type
     doesn't see, the station table's one door, the lyrics cards' tests, and radio's and AutoEq's
     "builds no client of its own", which share one list and refuse `http_client()` and
     `build_http_client` too.
7. **Tests that call one of these fetches** take a client from a switch built on: the suites of
   `radio_browser`, `logo_discovery`, `station_logo` and `deezer` in `net`, `stream_probe_tests.rs` in
   `audio` and `artist_images_tests.rs` in the app. The last goes through a proxy, so it fills the
   cell with its own client first. The private halves that take a base URL keep the raw client, and
   their tests with them. `state/fixtures.rs` gives its `PlaybackContext` a switch.
8. **Docs**:
   - `CLAUDE.md`'s first Facades rule: a directory is asked through a `SwitchedClient`;
   - the `//!` of the three facades, of `radio_browser` and of `net/mod.rs`, `contexts.rs` on what the
     context carries, and the comments naming a deleted walk (`net/tests/pacer_tests.rs:25`,
     `radio_browser/tests/mod_tests.rs:3`, `lyrics/tests/mod_tests.rs:5`);
   - ADR 38 gets a dated amendment, its second half held by a type. So does ADR 15, whose one place
     to enforce the switch a grep no longer has to prove. ADR 36's from Phase 1 adds that its example
     of the radio directory is a type now.

**Hand checks**, with the network log open:
- Radio on: a search, a station's logo and a typed-in station all work. Radio off: none of them asks,
  and a restored station doesn't start.
- A station paused, Radio switched off, then the desktop's play key: nothing opens.
- A station playing through a dropped connection reconnects by itself.
- Artist pictures switched off part way through a pass stop within a batch, and on again they resume.
- AutoEq off: Find Headphones is greyed out and nothing is fetched. On, a profile applies.
- Lyrics on with the lookup off: a sidecar shows and nothing is fetched, and the finder says the
  lookup is off. On, both the automatic lookup and the finder answer.

## Phase 4: the player's vocabulary in `tunebirch-core`

1. **`tunebirch-core/src/player/`** (new), as Structure lists it. `NoopEventSink` is deleted, nothing
   using it.
2. **`tunebirch-engine`** keeps what builds and holds these. `PlayerState::to_view_model` stays an
   ordinary method, returning a type from below. The view models' links to `PlayerState` and
   `QueueEntry` become words, core having no path to either. `state/mod.rs`'s `pub use` of the view
   models is deleted rather than pointed at core, which ADR 17 forbids.
3. **`tunebirch-integrations`**: every engine import becomes a core one, its tests' included, and
   `tunebirch-engine` leaves the manifest. The graph's table loses the edge.
4. **`tunebirch-app`, `tunebirch-views` and `tunebirch`**: the imports follow. Views keeps the engine
   for the queue (its entries, its state, what a cut, a clear or a replace hands back to undo, and
   `current_index_to_i32`), the signal path, the output choice, the sinks, the state lock and
   `republish`.
5. **The types' tests** move with them. Two files split instead:
   - `types_tests.rs` keeps the persisted queue's;
   - `state_tests.rs` gives up the volume conversion's. The one that reads `flyout-presets.slint`
     stays beside the speed clamp it is about.
6. **Docs**:
   - `desktop-shell.md:80` names the volume conversion's new path;
   - `radio.md`'s and `serde.md`'s globs gain `tunebirch-core/src/player/`;
   - the `//!` of `tunebirch-integrations`, which argues around having the engine below it, and of
     `tunebirch-core`, with its manifest's description;
   - `flyout-presets.slint:14` and `view_model_strings.rs:11`, which name the old files;
   - the manifests' comments on what each crate may name, and the engine's on `serde_json`, whose
     suites round-trip only `queue.json` from here.

**Hand checks:**
- Play, pause, next, a seek and the volume from the desktop's media controls, and the track shown
  there. The same from Windows' media panel.
- The tray's tooltip, and Discord's card for a track and for a station.
- A track and a station song each scrobble once.
- A restart brings back the queue in the order it played, the repeat mode, and a station. Shuffle
  comes back off, the order before it not being saved.

## Phase 5: `tunebirch-thumbnails`, and a backend without Slint

1. **The crate**: `cover_thumbs.rs`, `material_you.rs` and `decoded.rs` with their tests, 974 lines
   without them before Phase 1's deletion. The third names no Slint, but only the cache and
   `ui/artwork_cache.rs` use it. The crate exports `buffer_from_rgb`, and `ui/util.rs`'s copy goes,
   its test moving over.
2. **`tunebirch-artwork`** keeps the rest. `slint`, `material-colors`, `color-thief` and `rayon`
   leave its manifest.
3. **The task**: `tasks/material_you.rs` and its tests become `ui/appearance/cover_palette.rs`,
   `material_you_sync.rs` being there already. `appearance::install` spawns it, taking the spawner and
   the cover cache, so `AppearanceHandles`, which exists to carry three values out to boot, is
   deleted and boot's call shrinks to its error arm. `tunebirch-app` then names nothing from the new
   crate.
4. **The callers**: 31 files in `tunebirch-views` and 4 of its test files, and `hydrate.rs` and
   `views.rs` in the binary, whose `tunebirch-artwork` edge becomes a dev-dependency.
5. **`workspace_shape.rs`**: the new edges, `slint` moving from `tunebirch-artwork`'s entry to the new
   crate's.
6. **The tests that name a moved file** by path or import: `cross_tier.rs`, `packaging.rs`, whose
   `RUNTIME_NAMED` is a sorted equality and so is reordered as well as renamed, and
   `cover_generation.rs`, whose skip of the cache's own module goes: it names no needle the walk
   looks for.
7. **Docs**:
   - ADR 33 gets a dated amendment: the crate that depends on Slint is `tunebirch-thumbnails`, and
     the store can be reused where the toolkit is absent. Its row in `docs/adr/README.md` names the
     artwork crate and stays, the title being the file's;
   - ADR 16's amendment gains the crate, and `README.md`'s Architecture drops the number of crates;
   - `CLAUDE.md:62`: a task that reads a thumbnail lives in `tunebirch-views`;
   - `rayon.md`'s glob for `media/image/` becomes the new crate's, `library-data.md`'s, `lofty.md`'s
     and `blake3.md`'s staying. `library-data.md` gains the new crate's, `CoverThumbs` being in its
     text;
   - the testkit's `walk.rs:230`, on the paths a walk reports, which now says what a flat crate's
     files are called;
   - the comments that give `tasks::material_you` as its home, in `ui/appearance/mod.rs`,
     `system_theme.rs` and `system_color_state.rs`, and `material3.rs`, `appearance-section.slint:132`
     and `image_decode_tests.rs:32`, which give an old path for the palette or the cache;
   - what `tunebirch-artwork` says it is: its `//!`, `media/image/mod.rs`'s, its manifest's
     description, and `missing_artwork.rs:1` in core;
   - the manifest comments on Slint in `tunebirch-artwork` and `tunebirch-net`, the second needing a
     new reason, and the root's on `material-colors`, which names `tunebirch-artwork`.

**Hand checks:**
- `cargo tree -p tunebirch-app -e normal` lists no `slint`, and neither does `tunebirch-store`'s.
- Albums scrolled fast fills its covers as before, and a changed cover shows without a restart.
- With Material You on, the colours follow the next song's cover, and changing the style or the
  light and dark setting repaints at once.
- Peak RSS of a release build, `/usr/bin/time -v`, the same as `main`'s.

## Phase 6: `tunebirch-media`, and a database only its own crate can open

1. **What moves down first**, the two imports `media/` takes from `database/`:
   - `SheetsAround`, plain data, goes beside `settle_dirs`, which reads it, with its `is_empty`.
     `sheets_around`, the query that fills it, stays;
   - `case_folded`, `names_one_file` and `DISK_IGNORES_CASE` go to `path_case.rs`, both halves
     using them.
2. **The crate**: `media/ingest/` and `media/cue/` with their tests, 5,300 lines without them.
   `ingest/`'s files sit at its root, `cue/` staying a folder. `rating_tags_tests.rs:246` reads
   `star-rating.slint` by relative path, which loses two levels.
3. **The cue types the store reads**: `SheetJob`, `SheetRead`, `Claim` and `CueRow` become public
   with private fields, and a read-only method for each one the store uses. `Claim` carves its own
   rows given the `SheetRead`, in place of the `merge::rows` the store calls today, so `Sheet` and
   `FileLayout` stay private. `CueChunk`'s `jobs` and `claims`, `embedded::carve` and `codec_name`
   become public too. `carve` becomes `carve_embedded`, beside `read_embedded` and
   `rewritten_embedded`, and goes out through a re-export as its module stays private.
4. **`tunebirch-store`'s manifest** loses `walkdir`, `notify`, `notify-debouncer-full`, `image`,
   `chardetng` and `encoding_rs`. `tunebirch-artwork` becomes a dev-dependency, for one test, and
   `blake3` one for the suites, the build script keeping its own entry. `lofty` stays for the
   `FileType` a query filters on, and `rayon` for `queries/ingest.rs`'s parallel pass.
5. **`make_test_metadata`** moves to the new crate, two of the moved suites building on it. Not to
   `tunebirch-core`: the fixture hashes the title, and core has no `blake3`.
6. **The callers**: 27 files in `tunebirch-app`, and `packaging.rs`, whose `RUNTIME_NAMED` names
   `scan_pool.rs` and is reordered again. The fixture's are 16 suites in the store, 2 in the app and
   `cross_tier.rs`, for which the binary takes the new crate as a dev-dependency.
7. **Docs**:
   - the globs of `lofty.md`, `library-data.md`, `blake3.md`, `serde.md` and `rayon.md`, and the
     paths the first two and the last give in their text. `serde.md`'s is dropped rather than moved,
     nothing under `ingest/` using it. `library-data.md` gains `path_case.rs`;
   - the reasons of `clippy.toml`'s seven lofty bans, which give `read_tags`' old path;
   - `tunebirch-store`'s `//!`, manifest description and the manifest comments on `artwork`, `audio`
     and `tempfile`, and the new crate's `//!`. `tunebirch-artwork`'s says the database builds on
     it, and `README.md`'s Architecture gives the tag writer no database;
   - the comments giving an old path: `entities/tags.rs` in core, `file_decode.rs` in audio,
     `queries/scan/finish.rs`, the root manifest's on `R128_*_GAIN` (`Cargo.toml:140`) and
     `tag-editor-body.slint:41`. `queries/loudness/mod.rs:72` links an item that stays private to the
     new crate, so it says it in words. In core, `entities/scan.rs` calls the two crates the store's
     two halves, and `entities/cue.rs` has the store parse a sheet. A migration's comment gives an
     old path too and stays, being checksummed;
   - ADR 16's amendment gains the crate.

**Hand checks:**
- `cargo tree -p tunebirch-media -e normal --depth 1` lists neither `rusqlite` nor
  `tunebirch-store`. Without the depth `rusqlite` shows, through `tunebirch-core`.
- A new folder holding a disc image with its `.cue`, a FLAC with a sheet inside it and ordinary
  files scans into the same tracks as before. A second scan changes nothing.
- With the app open, a file added, one renamed only in case and one deleted: the library follows,
  and the renamed one keeps its play count.
- A tag edit on an ordinary file and on a cue sheet track, and a rating, each reach the file.
- A `.cue` opened from outside the library plays its tracks.

## Phase 7: `tunebirch-updater`

1. **The crate**: everything under `services/updater/` but `run.rs`, 1,817 lines. It inherits
   `version` and `repository` from the workspace. The updater reads both at build time, and without
   `repository` the release address loses its host while the build still passes. `lib.rs` is a module
   list with no re-export, so each item has one path. `minisign` is private, nothing outside naming
   it, and `install_target_old` sits in `install/` beside the `old_path` it wraps.
2. **`update_check.rs`** in `tunebirch-app`: `run.rs` and its tests.
3. **`is_available`** goes to `tunebirch-platform`'s `install_kind` as `can_self_update`, with its
   test. It asks what kind of build this is, as `is_system_install` beside it does, and its callers
   in Settings and boot have to stay outside the feature gate.
4. **What moves with it**:
   - `tar`, `flate2`, `minisign-verify` and `semver` leave `tunebirch-app`'s manifest. The new one
     also takes `windows-sys` on Windows, for the MSI's exit codes;
   - `.gitattributes:26` names the new fixtures folder **in the same commit**: the signed fixtures
     stop verifying if git rewrites their line endings;
   - `minisign.rs`'s path to `assets/updater-pubkey.b64`, and the three `regen-*.sh` with the
     comments that give their paths.
5. **The callers**: `tunebirch-views`' update callbacks and settings, `main.rs`,
   `boot/ui_setup/install.rs`, `updater_daily.rs` and `updater_contract.rs`.
6. **Docs**:
   - `updater.md`'s glob, and one for the new crate in `serde.md`, whose app glob stays for
     `settings`;
   - ADR 16's amendment gains the crate;
   - ADR 18 gets a dated amendment. It refused cutting a feature out from its UI down to its tables,
     and this crate carries no UI, no table and no playback source;
   - the comments giving the old path: `wix/main.wxs:88`, the binary's `Cargo.toml:32`,
     `services/mod.rs`, `library/settings/updates.rs:2`, `updater_daily_tests.rs:4` and
     `install_kind/mod.rs:1`;
   - the manifest comments on who reads `CARGO_PKG_VERSION` and `CARGO_PKG_REPOSITORY`:
     `tunebirch-views`' names the update callbacks, which read neither, and the root's only the
     About page;
   - `SELF_UPDATE_FEATURE_GATE.md`: its paths, and its module split. That becomes `tunebirch-updater`
     as an optional dependency of the three crates that name it, plus `update_check.rs`. Its table
     goes: four of the modules it lists are in `tunebirch-platform` already, and `state` doesn't
     exist. Its list of doc links to unlink keeps the two that still point at gated code.

**Hand checks**, on a release build below the live version with its own `XDG_*` folders:
- Check now finds the release, and Skip hides it until the next one.
- A tarball install downloads, verifies, swaps and restarts into the new version, and the next start
  removes the `.old` copy.
- An RPM or DEB install asks for the password and installs.
- A second check answers "up to date" from the stored tag.
- On Windows, the MSI installs.

## Phase 8: `tunebirch-lyrics`

1. **The crate**:
   - `sheet/` and `romanize/`, 2,351 lines;
   - `Draft`: `timing/text.rs`, `timing/words.rs`, and from `timing/mod.rs` the rows, the moves and
     the preview;
   - `TextPrint`, from `save.rs`, which says whether a text changed.
2. **`opened_on` splits in two.** The app prints the text on disk and bakes the kept nudge in. The
   crate builds a `Draft` from the text and its source, and refuses a sheet with no line whose time
   can be set. A `Draft` lends its text back for the save.
3. **What it exposes**: reading a sheet from a tag or a named file, whether it's timed, picking the
   best of several (`Entry`), shifting it, romanizing its lines, `TextPrint`, and `Draft` with its
   rows, words and line ids. The layout types and the text they carry stay private: they hold all 42
   `pub(in crate::library::lyrics)` spellings, which become `pub(crate)`.
4. **`tunebirch-app`** keeps the order the sources are asked in, the store, the sidecars, the nudge,
   the finder and the save. `timing/` becomes `OpenDraft`, with `open`, `matches_disk` and `to_save`.
5. **What moves with it**: `kakasi`, `uroman`, `roxmltree` and `unicode-script` leave
   `tunebirch-app`'s manifest, and the comment above them goes with the argument the Decisions
   answer. The root manifest's `opt-level` entries for the first three name the packages, so they
   hold.
6. **`tunebirch-views`**: the timing editor holds an `OpenDraft` and edits through its `draft`, taking
   `Draft`, `DraftRow`, `DraftWord` and `LineId` from the new crate.
7. **The tests** split with it: the timing suites' `helpers.rs` opens a draft from a tag's text and
   reads it back through a save, both of which stay, so the crate's builds one from text. The tests
   on a kept nudge and on the disk stay in the app.
8. **Docs**:
   - `library/lyrics/mod.rs`'s and `timing/mod.rs`'s `//!`, and the new crate's, which takes what is
     about the formats;
   - `blake3.md`'s glob gains the new crate for `TextPrint`, the one for `library/lyrics/` staying for
     the store;
   - `entities/lyrics.rs:14` in core and `lrclib.rs:214` in net, which give the romanizer's old path;
   - ADR 16's amendment gains the crate;
   - ADR 18's amendment from Phase 7 gains it too, on the same ground. It also takes the count that
     moved, `library/` still staying whole: 41 of 100 files name the application state today, where
     the ADR has 41 of 43. Count again when this lands, 17 files leaving that don't.

**Hand checks:**
- A synced LRC, a word-timed TTML and an untimed text each show as before, and a Japanese, a Korean
  and a Russian song each get their romanization.
- The timing editor: step a line and a word, stamp along with the song, edit a line's text, save. The
  file differs only where it was edited.
- A draft left open picks up again, and refuses once the file changed outside the app.
- A nudge kept on a sheet still applies, and Save to file writes it in.
- Peak RSS of a release build, `/usr/bin/time -v`, the same as `main`'s.

## Phase 9: Tests

## Out of scope

- **Cutting `tunebirch-views` or `tunebirch-ui`**: ADR 18's argument stands, the views sharing one
  component library and each other's pieces.
- **A crate per feature** (radio, podcasts): over half of radio is UI, which can't leave
  `tunebirch-ui`'s one Slint build or the import cycle its views sit in, and its writes belong to
  `tunebirch-store`. It also needs the three inversions ADR 18 names. Worth another look when a
  second feature of that shape starts.
- **A `tunebirch-tasks` crate**: `library`, `services`, `state` and `tasks` import each other, and a
  finished scan starts background jobs directly. Undoing that is a plan of its own.
- **Slicing `AppState`**: `state/contexts.rs` argues why one slice is enough.
- **Dropping the engine from `tunebirch-views`**: what it still needs is listed in Phase 4, and
  hiding those would mean wrappers whose only purpose is the edge.
- **A switch type for the other outbound requests**, since each has its own shape:
  - Discord's covers are one flag of a set Discord reads whole, with one caller that checks it;
  - the updater runs a check you ask for with the daily one off, and scrobbling signs in before it's
    switched on, so an off switch can't mean no client.
- **The self-update feature gate**: Phase 7 makes it smaller, and ADR 18 still says when it's due.
- **`rusqlite` in `tunebirch-core`**: three entities implement its traits and the one error type wraps
  its error, which only the crate that owns them can do.
- **macOS**: CI runs Clippy on Linux and Windows, so a banned call in macOS-only code goes unseen
  where a walk would find it. No macOS build ships.

## Gates, every phase

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, so a test the phase breaks is fixed in it
- The rule globs, read by hand against the files the phase moved. `rules_globs.rs` fails one that
  matches nothing, and one that lost half its files still matches
- `clippy-windows` and `test-windows` green on the PR, much of what moves being Windows-only code
- The comment audit in `code-style.md`
- For a phase that adds a crate, `ci-packaging.md`'s search of the release workflows and packaging
  scripts for `tunebirch`: today they name only the `tunebirch` package and `tunebirch-ui`
