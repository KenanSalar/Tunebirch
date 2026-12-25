# ADR 16: Fourteen crates, and the compiler holds the direction

**Status:** Accepted, 2026-09-03

The layering was already real and nothing enforced it. Two of the rules in `CLAUDE.md` were plain
grep-able properties, checked by whoever remembered to check: the UI must not import the database,
and background tasks must not import the UI. The rest were held by tests that walk the source tree
looking for violations, because in a single crate there was nothing else that could hold them. The
tests were doing two jobs and only one of them well.

Decision: fourteen crates, flat under `crates/`, each naming in its manifest only what sits below
it. The two that must not meet cannot: the UI has no database and no socket on its dependency line,
the decoders have no mixer, the tag writer has no state machine.

Alternatives: staying one crate and adding a corpus walk per boundary; module visibility inside one
crate; vertical crates per feature rather than per layer.

Trade: tests should verify behaviour and the compiler should enforce topology. A corpus walk can
only see what it was told to look for, it passes vacuously the day its anchor moves, and it reports
a violation as a failing assertion in an unrelated test run. After the split rustc refuses the
import by name and says which crate. Module visibility cannot do it because the modules were already
mutually reachable, which is the thing being fixed.

The obvious claim for a split like this is the wrong one. **A layer split does not make a new source
kind cheaper. It makes a new source kind's misplacement impossible.** Only the second is the
argument. The audio cut is the one genuine exception: three crates rather than one, because exactly
three of those files import the network and exactly three import cpal with no overlap, so the two
dependency sets do not intersect and a new source is a new `AudioSource` and nothing else. Under one
audio crate it could reach the state machine and the mixer, and under this one it cannot.

What it costs, plainly: a single `src/` tree that any grep reached in one pass, a test corpus that
had been genuinely good at catching drift, and a packaging path that already worked. Fourteen
manifests move together on a dependency bump, and a type that wants to be seen by two crates that do
not know about each other has to move down rather than sideways. The bet is that a compiler-enforced
graph is worth more over the next two years of podcasts and streaming than those three were, and
that the cost is paid once.

Three properties no compile can answer are held by `crates/tunebirch/tests/workspace_shape.rs`
instead: every member carries the workspace lint set, every member sits directly under `crates/`,
and no crate re-exports another's items ([ADR 17](0017-no-cross-crate-re-exports.md)).

**Amendment, 2026-12-24:** the properties held there are five. The compiler refuses an import no
manifest allows, but Cargo accepts a new manifest line wherever it closes no cycle, so which edges
exist was left to review. `workspace_shape.rs` now lists what each crate may depend on, and fails on
an edge the list doesn't have and on a listed one the crate's source never uses. The outside crates
that mark a boundary, such as the database driver, the HTTP client, the audio device and Slint, get
a table of their own, held the same way: which crates may declare each. Dev-dependencies are left
out of both, tests being free to reach further. What it costs is a second place to edit when an edge
is meant.

There are also more crates than the fourteen decided here. `tunebirch-thumbnails` holds the decoded
cover cache and the palette read from a cover, on Slint's buffers, so that `tunebirch-app` and
everything below it build without Slint ([ADR 33](0033-artwork-depends-on-slint.md)).
`tunebirch-media` holds what reads, writes, finds and watches music files, and the cue sheets. It
sits below the store, which carves a sheet's tracks inside its own transaction, so none of that code
can open one. `tunebirch-updater` holds what checks for, downloads, verifies and installs a release,
so the code that replaces the running binary can't reach the library, its database or the settings.
`tunebirch-lyrics` holds what reads and rewrites a lyric sheet, romanizes it and edits its times. Its
text comes from tags and uploads anyone could have written, and it depends on `tunebirch-core` alone,
so a parser handed such text can't reach the app state, the database or the network.
`tunebirch-stream` holds what opens a live station, follows its playlists and keeps it fed, the files
the Trade counts as importing the network among them. So the code that decodes a music file can't
open a socket, and the database, which reaches the decoders through `tunebirch-media`, builds without
an HTTP client.
