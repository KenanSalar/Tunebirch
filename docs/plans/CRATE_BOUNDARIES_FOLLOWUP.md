# Plan: tighter crate boundaries, the follow-up

Status: Phases 1 to 5 done, Phase 6 next. Each phase is ticked here in its own change.

- [x] Phase 1: the player, read from above and driven only below
- [x] Phase 2: the network client, kept inside `tunebirch-app`
- [x] Phase 3: the outside crates in the graph test
- [x] Phase 4: the edges one call or three types hold
- [x] Phase 5: `tunebirch-stream`
- [ ] Phase 6: Tests

## What changes for the user

Nothing in the app: no screen, setting, file on disk or network request changes. What changes is
what a contributor can get wrong.

The crate graph is exact: every edge is listed in `workspace_shape.rs` and used. What it can't see
is a value. Holding one is enough to call its methods, whether or not the manifest names its crate,
and `AppState` hands out 51 public fields.

Today, all of this compiles, and none of it is in the tree:
- A view calls `state.engine.stop()` and bypasses `exec_lock`.
- A view changes the player state through `lock_state` and publishes nothing.
- A view sends any request through `state.http_client()`, with no `reqwest` in its manifest.
- `rusqlite`, `reqwest` or `cpal` is added to any crate's manifest and every gate passes.

And this is how the tree stands:
- The Last.fm app secret and the sign-in calls sit in a Settings file in the UI crate.
- The binary depends on the database and the engine for five calls.
- The database links an HTTP stack, because the file decoders share a crate with live radio.

After this lands:
- Above `tunebirch-app` the player can be read, listened to and asked through `library`, and nothing
  else but closing the output at exit. The HTTP client can't be reached there at all.
- Outside the engine, nothing changes the player state without publishing it.
- An outside crate that marks a boundary fails the graph test in a manifest its row doesn't list.
- The binary depends on neither the database nor the engine.
- The code that decodes files can't open a socket, and the database, the tag writer, the engine and
  playback build without an HTTP stack.

What keeps working:
- Every rule held today, by the same test or by something stricter.
- One command as the gate, zero Cargo features (ADR 18), no re-exports across crates (ADR 17).
- Signing in to Last.fm and ListenBrainz, updating, the exit save and radio, each as it is.

## Decisions

- **Visibility closes `AppState`, not more context structs.** `state/contexts.rs` argues why one
  slice is enough, and that stands. A field becomes `pub(crate)` where its type can drive the player
  or reach the network, with one method for each thing a caller above needs.
- **`db` stays public.** The pool's reads and writes are private to the store, so what holding one
  gives a view is something to hand to `library`, and `close`, which the exit path calls.
- **The engine's transport calls stay public.** Four suites and an example in `crates/tunebirch`
  drive a `PlaybackEngine` they built themselves. What goes is the way from the app's state to the
  live one.
- **`lock_state` keeps its name and hands back a read-only guard.** Every caller outside the engine
  only reads, except the boot seeding and two places in the app's suites, so the other call sites
  stay as they are. The engine writes through `lock_state_mut`, which is `pub(crate)`.
- **`with_state_emit` stays public.** Favorites, ratings and the queue publish through it from
  `tunebirch-app`. From above, no handle is left to call it with.
- **`PlaybackContext::emit_and_execute` becomes `pub(crate)`.** `playback_ctx()` stays public, the
  views passing its context to `library::playback`. Left public, the method would let any of them
  change the state and run any action with every field closed.
- **Signing in belongs to `ScrobbleService`.** It holds the client and stores the credential
  already. The provider modules become private, and the secret with them.
- **The credential setters stay public.** Two suites in `tunebirch-app` sign a service in through
  them, and a `cfg(test)` item can't cross a crate.
- **The table of outside crates holds only the ones that mark a boundary.** A row for each
  dependency would be a second lock file. `slint` moves into it from `GRAPH`, which then lists
  members alone.
- **`windows` and `windows-sys` get no row.** The target tables spell `windows` as an OS name, which
  the parser reads as a word, and `unsafe_code` already guards what they are for.
- **Live radio leaves `tunebirch-audio`, and the ring stays.** `prebuffer`, `sample_ring` and
  `stream_decode` name no network, and the engine and two suites use the first. `PreparedStream`
  needs nothing but a `PrebufferSource` and a codec name, so it moves beside them.
- **`tunebirch-stream` depends on Symphonia too.** `stream_source` names its codec ids to say what a
  station serves. It decodes through `StreamDecoder`, which stays in `tunebirch-audio`.
- **Files keep their names when they move**, `stream_source.rs` included, so the comments and rules
  that point at them stay true.

## Structure

Paths are under `crates/`, `clippy.toml` aside.

| File | Owns |
|---|---|
| `tunebirch-engine/src/player/engine/state/mod.rs` | the read-only guard, `lock_state_mut`, and a handle built from a seeded state |
| `clippy.toml` | the read-only guard, as a type no `.await` may cross |
| `tunebirch-app/src/state/player.rs` (new) | what a caller above may do with the player: read it, subscribe to it, publish it again, take the visualizer, close the output |
| `tunebirch-app/src/state/mod.rs` | the fields, and the doc comment that says when one may be `pub` |
| `tunebirch-app/src/state/contexts.rs` | `PlaybackContext`, its fields and `emit_and_execute` `pub(crate)`, and `is_playing` |
| `tunebirch-integrations/src/services/integrations/scrobble/login.rs` (new) | both sign-ins and `LoginError` |
| `tunebirch-app/src/services/update_check.rs` | `run_check`, taking the state |
| `tunebirch-app/src/services/update_install.rs` (new) | one install: the fresh manifest, the cached asset behind it, the download |
| `tunebirch/tests/workspace_shape.rs` | the outside crates that mark a boundary, and who may declare each |
| `tunebirch-engine/src/player/engine/state/persistence.rs` | `PlaybackSnapshot` and the one place it is built, beside the restore it feeds |
| `tunebirch-app/src/library/queue.rs` | `save_playback`, beside the `restore_persisted_playback` that reads it back |
| `tunebirch-core/src/entities/loudness.rs` | `Gain`, `TrackOutcome` and `AlbumOutcome`, beside the targets they are measured against |
| `tunebirch-stream/` (new) | opening, probing and feeding a live station: `stream_source`, `hls`, `stall_watch` |
| `tunebirch-audio/src/player/source/prebuffer.rs` | `PreparedStream`, beside the source it carries |

The edges that change, by phase:

| Phase | Crate | Change |
|---|---|---|
| 1 | `tunebirch` | loses `tunebirch-engine`, a dev-dependency from here |
| 4 | `tunebirch` | loses `tunebirch-store`, a dev-dependency from here |
| 4 | `tunebirch-store` | loses `tunebirch-audio` |
| 5 | `tunebirch-stream` | new: `audio`, `core`, `net` |
| 5 | `tunebirch-audio` | loses `tunebirch-net` |
| 5 | `tunebirch-app` | gains `tunebirch-stream` |

Lines now (`wc -l`), for the files that grow: `state/mod.rs` in the app 439 and in the engine 280,
`contexts.rs` 67, `library/queue.rs` 410, `entities/loudness.rs` 28, `prebuffer.rs` 238.
`workspace_shape.rs` is 495 and exempt. The largest that moves is `stream_source.rs`, 674, and it
shrinks. Nothing comes near 800. `CLAUDE.md` is at 199 of its 200, so every edit to it keeps or
lowers its length.

Duplication collapsed on the way:
- **Two saves of what is playing**: `tasks/playback_monitor.rs`'s `persist` and `shutdown.rs` each
  write the resume position and `queue.json`. Both call `save_playback` (Phase 4).
- **Two sets of sign-in failures**: the Settings file's `InlineError` lists the four that
  `LoginError` now states, so it goes (Phase 2).
- **The services' names**, matched off `LoveTarget` in `scrobbling_settings.rs` and in
  `library/favorites.rs`, become one method on it (Phase 2).

## Phase 1: the player, read from above and driven only below

1. **The engine**:
   - `lock_state` returns a guard with `Deref` and no `DerefMut`. `lock_state_mut` is `pub(crate)`,
     and the engine's own writers take it;
   - the guard is `#[must_use]`, and `clippy.toml` lists it under `await-holding-invalid-types`.
     `await_holding_lock` knows the standard guard by its type, and doesn't see one inside ours;
   - `PlayerStateHandle` gains a constructor from a `PlayerState`, setting the status mirror from
     it, and `Default` goes through it. `status_atomic` becomes `pub(crate)`, read outside through
     `is_playing`.
2. **The app's boot seeding**: `seeded_player_state` fills a `PlayerState` and hands it over, taking
   no lock.
3. **`state/player.rs`**: `player` for the read guard, `subscribe_player`, `subscribe_queue`,
   `subscribe_position`, `subscribe_signal_path`, `republish_player`, `visualizer` and
   `close_output`.
4. **`AppState`'s fields become `pub(crate)`**:
   - `engine`, `player_state`, `sinks`, `position_tx` and `signal_path_tx`, and on `PlaybackContext`
     the same handles and `emit_and_execute`;
   - the twelve neither views nor the binary names: `cover_cache`, `audio_health`,
     `play_count_flush`, `watcher`, `self_writes`, `search_history`, `lyrics_pacer`,
     `artist_images_held`, `corrections`, `crossfeed`, `eq_curves` and `device_records`.
5. **The callers above**:
   - views: `now_playing/mod.rs`, `queue_panel/{rows,removal}.rs`, `sleep_timer.rs`,
     `visualizer/mod.rs`, `settings/{discord_settings,signal_path}.rs`, and the subscribers in
     `track_links.rs`, `now_playing/{up_next,source_change}.rs`, `appearance/cover_palette.rs` and
     `shell/tray_bridge.rs`;
   - `shell/bridge.rs` and `radio/history.rs` take a receiver where they take `PlayerSinks`, and
     `bridge.rs`'s position subscriber takes one in place of the `Sender`. So does the Windows and
     macOS half of `shell/tray_bridge.rs`, which only CI compiles;
   - the binary: `main.rs`, `shutdown.rs`, `boot/tasks.rs`, `boot/ui_setup/{hydrate,install}.rs`.
6. **The tests this breaks**:
   - in the app, `favorites_tests.rs` and `playback_tests.rs` each write through the guard once, and
     go through `with_state_emit`;
   - in the engine, `state_tests.rs`'s `handle_on` and `handlers_tests.rs`'s `seated` build on the
     new constructor. The other writes there and in `actions_tests.rs` take `lock_state_mut`.
7. **Docs**:
   - `CLAUDE.md`'s lock rule: the compiler holds everything above `tunebirch-app` to it, and what
     stays review's is `with_state_emit` inside the app;
   - `AppState`'s doc comment: when a field may be `pub`;
   - ADR 35 gets a dated amendment: outside the engine the state is read-only except through a call
     that publishes it;
   - the binary's manifest, where its comment on the lower audio tiers names the engine;
   - `settings/signal_path.rs`'s `//!`, which names `AppState::signal_path_tx`.

**Hand checks:**
- `state.engine.stop()` typed into a view: a compile error naming a private field.
- `state.playback_ctx().emit_and_execute(..)` typed into a view: a compile error naming a private
  method.
- A `lock_state` guard held across an `.await` in `tunebirch-app`: Clippy fails and names the guard.
- Play, pause, next, a seek and the volume, from the window and from the desktop's media keys.
- The queue panel: remove a row and undo it, clear and undo, drag a row while a track plays.
- The visualizer draws, stops with the window hidden and comes back.
- A sleep timer counts down only while something plays, and pauses at the end.
- Discord's switch in Settings shows and clears the card while a track plays.
- A restart brings back the queue, the volume and mute, and the bar shows them on the first frame.
- On Windows, the media panel fills in once the window opens with a restored queue.
- Exclusive output hands the card back at quit, with the volume it had.

## Phase 2: the network client, kept inside `tunebirch-app`

1. **`scrobble/login.rs`**, on `ScrobbleService`'s own client:
   - `lastfm_configured`;
   - `begin_lastfm_login`, answering the token and the page to approve it on. The type holding the
     token derives no `Debug`;
   - `finish_lastfm_login` and `connect_listenbrainz`, each storing the credential it was issued;
   - `LoginError`: an invalid token, not approved yet, unreachable, not saved. Each keeps its cause
     where it has one. A build without the Last.fm keys answers unreachable, its cause saying so.
2. **`providers` becomes private**, and `LoveTarget` gains the name each service is shown by.
3. **`scrobbling_settings.rs`** calls those and paints what they answer. Today's split stays: an
   unreachable service and a failed save toast as well, the other two only show inline. Both Last.fm
   callbacks return early on `lastfm_configured`, before the dialog shows busy, as they do on the
   keys today.
4. **Updates**:
   - `run_check` takes `&AppState`, from the Settings button and from `tasks/updater_daily.rs`;
   - `update_install.rs` takes `resolve_asset` and the download out of the UI's `install.rs`, and
     answers installed, cancelled or nothing newer, or an `UpdateFailure`. The reasons `install.rs`
     builds as a `String` become errors that keep their cause;
   - `install.rs` keeps the in-flight guard, which has to refuse a second click before anything is
     painted, the respawn path captured before the swap, and the painting.
5. **`http_client` and `http_client_cell` become `pub(crate)`**, and `PlaybackContext`'s `http` with
   them. `headless.rs` routes the booted state through a proxy, so it gets a `#[doc(hidden)]` setter
   that takes a client and hands none out.
6. **Docs**:
   - `CLAUDE.md`'s rule on what the UI reaches: the client goes beside the database;
   - `scrobbling_settings.rs`'s `//!`, and the comment on `tunebirch-integrations` in
     `tunebirch-views`' manifest;
   - `SELF_UPDATE_FEATURE_GATE.md`: a third file in `tunebirch-app` names the updater, and the UI's
     `install.rs` names less of it.

**Hand checks, passed** (Linux, debug build):
- Last.fm: opening its page moves the dialog to Finish. Finishing before approving says so and keeps
  the dialog open.
- ListenBrainz: a wrong token says so inline.
- With both services unreachable, opening Last.fm's page and checking a ListenBrainz token both say
  so, inline and as a toast.

**Hand checks, still open:**
- Last.fm: finishing after approving connects. ListenBrainz: a right token connects.
- Connecting either one still sends the existing favorites when its love switch is on.
- At the next release's QA, on a release build below the live version, with its own `XDG_*` folders:
  Check now finds the release, Install downloads it with the progress moving, and it restarts into
  the new version. Cancelling the password prompt hands the button back with no toast.

## Phase 3: the outside crates in the graph test

1. **`workspace_shape.rs`**: a second table, a dependency to the crates that may declare it outside
   their dev-dependencies, compared both ways as `GRAPH` is. The tree as it stands:

   | Dependency | Crates |
   |---|---|
   | `slint` | `thumbnails`, `tunebirch`, `ui`, `views` |
   | `rusqlite` | `core`, `store` |
   | `reqwest` | `app`, `audio`, `integrations`, `net`, `updater` |
   | `stream-download`, `icy-metadata` | `audio` |
   | `symphonia`, `opus-pure` | `audio` |
   | `lofty` | `app`, `artwork`, `media`, `store` |
   | `cpal`, `alsa`, `wasapi` | `playback` |
   | `rfd` | `views` |
   | `libc` | `platform` |

2. **`graph_dependencies`** takes the names to look for, one parser serving both tables.
3. **`every_edge_in_the_graph_is_used`** walks both tables. It holds `slint` through `GRAPH` today,
   so the move would drop that check. A name counts only at the head of a path, the playback crate
   having an `alsa` module of its own.
4. **Docs**:
   - `workspace_shape.rs`'s `//!`, which counts its properties;
   - `CLAUDE.md`: the crates rule names the table. The `libc` rule says the table holds it to
     `tunebirch-platform`, and stops reading as if `clippy.toml` held it to the allocator;
   - ADR 16's 2026-12-24 amendment, edited in place while this branch is unmerged: it says the list
     has Slint included, where the outside crates that mark a boundary get a table of their own;
   - the manifest comments that argue a missing dependency, in `tunebirch-audio` and
     `tunebirch-playback`.

**Hand checks, passed:**
- `rusqlite.workspace = true` added to `tunebirch-views`: the test fails and names both.
- A row given a crate that doesn't declare its dependency: the test fails.
- An edge listed and declared that no source uses: the test fails.

## Phase 4: the edges one call or three types hold

1. **`save_playback`** in `library/queue.rs` takes the engine's `PlaybackSnapshot`, the resume point
   and the persisted queue. `PlayerState::playback_snapshot` builds it for the monitor and the exit
   path alike, the binary having no engine type to name. The monitor's `persist` goes and its suite
   follows the function. `shutdown.rs` runs it to its end with `block_on`, so nothing is left on the
   runtime when that goes. The binary then names no query.
2. **`Gain`, `TrackOutcome` and `AlbumOutcome`** move to `tunebirch-core`. `Stopped` stays, being
   how a measurement or a silence scan was cut short rather than anything the store records. The
   store's record, its suite and the app's pass follow.
3. **`image` becomes a dev-dependency of `tunebirch-app`**, only `playlists_tests.rs` naming it.
4. **What `pub` hides from the dead-code lint**:
   - `LyricsAnswer::has_gloss`, which nothing calls, is deleted;
   - `full_rows.rs`, six fetches kept for the store's own suites, is `cfg(test)` already and stays
     as it is;
   - `update_play_count` and `update_skip_count` go. The play test takes the batch write production
     uses, and the skip one goes with its function, a batch test covering it;
   - `get_all_tracks_for_list` moves to `queries/fixtures.rs`, only two suites outside the store
     reading it. `TRACK_LIST_ORDER` goes with it as `pub(crate)`, `full_rows.rs` being its one other
     reader.
5. **Docs**:
   - `tunebirch-store`'s `//!` and its manifest comment, both giving the loudness types as the
     reason for an edge that is gone;
   - `save_state_on_exit`'s doc comment, which promises synchronous writes only;
   - the comment in `queries/mod.rs` whose example, `get_track_by_id`, is `cfg(test)`.

**Hand checks:**
- Quit in the middle of a track and start again: it resumes where it was, with the same queue.
- Kill the app a minute into a track: it resumes near there.
- With measuring on, an untagged album is measured and plays level.

## Phase 5: `tunebirch-stream`

1. **What moves first**, inside `tunebirch-audio`: `PreparedStream` goes to `prebuffer.rs`, with a
   constructor for the crate that opens one. It reads the shared cell off the source, so the two
   can't be of different stations. `prepared_stream_for_test` goes, the engine's suite building its
   own through that constructor. `MAX_READ_AHEAD` becomes public, a stream suite working its
   boundaries.
2. **The crate**: `stream_source.rs`, `stall_watch.rs` and `hls/` with their tests, 1,609 lines
   without them. `hls` and `stall_watch` stay private. Its tests build a `Shape` through a helper of
   their own, as each audio tier does.
3. **`tunebirch-audio`'s manifest** loses `tunebirch-net`, `reqwest`, `stream-download`,
   `icy-metadata`, `tokio` and `tokio-util`, no file left there naming them, and `tokio`'s
   dev-dependency with them.
4. **The callers**: `library/playback.rs` and `library/radio/authoring.rs` in the app, and the
   engine, whose `PreparedStream` changes path and whose manifest doesn't change.
5. **`workspace_shape.rs`**: the new crate's row and the edges above. `reqwest`, `stream-download`
   and `icy-metadata` move from `audio` to `stream`, and `symphonia` gains it.
6. **Docs**:
   - ADR 16's amendment from Phase 3 gains the crate, and that the files its Trade counts as
     importing the network are in it;
   - ADR 18, which refuses a `tunebirch-radio` crate by name. Its amendment says why the updater and
     lyrics crates aren't that slice, and this one stands on the same ground: no UI, no table and no
     playback source of its own;
   - the globs of `radio.md` and `symphonia.md`, both taking the whole crate;
   - `tunebirch-audio`'s `//!` and manifest comments, and `source/mod.rs`'s `//!`;
   - `tunebirch-playback`'s and `tunebirch-engine`'s `//!` and manifest comments, which give the
     network to the audio crate;
   - `tunebirch-net`'s manifest comment, which has the audio crates built on it, its `//!`, which
     claims everything that opens a socket, and `tunebirch-app`'s comment on its `tunebirch-audio`
     line, whose reason moves to the new crate;
   - `prebuffer.rs`'s comment naming `stream_source::DOWNLOAD_BUFFER_BYTES`;
   - `README.md`'s Architecture: the decoders name no socket either.

**Hand checks, passed:**
- `cargo tree -p tunebirch-store -e normal` lists no `reqwest`, and neither does
  `tunebirch-media`'s, `tunebirch-playback`'s or `tunebirch-engine`'s.
- `reqwest.workspace = true` added back to `tunebirch-audio`: the graph test fails and names both.
- An Icecast station and an HLS one each play, and the Icecast one shows its song titles. Both kinds
  from stations on this machine and from saved ones over HTTPS.
- A station playing through a dropped connection reconnects by itself: closed, closed and refused
  once, gone quiet, and a segment playlist that ended.
- A typed-in station is checked before it is saved. A web page's address is refused, and so is one
  nobody answers on.
- With Radio off, a restored station doesn't start and is asked for nothing. Switched off while one
  plays, it stops and its connection closes.
- None of these logs a stream's URL. A refused or unreachable station did, on `main` as well, and it
  is fixed here: `reqwest`'s error leaves the URL out in `stream_source`'s client and in
  `tunebirch-net`'s `send`.
- `StationUrl` keeps the URL out of what `stream-download` prints itself: its error when a mount that
  stated a length ends short of it, which the app's own filter lets through, and its span from
  `RUST_LOG=info` up. Run in the app under the default filter, `info` and `debug`.
- Peak RSS of a release build, `/usr/bin/time -v`, the same as `main`'s.

## Phase 6: Tests

## Out of scope

- **Dropping the engine or playback from `tunebirch-views`**: it still names the queue's entries,
  the signal path, the output choice and the visualizer's analyzers. Only losing both edges would
  stop a view opening the device itself, and that needs a home for the analyzers first.
- **A `tunebirch-tasks` or settings crate**: `library` and `tasks` import each other, and pulling
  them apart prevents no mistake anyone could make here.
- **`rusqlite` in `tunebirch-core`**: its entities implement the driver's traits and `AppError`
  wraps its error, which only their own crate can do. Taking it out saves a handful of packages.
- **Cutting `tunebirch-views`**: ADR 18's argument stands.
- **Narrowing every `pub` item no other crate names**: worth doing file by file as each is touched.
  As a sweep it is a large diff that holds no boundary.

## Gates, every phase

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, so a test the phase breaks is fixed in it
- The rule globs, read by hand against the files the phase moved
- `clippy-windows` and `test-windows` green on the PR, the media panel's attach and the exclusive
  output on WASAPI being Windows code this machine doesn't build
- The comment audit in `code-style.md`
- For Phase 5, `ci-packaging.md`'s search of the release workflows and packaging scripts for
  `tunebirch`
