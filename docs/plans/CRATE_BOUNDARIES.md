# Plan: tighter crate boundaries

Status: Proposed, nothing started. Phase 1 is first. Each phase is ticked here in its own change.

- [ ] Phase 1: banned calls, held by Clippy
- [ ] Phase 2: the crate graph and the player's lock rule
- [ ] Phase 3: online clients handed out behind their switch
- [ ] Phase 4: the player's vocabulary in `tunebirch-core`
- [ ] Phase 5: `tunebirch-thumbnails`, and a backend without Slint
- [ ] Phase 6: `tunebirch-media`, and a database only its own crate can open
- [ ] Phase 7: `tunebirch-updater`
- [ ] Phase 8: `tunebirch-lyrics`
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
- Scrobbling, Discord and the OS media controls depend on the audio engine for a few plain types.
- The database and everything built on it carry the UI toolkit, through two files in
  `tunebirch-artwork`.
- The tag reader, the scanner and the file watcher share a crate with the database, so any of them
  could open a transaction. None does.

After this lands:
- A banned call fails Clippy at its own line, with the replacement named. The places allowed to make
  one say why, and that note fails once it's stale.
- A new edge between two crates fails until the graph's table says it's meant.
- The lock pair, the online switches and the integrations' reach are held by types and manifests.
- Everything below the UI builds without Slint, so another front end could sit on it.
- Code that reads or writes music files can't reach the database.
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
  Clippy out as needing nightly, which holds for a custom lint and not for `disallowed-methods` and
  `disallowed-types`: both run on the pinned 1.100.0.
- **One `clippy.toml`, at the root.** A file inside a crate replaces the root's rather than adding to
  it, so the thresholds and the bans would have to be copied into each.
- **An allowed site carries `#[expect]` with its reason, on the statement**, so a second call in the
  same function still fails. The walks' exact counts are replaced by it, and so is their check that
  the allowed call is still made: an `#[expect]` whose call is gone fails the gate.
- **A ban that stops resolving fails CI.** Clippy prints "does not refer to a reachable function" for
  a misspelled or renamed path and still exits 0 under `-D warnings`. A ban with an allowed site
  fails anyway, its `#[expect]` going stale. One with none would go quiet, so both Clippy jobs in
  `pr-validation.yml` fail on that line.
- **`reqwest::Client::new` isn't banned.** Tests build their own client at dozens of sites, each of
  which would need an `#[expect]`. The two "builds no client of its own" walks stay.
- **The graph is an equality per crate**, in `workspace_shape.rs`: exactly these members, so an
  unused edge fails like a new one. Normal dependencies only, tests being free to reach further.
- **A fetch behind a switch takes `SwitchedClient<S>`**, `S` naming the switch: `Radio`, `AutoEq` or
  `LyricsLookup`. So a client let through by one switch can't ask another's directory. Each facade
  has one function that asks its switch and builds one. The compiler can't say who may build it
  across crates, so Clippy bans the constructor everywhere but those three.
- **The player's published types move down to `tunebirch-core`, not into a crate of their own.** They
  hold only `TrackSummary` and `RadioStation`, which are there already, and everything that reads
  them depends on it. The state, the queue and the sinks stay in the engine.
- **The thumbnail cache keeps its Slint buffers and moves out whole.** ADR 33's reason for them
  stands: a hit costs a refcount, not a copy. What changes is who sits above them: only the UI and
  the binary, where the database does today. The palette goes with the cache, reading its buffers.
- **The Material You task moves up to `tunebirch-views`.** It is the one background task that reads
  a thumbnail, and its only listener is `ui::appearance`. The binary still spawns it.
- **`tunebirch-media` sits below the store.** The write carves an image's cue sheet inside its own
  transaction, so the database has to see the sheets, and nothing about a file needs the database.
  It isn't called ingest, `queries/ingest.rs` being the half that writes.
- **A cue plan is readable from outside the crate and can't be built there.** The store needs what
  is crate-private today, and `tunebirch-app` sees whatever the store does. So the fields stay
  private behind read-only methods, and `settle` stays the one way to a plan.
- **`run_check` stays in `tunebirch-app`.** It is the only updater file that reads settings, and it
  ties a check to what gets recorded. Everything it calls moves, so the new crate needs no trait and
  no callback to reach settings.
- **The lyrics draft splits where the disk starts.** Editing moves with the parser, which keeps the
  parser's layout types private to the new crate. What a draft expects to find on disk, and opening
  and saving it, stay in `tunebirch-app`.
- **New crates are flat**: `tunebirch_updater::check`, not `tunebirch_updater::services::updater`.
  The longer paths elsewhere date from before the split.

## Structure

Paths are under `crates/` unless they start at the root.

| File | Owns |
|---|---|
| `clippy.toml` (root) | every banned call and type, each with its reason and replacement |
| `.github/workflows/pr-validation.yml` | failing on a ban that doesn't resolve |
| `tunebirch/tests/workspace_shape.rs` | the allowed edges, one entry per crate |
| `tunebirch-engine/src/player/engine/actions.rs` | `execute_actions`, `pub(crate)` |
| `tunebirch-engine/src/player/engine/state/mod.rs` | `republish`, the publish with no change behind it |
| `tunebirch-net/src/services/net/switched_client.rs` (new) | `SwitchedClient<S>` and the three switches it can stand for |
| `tunebirch-app/src/library/{radio,correction,lyrics}/mod.rs` | the one place each switch is asked and its client built |
| `tunebirch-core/src/player/status.rs` (new) | `PlaybackStatus`, `RepeatMode` |
| `tunebirch-core/src/player/now_playing.rs` (new) | `RadioNowPlaying`, `SourceId`, `SourceSummary`, `Announcement` |
| `tunebirch-core/src/player/view_model.rs` (new) | `PlayerViewModel`, `QueueViewModel`, `PositionTick` |
| `tunebirch-core/src/player/events.rs` (new) | `PlayerEvent`, `EventSink`, `MediaControlsSync` |
| `tunebirch-core/src/player/levels.rs` (new) | the volume and speed bounds, the one volume conversion |
| `tunebirch-core/src/player/fixtures.rs` (new) | `test_track`, `test_station`, `test_view_model`, `#[doc(hidden)]` as the engine's are |
| `tunebirch-engine/src/player/engine/{types,event_sink,state/view_model}.rs` | what's left: `PlaybackSource`, the persisted queue, `PlayerSinks`, building a view model from the state |
| `tunebirch-thumbnails/` (new) | the decoded cover cache and the palette read from a cover, on Slint's pixel buffers |
| `tunebirch-artwork/` | decoding, resizing, storing and sweeping covers, with no toolkit |
| `tunebirch-views/src/ui/appearance/cover_palette.rs` (from `tasks/material_you.rs`) | the task that turns the playing cover into a palette |
| `tunebirch-media/` (new) | reading and writing tags, finding and watching music files, cue sheets |
| `tunebirch-store/` | the database: its schema, its queries and every write |
| `tunebirch-core/src/utils/path_case.rs` (new) | whether two spellings of a path name one file |
| `tunebirch-core/src/entities/fixtures.rs` (new) | `make_test_metadata`, `#[doc(hidden)]` like the player's |
| `tunebirch-updater/` (new) | checking, downloading, verifying and installing a release |
| `tunebirch-app/src/services/update_check.rs` (from `updater/run.rs`) | `run_check`: one check and what gets recorded |
| `tunebirch-lyrics/` (new) | reading and rewriting LRC and TTML, romanizing, the draft's edits |
| `tunebirch-app/src/library/lyrics/timing/` | opening a draft, checking it against the disk, saving it |

The edges that change, by phase:

| Phase | Crate | Change |
|---|---|---|
| 4 | `tunebirch-integrations` | loses `tunebirch-engine`, and playback and audio behind it |
| 5 | `tunebirch-thumbnails` | new: `artwork`, `core` |
| 5 | `tunebirch-views`, `tunebirch` | gain `tunebirch-thumbnails` |
| 5 | `tunebirch-artwork` | loses Slint, and `tunebirch-store` and `tunebirch-app` with it |
| 6 | `tunebirch-media` | new: `artwork`, `audio`, `core` |
| 6 | `tunebirch-store` | gains `tunebirch-media`, loses `tunebirch-artwork` |
| 6 | `tunebirch-app` | gains `tunebirch-media` |
| 7 | `tunebirch-updater` | new: `core`, `net`, `platform` |
| 7 | `tunebirch-app`, `tunebirch-views`, `tunebirch` | gain `tunebirch-updater` |
| 8 | `tunebirch-lyrics` | new: `core` |
| 8 | `tunebirch-app`, `tunebirch-views` | gain `tunebirch-lyrics` |

Lines now (`wc -l`): the files that grow are `workspace_shape.rs` 283, `lyrics/mod.rs` 285,
`state/mod.rs` 296, which loses the levels in Phase 4, and `radio_browser/mod.rs` 318. The largest
that moves is `ingest/metadata.rs`, 590, and it doesn't grow. Nothing comes near 800. `CLAUDE.md`
is at 200, its limit, so every edit to it keeps or lowers its length.

Duplication collapsed first:
- **The exemption list each walk restates**, replaced by a note at the call it allows (Phase 1).
- **The no-op publish**: `discord_settings.rs:43` and `boot/ui_setup/install.rs:327` each spell
  `with_state_emit` with an empty closure. Both call `republish` (Phase 2).
- **Lyrics' two raw clients**: `online.rs:30` and `finder.rs:89` take `state.http_client()` after a
  check made elsewhere, where radio and AutoEq have one function doing both (Phase 3).
- **The two test builders** four integrations suites borrow from the engine, moved with the types
  they build (Phase 4).

## Prior art

- **winit** bans calls in `clippy.toml` as `{ path, reason }`.
  - Taken: the entry's shape, the reason saying what to do instead.
- **`cargo-deny`'s `[bans]`** can say which crate may depend on which.
  - Not taken: it's a new tool and config in CI for one table, where `workspace_shape.rs` already
    reads every manifest.

## Phase 1: banned calls, held by Clippy

1. **`clippy.toml`**: `disallowed-methods` and `disallowed-types`, each entry with a `reason`.
   - `std::env::current_exe` and `open::that`;
   - `reqwest::Response::{bytes, json, text, chunk, bytes_stream}`;
   - `image::ImageReader::{new, open}`, `image::DynamicImage`'s `thumbnail` and `resize` families,
     `image::imageops::{resize, thumbnail}`, and our own `image_decode::capped_limits`;
   - `lofty::{read_from, read_from_path}`, `lofty::probe::Probe::{new, open}`;
   - `stream_download::StreamDownload::{new, new_http}`;
   - `rfd::AsyncFileDialog::set_parent`, and the types `rfd::{FileDialog, AsyncFileDialog,
     MessageDialog, AsyncMessageDialog}`.
2. **The allowed sites**, 15 on Linux with test code included, plus `set_parent`:

   | File | Calls |
   |---|---|
   | `tunebirch-core/src/utils/exe.rs` | `current_exe`, twice |
   | `tunebirch-net/src/services/net/mod.rs` | `bytes_stream`, in `read_capped` |
   | `tunebirch-app/src/services/updater/install/download.rs` | `bytes_stream`, to a file |
   | `tunebirch-artwork/src/media/image/image_decode.rs` | three readers, two caps |
   | `tunebirch-artwork/src/media/image/material_you.rs` | `resize_exact`, for the palette seed |
   | `tunebirch-store/src/media/ingest/cover_embed.rs` | a reader and its cap |
   | `tunebirch-store/src/media/ingest/metadata.rs` | `Probe::open` |
   | `tunebirch-views/src/ui/file_dialog.rs` | `AsyncFileDialog`, twice, and `set_parent` |

3. **The walks this replaces**, deleted: `launcher.rs`, `binary_path.rs`, `lofty_open.rs`,
   `file_dialog.rs`, `resampler.rs`, `bounded_decode.rs`, `stream_client.rs`, and the body-read half
   of `net_primitives.rs`. Its URL scheme half stays: that one matches a string literal.
4. **`pr-validation.yml`**: both Clippy jobs fail when the output holds "does not refer to a
   reachable".
5. **Docs**:
   - `CLAUDE.md`'s Facades and primitives: each rule names `clippy.toml` where it named a walk, and
     `bytes()` and `.json()` stop being review's;
   - `testing.md`'s Corpus walks: a ban on a call or a type goes to `clippy.toml` first;
   - ADR 36 gets a dated amendment: Clippy's configurable bans hold what a custom lint was wanted for;
   - the comments pointing at a deleted walk: `net/mod.rs:4`, `net/tests/mod_tests.rs:3`,
     `install_kind/tests/target_tests.rs:205`.

**Hand checks:**
- `open::that("x")` added to `ui/launcher.rs`, then again under `use open::that as launch`: Clippy
  fails at the line both times and names `open::that_detached`.
- One allowed call deleted: its `#[expect]` fails.
- One path in `clippy.toml` misspelled: the CI step's command fails on it.
- The PR's `clippy-windows` job is green, the Windows-only code being unmeasured here.
- Choosing a folder and a cover still open a dialog.

## Phase 2: the crate graph and the player's lock rule

1. **`workspace_shape.rs`**: a table of every crate and the members it may depend on, compared with
   the `[dependencies]` of its manifest. It starts as the graph is today.
2. **`actions.rs`**: `execute_actions` becomes `pub(crate)`. Its only callers are `emit_and_execute`
   and the engine's own tests.
3. **`state/mod.rs`**: `republish(state, sinks)`, called by `discord_settings.rs` and
   `boot/ui_setup/install.rs`.
4. **Docs**:
   - `CLAUDE.md`: the layering rules name `workspace_shape.rs` for the graph, and the lock rule says
     which half the compiler holds;
   - ADR 16 gets a dated amendment, its three properties held by a test being four;
   - `workspace_shape.rs`'s `//!`, which counts them too.

**Hand checks:**
- `tunebirch-store` added to `tunebirch-views`' manifest: the test fails and names the edge.
- Discord's switches in Settings still show and clear the card while a track plays.
- On Windows, the media panel fills in once the window opens with a restored queue.

## Phase 3: online clients handed out behind their switch

1. **`switched_client.rs`** (new): `SwitchedClient<'a, S>` over `&'a reqwest::Client`, and `Radio`,
   `AutoEq` and `LyricsLookup` as `S`. `clippy.toml` bans its constructor.
2. **The fetches** take one in place of the raw client:
   - `radio_browser`'s five, `station_logo::fetch`, `logo_discovery::icon_url` and
     `stream_source::probe` take `Radio`;
   - `autoeq`'s two take `AutoEq`;
   - `lyrics_directory`'s two take `LyricsLookup`.
3. **The facades**:
   - `directory_client` and `autoeq_client` return the new type, their checks unchanged;
   - lyrics gains `lookup_client`, which reads its switch. `resolve` and `finder::search` both go
     through it, and `online_lookup_enabled` folds into it.
4. **The walks**:
   - deleted: "only this facade reaches the directory", in `radio_facade.rs`, `correction_facade.rs`
     and `lyrics_switch.rs`;
   - kept: each switch read once, each facade naming `http_client()` once and building no client, a
     station reaching the deck only from behind the switch, and the station table's one door. Lyrics'
     pin moves to `lookup_client`.
5. **Tests that call a fetch** build a `SwitchedClient` through one helper in each crate that needs
   it, its `#[expect]` there.
6. **Docs**:
   - `CLAUDE.md`'s first Facades rule: a directory is asked through a `SwitchedClient`;
   - the `//!` of the three facades and of `net/mod.rs`, and the comments naming a deleted walk
     (`net/tests/pacer_tests.rs:25`, `radio_browser/tests/mod_tests.rs:3`);
   - ADR 38 gets a dated amendment, its second half held by a type.

**Hand checks**, with the network log open:
- Radio on: a search, a station's logo and a typed-in station all work. Radio off: none of them asks,
  and a restored station doesn't start.
- AutoEq off: the list says it's switched off and nothing is fetched. On, a profile applies.
- Lyrics on with the lookup off: a sidecar shows and nothing is fetched, and the finder says the
  lookup is off. On, both the automatic lookup and the finder answer.

## Phase 4: the player's vocabulary in `tunebirch-core`

1. **`tunebirch-core/src/player/`** (new), as Structure lists it. `NoopEventSink` is deleted, nothing
   using it.
2. **`tunebirch-engine`** keeps what builds and holds these. `PlayerState::to_view_model` stays an
   ordinary method, returning a type from below. The view models' links to `PlayerState` and
   `QueueEntry` become words, core having no path to either.
3. **`tunebirch-integrations`**: every engine import becomes a core one, its tests' included, and
   `tunebirch-engine` leaves the manifest. The graph's table loses the edge.
4. **`tunebirch-app`, `tunebirch-views` and `tunebirch`**: the imports follow. Views keeps the engine
   for the queue's entries, the signal path, the output choice, the sinks and the state lock.
5. **The types' tests** move with them.
6. **Docs**:
   - `desktop-shell.md:80` names the volume conversion's new path;
   - `radio.md`'s globs gain `tunebirch-core/src/player/`;
   - the manifests' comments on what each crate may name.

**Hand checks:**
- Play, pause, next, a seek and the volume from the desktop's media controls, and the track shown
  there.
- The tray's tooltip, and Discord's card for a track and for a station.
- A track and a station song each scrobble once.
- A restart brings back the queue, the shuffle and repeat modes, and a station.

## Phase 5: `tunebirch-thumbnails`, and a backend without Slint

1. **The crate**: `cover_thumbs.rs`, `material_you.rs` and `decoded.rs` with their tests, 974 lines
   without them. The third names no Slint, but only the cache and `ui/artwork_cache.rs` use it.
2. **`tunebirch-artwork`** keeps the rest. `slint`, `material-colors`, `color-thief` and `rayon`
   leave its manifest.
3. **The task**: `tasks/material_you.rs` and its tests become `ui/appearance/cover_palette.rs`,
   `material_you_sync.rs` being there already, and `boot/ui_setup/install.rs` spawns it from there.
   `tunebirch-app` then names nothing from the new crate.
4. **`workspace_shape.rs`**: the new edges, and which crates may name `slint` in their manifest:
   `tunebirch-ui`, `tunebirch-thumbnails`, `tunebirch-views` and `tunebirch`.
5. **The tests that name a moved file** by path or import: `cover_generation.rs`, `packaging.rs` and
   `cross_tier.rs`.
6. **Docs**:
   - ADR 33 gets a dated amendment: the crate that depends on Slint is `tunebirch-thumbnails`, and
     the store can be reused where the toolkit is absent;
   - ADR 16's amendment gains the crate, and `README.md`'s Architecture drops the number of crates;
   - `rayon.md`'s and `library-data.md`'s globs gain the new crate;
   - the comments that give `tasks::material_you` as its home, in `ui/appearance/mod.rs`,
     `system_theme.rs` and `system_color_state.rs`;
   - the manifest comments on Slint in `tunebirch-artwork` and `tunebirch-net`, and the root's on
     `material-colors`, which names `tunebirch-artwork`.

**Hand checks:**
- `cargo tree -p tunebirch-app -e normal` lists no `slint`.
- Albums scrolled fast fills its covers as before, and a changed cover shows without a restart.
- With Material You on, the colours follow the next song's cover, and changing the style or the
  light and dark setting repaints at once.
- Peak RSS of a release build, `/usr/bin/time -v`, the same as `main`'s.

## Phase 6: `tunebirch-media`, and a database only its own crate can open

1. **What moves down first**, the two imports `media/` takes from `database/`:
   - `SheetsAround`, plain data, goes beside `settle_dirs`, which reads it. `sheets_around`, the
     query that fills it, stays;
   - `case_folded`, `names_one_file` and `DISK_IGNORES_CASE` go to `path_case.rs`, both halves
     using them.
2. **The crate**: `media/ingest/` and `media/cue/` with their tests, 5,296 lines without them.
   `ingest/`'s files sit at its root, `cue/` staying a folder.
3. **The cue types the store reads**: `SheetJob`, `SheetRead`, `Claim` and `CueRow` become public
   with private fields. `Claim` carves its own rows, so `Sheet` and `FileLayout` stay private.
   `CueChunk`'s `jobs` and `claims`, `embedded::carve` and `codec_name` become public too.
4. **`tunebirch-store`'s manifest** loses `walkdir`, `notify`, `notify-debouncer-full`, `image`,
   `chardetng` and `encoding_rs`. `tunebirch-artwork` becomes a dev-dependency, for one test. `lofty`
   stays for the `FileType` a query filters on, and `rayon` for `queries/ingest.rs`'s parallel pass.
5. **`make_test_metadata`** moves to `tunebirch-core`, two of the moved suites building on it.
6. **The callers**: 27 files in `tunebirch-app`, and `packaging.rs`, which names `scan_pool.rs`.
7. **Docs**:
   - the globs of `lofty.md`, `library-data.md`, `blake3.md`, `serde.md` and `rayon.md`, and the
     paths the second and the last give in their text;
   - `tunebirch-store`'s `//!` and manifest description, and the new crate's `//!`;
   - the comments giving an old path: `entities/tags.rs` in core, `file_decode.rs` in audio,
     `queries/loudness/mod.rs` and `queries/scan/finish.rs`;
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

1. **The crate**: everything under `services/updater/` but `run.rs`, 1,813 lines. It inherits
   `version` and `repository` from the workspace. The updater reads both at build time, and without
   `repository` the release address loses its host while the build still passes.
2. **`update_check.rs`** in `tunebirch-app`: `run.rs` and its tests.
3. **What moves with it**:
   - `tar`, `flate2`, `minisign-verify` and `semver` leave `tunebirch-app`'s manifest;
   - `.gitattributes:26` names the new fixtures folder **in the same commit**: the signed fixtures
     stop verifying if git rewrites their line endings;
   - `minisign.rs`'s path to `assets/updater-pubkey.b64`, and the three `regen-*.sh` with the
     comments that give their paths.
4. **The callers**: `tunebirch-views`' update callbacks and settings, `main.rs`,
   `boot/ui_setup/install.rs`, `updater_daily.rs` and `updater_contract.rs`.
5. **Docs**:
   - `updater.md`'s and `serde.md`'s globs;
   - ADR 16's amendment gains the crate;
   - `SELF_UPDATE_FEATURE_GATE.md`: its paths, and its module split, which becomes one optional
     dependency plus `update_check.rs`.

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
   - the draft's editing half: `timing/text.rs`, `timing/words.rs`, and from `timing/mod.rs` the rows,
     the moves and the preview;
   - `TextPrint`, which says whether a text changed.
2. **What it exposes**: reading a sheet, whether it's timed, picking the best of several, shifting it,
   romanizing its lines, and the draft with its rows, words and line ids. The layout types stay
   private.
3. **`tunebirch-app`** keeps the order the sources are asked in, the store, the sidecars, the nudge,
   the finder and the save. `timing/` wraps the draft with what it expects on disk, the kept nudge,
   and `open`, `matches_disk` and the save.
4. **What moves with it**: `kakasi`, `uroman`, `roxmltree` and `unicode-script` leave
   `tunebirch-app`'s manifest. The root manifest's `opt-level` entries for the first two name the
   packages, so they hold.
5. **`tunebirch-views`**: the timing editor's `Draft`, `DraftRow`, `DraftWord` and `LineId`.
6. **Docs**:
   - `library/lyrics/mod.rs`'s `//!`, and the new crate's, which takes what is about the formats;
   - ADR 16's amendment gains the crate;
   - ADR 18 gets a dated amendment: `library/` still stays whole, though 41 of its 100 files name the
     application state rather than 41 of 43, and lyrics is the part that could leave.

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
- **The self-update feature gate**: Phase 7 makes it smaller, and ADR 18 still says when it's due.
- **`rusqlite` in `tunebirch-core`**: three entities implement its traits and the one error type wraps
  its error, which only the crate that owns them can do.
- **macOS**: CI runs Clippy on Linux and Windows, so a banned call in macOS-only code goes unseen
  where a walk would find it. No macOS build ships.

## Gates, every phase

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, so a test the phase breaks is fixed in it and `rules_globs.rs`
  finds every glob a move left behind
- The comment audit in `code-style.md`
- For a phase that adds a crate, `ci-packaging.md`'s search of the release workflows and packaging
  scripts for `tunebirch`: today they name only the `tunebirch` package and `tunebirch-ui`
