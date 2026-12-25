//! The workspace's own shape, in the parts nothing else is looking at.
//!
//! Five properties the split rests on and no compile can answer: dev-dependencies aside, each crate
//! depends on the members [`GRAPH`] lists for it and an outside crate in [`OUTSIDE_CRATES`] is
//! declared only by the members beside it, no member re-exports another, every member sits under
//! the lint table, and every one sits where the corpus walks can reach it. Each is violable from a
//! single line in a `lib.rs` or a `Cargo.toml`, and breaking any of them costs nothing and shows up
//! nowhere: a new edge that closes no cycle compiles, so do a re-export and a member without
//! `[lints]`, and a member outside `crates/` takes every walk in `crates/tunebirch/tests/` out of
//! its own source.
//!
//! `clippy.toml`'s bans are checked here too, each having to name a crate that exists.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use tunebirch_testkit::{REPO_ROOT, rust_sources, stripped_sources};

/// Vacuity floor for the manifest walk, loose for the reason every floor here is: one tight
/// enough to matter would trip on an ordinary member being folded away.
const MIN_MEMBERS: usize = 10;

/// The members each crate may depend on outside its dev-dependencies.
const GRAPH: [(&str, &[&str]); 19] = [
    (
        "tunebirch",
        &[
            "tunebirch-app",
            "tunebirch-core",
            "tunebirch-integrations",
            "tunebirch-platform",
            "tunebirch-thumbnails",
            "tunebirch-ui",
            "tunebirch-updater",
            "tunebirch-views",
        ],
    ),
    (
        "tunebirch-app",
        &[
            "tunebirch-artwork",
            "tunebirch-audio",
            "tunebirch-core",
            "tunebirch-engine",
            "tunebirch-integrations",
            "tunebirch-lyrics",
            "tunebirch-media",
            "tunebirch-net",
            "tunebirch-platform",
            "tunebirch-playback",
            "tunebirch-store",
            "tunebirch-stream",
            "tunebirch-updater",
        ],
    ),
    ("tunebirch-artwork", &["tunebirch-core"]),
    ("tunebirch-audio", &["tunebirch-core"]),
    ("tunebirch-core", &[]),
    ("tunebirch-engine", &["tunebirch-audio", "tunebirch-core", "tunebirch-playback"]),
    ("tunebirch-integrations", &["tunebirch-core", "tunebirch-net"]),
    ("tunebirch-lyrics", &["tunebirch-core"]),
    ("tunebirch-media", &["tunebirch-artwork", "tunebirch-audio", "tunebirch-core"]),
    ("tunebirch-net", &["tunebirch-core"]),
    ("tunebirch-platform", &["tunebirch-core"]),
    ("tunebirch-playback", &["tunebirch-audio", "tunebirch-core"]),
    ("tunebirch-store", &["tunebirch-core", "tunebirch-media"]),
    ("tunebirch-stream", &["tunebirch-audio", "tunebirch-core", "tunebirch-net"]),
    ("tunebirch-testkit", &[]),
    ("tunebirch-thumbnails", &["tunebirch-artwork", "tunebirch-core"]),
    ("tunebirch-ui", &[]),
    ("tunebirch-updater", &["tunebirch-core", "tunebirch-net", "tunebirch-platform"]),
    (
        "tunebirch-views",
        &[
            "tunebirch-app",
            "tunebirch-artwork",
            "tunebirch-core",
            "tunebirch-engine",
            "tunebirch-integrations",
            "tunebirch-lyrics",
            "tunebirch-platform",
            "tunebirch-playback",
            "tunebirch-thumbnails",
            "tunebirch-ui",
            "tunebirch-updater",
        ],
    ),
];

/// The outside crates that mark a boundary, each with the members that may declare it outside their
/// dev-dependencies. The others stay out, a row for each dependency being a second lock file.
const OUTSIDE_CRATES: [(&str, &[&str]); 13] = [
    ("alsa", &["tunebirch-playback"]),
    ("cpal", &["tunebirch-playback"]),
    ("icy-metadata", &["tunebirch-stream"]),
    ("libc", &["tunebirch-platform"]),
    ("lofty", &["tunebirch-app", "tunebirch-artwork", "tunebirch-media", "tunebirch-store"]),
    ("opus-pure", &["tunebirch-audio"]),
    (
        "reqwest",
        &[
            "tunebirch-app",
            "tunebirch-integrations",
            "tunebirch-net",
            "tunebirch-stream",
            "tunebirch-updater",
        ],
    ),
    ("rfd", &["tunebirch-views"]),
    ("rusqlite", &["tunebirch-core", "tunebirch-store"]),
    ("slint", &["tunebirch", "tunebirch-thumbnails", "tunebirch-ui", "tunebirch-views"]),
    ("stream-download", &["tunebirch-stream"]),
    ("symphonia", &["tunebirch-audio", "tunebirch-stream"]),
    ("wasapi", &["tunebirch-playback"]),
];

/// Every edge the two tables allow, as the crate and what it depends on.
fn listed_edges() -> BTreeSet<(&'static str, &'static str)> {
    let members =
        GRAPH.into_iter().flat_map(|(name, below)| below.iter().map(move |on| (name, *on)));
    let outside = OUTSIDE_CRATES
        .into_iter()
        .flat_map(|(on, declaring)| declaring.iter().map(move |name| (*name, on)));
    members.chain(outside).collect()
}

/// Every member's `Cargo.toml`, paired with the directory name that identifies it.
///
/// Read off `crates/` rather than off the root manifest's `members`, which is a glob —
/// [`every_member_lives_where_the_corpus_walks_can_see_it`] is what holds the two together.
fn member_manifests() -> Vec<(String, String)> {
    let crates = Path::new(REPO_ROOT).join("crates");
    let listing = fs::read_dir(&crates);
    assert!(listing.is_ok(), "`{}` would not list", crates.display());

    let mut manifests = Vec::new();
    let mut unreadable = Vec::new();
    for entry in listing.into_iter().flatten().flatten() {
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        match fs::read_to_string(&manifest) {
            Ok(text) => manifests.push((name, text)),
            Err(_) => unreadable.push(name),
        }
    }

    // Counted rather than skipped: a manifest that fails to read is a member this walk would
    // otherwise clear without looking at.
    assert!(unreadable.is_empty(), "unreadable member manifests: {unreadable:?}");
    assert!(
        manifests.len() >= MIN_MEMBERS,
        "only {} member manifests found under `crates/`",
        manifests.len()
    );
    manifests.sort();
    manifests
}

#[test]
fn every_crate_depends_on_exactly_what_the_graph_lists() {
    let manifests = member_manifests();
    let crates: Vec<&str> = manifests.iter().map(|(name, _)| name.as_str()).collect();
    let in_graph: Vec<&str> = GRAPH.iter().map(|(name, _)| *name).collect();
    assert_eq!(crates, in_graph, "`GRAPH` owes every crate one entry, sorted by name");

    let outside = OUTSIDE_CRATES.iter().map(|(on, _)| *on);
    let names: BTreeSet<&str> = crates.into_iter().chain(outside).collect();
    let mut declared = BTreeSet::new();
    for (name, manifest) in &manifests {
        let dependencies = graph_dependencies(manifest, &names);
        declared.extend(dependencies.into_iter().map(|on| (name.as_str(), on)));
    }

    let listed = listed_edges();
    let arrow = |(name, on): &(&str, &str)| format!("{name} -> {on}");
    let unlisted: Vec<String> = declared.difference(&listed).map(arrow).collect();
    let undeclared: Vec<String> = listed.difference(&declared).map(arrow).collect();

    assert!(
        unlisted.is_empty(),
        "{unlisted:?} are edges neither `GRAPH` nor `OUTSIDE_CRATES` lists. Reach the crate \
         through one already below, or list the edge if it is meant"
    );
    assert!(
        undeclared.is_empty(),
        "{undeclared:?} are listed in `GRAPH` or `OUTSIDE_CRATES` and missing from the crate's \
         manifest, so the table allows an edge nobody decided on. Drop them from it"
    );
}

/// Which of `names` `manifest` depends on, in every table but the dev ones.
///
/// Read off each word rather than each key, a dependency renamed there still spelling its crate.
fn graph_dependencies<'a>(manifest: &'a str, names: &BTreeSet<&str>) -> BTreeSet<&'a str> {
    let mut found = BTreeSet::new();
    let mut in_table = false;
    for line in manifest.lines() {
        let line = line.split('#').next().unwrap_or(line);
        if line.starts_with('[') {
            in_table = line.contains("dependencies") && !line.contains("dev-dependencies");
        }
        if in_table {
            let words = line.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
            found.extend(words.filter(|word| names.contains(word)));
        }
    }
    found
}

/// An equality with the manifests can't see an edge nothing takes. Read as text, since a build
/// leaves out the code of every other OS.
#[test]
fn every_edge_in_the_graph_is_used() {
    let listed = listed_edges();
    let mut unused = Vec::new();
    for (name, _) in GRAPH {
        let src = Path::new(REPO_ROOT).join("crates").join(name).join("src");
        let production: Vec<String> = stripped_sources(&src.display().to_string(), "rs", 1)
            .into_iter()
            .filter(|(path, _)| !is_test_support(path))
            .map(|(_, code)| code)
            .collect();
        for (_, on) in listed.iter().filter(|(from, _)| *from == name) {
            if !production.iter().any(|code| names_crate(code, on)) {
                unused.push(format!("{name} -> {on}"));
            }
        }
    }

    assert!(
        unused.is_empty(),
        "{unused:?} are edges the crate's source never names outside its tests and fixtures. Drop \
         them from the manifest and from the table here, or make them dev-dependencies. A `pub` \
         fixture can't use one of those, so it moves to a crate that has the edge"
    );
}

/// Whether `code` names `krate` at the head of a path, rooted or not. Further along one it is a
/// module of ours, as in `super::alsa::Card`.
fn names_crate(code: &str, krate: &str) -> bool {
    let path = format!("{}::", krate.replace('-', "_"));
    code.match_indices(&path).any(|(at, _)| {
        let before = &code[..at];
        let before = before.strip_suffix("::").unwrap_or(before);
        !before.ends_with(|c: char| c.is_alphanumeric() || c == '_')
    })
}

/// One of these missed reports a used edge as unused.
#[test]
fn a_crate_named_at_the_head_of_a_path_is_used() {
    let cases = [
        ("imported", "alsa", "use alsa::Card;"),
        ("inline", "alsa", "let card = alsa::Card::new(0);"),
        ("inside brackets", "rusqlite", "fn read(row: &rusqlite::Row<'_>) {}"),
        ("rooted", "rusqlite", "impl From<::rusqlite::Row<'_>> for Track {}"),
        ("hyphenated", "opus-pure", "use opus_pure::Decoder;"),
        ("after a module of its name", "alsa", "use super::alsa::Card; use alsa::Direction;"),
    ];

    for (case, krate, code) in cases {
        assert!(names_crate(code, krate), "{case}: a use of {krate} went unseen");
    }
}

/// One of these counted keeps an edge nothing uses, and the walk above still passes.
#[test]
fn a_name_that_only_looks_like_the_crate_is_no_use_of_it() {
    let cases = [
        ("a module beside us", "use super::alsa::Card;"),
        ("a module from the root", "use crate::output::alsa::Card;"),
        ("a longer name ending in it", "use our_alsa::Card;"),
        ("a longer name starting with it", "use alsa_sys::snd_pcm_t;"),
        ("a declaration", "mod alsa;"),
    ];

    for (case, code) in cases {
        assert!(!names_crate(code, "alsa"), "{case}: read as the crate");
    }
}

/// Whether the file at `path` serves only tests. A `fixtures.rs` sits beside the code it is for, so
/// no `tests/` in its path says so.
fn is_test_support(path: &str) -> bool {
    path.split('/').any(|segment| matches!(segment, "tests" | "fixtures.rs"))
}

/// **No crate re-exports another member's items.**
///
/// A `pub use tunebirch_x::…` hands a dependent a crate its own manifest was drawn to stop it
/// reaching, which is the whole of what the split buys over a grep: with no re-export anywhere,
/// `tunebirch_store::database` inside `tunebirch-views` fails as an unlinked crate rather than as
/// something private, and the second error is the harder one to misread. `pub(crate)` is the
/// weaker fix rather than a middle course, so it is named here too.
///
/// **Two shapes, because the crate prefix is not on the re-export line in either of the
/// interesting ones.** A plain `pub use tunebirch_x::Thing;` spells it; a `use tunebirch_x::…::m;`
/// followed by `pub use m::Thing;` does not, yet hands a dependent the same item.
/// So the names each file binds from a member are collected first, and a re-export whose path
/// starts at one of them counts.
#[test]
fn no_crate_re_exports_another_members_items() {
    let mut offenders = Vec::new();
    for (path, code) in rust_sources() {
        let bound = names_bound_from_members(&code);
        if re_export_heads(&code).any(|head| head.starts_with("tunebirch_") || bound.contains(head))
        {
            offenders.push(path);
        }
    }

    assert!(
        offenders.is_empty(),
        "{offenders:?} re-export another member's items. Every `tunebirch_*` path is a plain \
         import, so the layer is named at the site that reads it — a re-export hands a dependent \
         a crate its manifest was drawn to keep out of reach"
    );
}

/// Every name a `use tunebirch_*::…;` in `code` brings into scope: the tail of each path it names,
/// and the alias wherever one is spelled.
///
/// Statements are read to their `;` rather than to the end of a line, a grouped import being the
/// one rustfmt wraps. Braces are treated as separators, so a nested group contributes its inner
/// names too — which only ever widens the set, and the set is what a re-export is checked against.
fn names_bound_from_members(code: &str) -> BTreeSet<&str> {
    let mut bound = BTreeSet::new();
    let mut from = 0;
    while let Some(at) = code[from..].find("use tunebirch_").map(|rel| rel + from) {
        let path_start = at + "use ".len();
        let Some(len) = code[path_start..].find(';') else {
            break;
        };
        let statement = &code[path_start..path_start + len];
        from = path_start + len;

        for item in statement.split(['{', '}', ',']) {
            let item = item.trim();
            let name = item.rsplit(" as ").next().unwrap_or(item);
            let name = name.rsplit("::").next().unwrap_or(name).trim();
            if !name.is_empty() && !name.starts_with("tunebirch_") && name != "self" && name != "*"
            {
                bound.insert(name);
            }
        }
    }
    bound
}

/// The first path segment of every re-export in `code`, in any visibility `pub` can carry, and one
/// per path where a statement spells more than one.
///
/// `pub(super) use` and `pub(in …) use` are here for the same reason `pub(crate)` is: each one
/// hands the item to somewhere its own manifest does not reach.
///
/// Read to the `;` rather than to the end of a line, for [`names_bound_from_members`]' reason: a
/// root group is the shape rustfmt wraps, and read per line it spells a head on none of them.
fn re_export_heads(code: &str) -> impl Iterator<Item = &str> {
    let mut heads = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find("use ").map(|rel| rel + from) {
        let line_start = code[..at].rfind('\n').map_or(0, |nl| nl + 1);
        let Some(len) = code[at..].find(';') else {
            break;
        };
        let statement = &code[line_start..at + len];
        from = at + len;

        let Some(path) = re_export_path(statement) else {
            continue;
        };
        // A group at the root spells no head of its own and reaches one path per item, so
        // `pub use {a::X, b::Y};` owes two answers rather than whichever it lists first. Splitting
        // on the comma lets a nested group contribute its inner names too, which only ever widens
        // the set the caller tests.
        match path.strip_prefix('{') {
            Some(group) => heads.extend(group.split(',').filter_map(path_head)),
            None => heads.extend(path_head(path)),
        }
    }
    heads.into_iter()
}

/// The path a `pub use` line re-exports through, past whatever names the module's own namespace
/// rather than a segment inside it.
///
/// A leading `::` is the rooted spelling, and `self::` is the namespace a `use` puts its binding
/// in, so `pub use self::m::Thing;` re-exports whatever `m` names. Neither is the head. The third
/// spelling that reaches the same binding, a module naming itself absolutely, is past what a text
/// walk can resolve.
fn re_export_path(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("pub")?;
    // `pub(crate)`, `pub(super)`, `pub(in path)` — or nothing at all.
    let rest = match rest.strip_prefix('(') {
        Some(scoped) => scoped.split_once(')')?.1,
        None => rest,
    };
    let path = rest.trim_start().strip_prefix("use ")?.trim_start();
    Some(path.strip_prefix("::").or_else(|| path.strip_prefix("self::")).unwrap_or(path))
}

/// `path`'s first segment, or `None` where it opens with something that is not one.
fn path_head(path: &str) -> Option<&str> {
    let head = path.trim_start().split(|c: char| !c.is_alphanumeric() && c != '_').next()?;
    (!head.is_empty()).then_some(head)
}

/// **Every member inherits `[workspace.lints]`.**
///
/// `unwrap_used`, `expect_used` and `dead_code` are held by that table and by nothing else — no
/// corpus walk covers them, because `-D warnings` over the whole workspace already did. A member
/// whose manifest omits the stanza opts out of all three at once, compiles clean, and says
/// nothing about it.
///
/// An equality over the members rather than a floor: a floor cannot see a member stop carrying it.
#[test]
fn every_member_inherits_the_workspace_lints() {
    let missing: Vec<String> = member_manifests()
        .into_iter()
        .filter(|(_, manifest)| !inherits_workspace_lints(manifest))
        .map(|(name, _)| name)
        .collect();

    assert!(
        missing.is_empty(),
        "{missing:?} do not carry `[lints] workspace = true`, so `unwrap_used`, `expect_used` \
         and `dead_code` are unenforced there and nothing else in the build is looking"
    );
}

/// Whether `manifest` takes the workspace lint table, in either spelling TOML allows: a `[lints]`
/// section holding `workspace = true`, or the dotted `lints.workspace = true` at the top level.
fn inherits_workspace_lints(manifest: &str) -> bool {
    let mut in_lints = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_lints = line == "[lints]";
            continue;
        }
        let key_is_set = |key: &str| {
            line.strip_prefix(key)
                .map(str::trim_start)
                .and_then(|rest| rest.strip_prefix('='))
                .is_some_and(|value| value.trim() == "true")
        };
        if key_is_set("lints.workspace") || (in_lints && key_is_set("workspace")) {
            return true;
        }
    }
    false
}

/// **Every member sits directly under `crates/`.**
///
/// `tunebirch_testkit`'s `rust_source_roots` enumerates `crates/*/src`, so a member declared by any
/// other path contributes nothing to `rust_sources()` — and every walk over it keeps passing,
/// having quietly stopped asking about that member's source. `MIN_SOURCES` cannot catch it
/// either: the tree is large enough that losing a whole crate still clears the floor.
///
/// An equality against the one pattern rather than a prefix test, because the glob is only one
/// level deep: `crates/tools/thing` starts with `crates/` and is still invisible.
#[test]
fn every_member_lives_where_the_corpus_walks_can_see_it() {
    const PATTERN: &str = "crates/*";

    let members = members_array(&root_file("Cargo.toml"));
    assert!(!members.is_empty(), "the root manifest declares no `members`, or the parse broke");

    let elsewhere: Vec<&String> = members.iter().filter(|entry| *entry != PATTERN).collect();
    assert!(
        elsewhere.is_empty(),
        "{elsewhere:?} are workspace members outside `{PATTERN}`. `rust_source_roots` walks \
         `crates/*/src` and only that, so a member reached by any other path drops out of every \
         corpus walk at once, each of which goes on passing"
    );

    // The glob is only half the property. `rust_source_roots` keys on `crates/*/src`, so a member
    // whose sources sit anywhere else, such as a `[lib] path` into a directory of another name,
    // satisfies the pattern above and still contributes nothing. `MIN_SOURCES` cannot see it
    // either, the tree being large enough that losing a whole crate clears the floor.
    let sourceless: Vec<String> = member_manifests()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !Path::new(REPO_ROOT).join("crates").join(name).join("src").is_dir())
        .collect();
    assert!(
        sourceless.is_empty(),
        "{sourceless:?} are members with no `src/`, so `rust_sources()` reaches none of their \
         code and every walk over it passes without asking about them"
    );
}

/// The entries of the root manifest's `members = [ … ]`, in whatever shape rustfmt or a hand
/// leaves it: the array is read to its closing bracket rather than to the end of its first line.
fn members_array(manifest: &str) -> Vec<String> {
    let Some(after) = manifest
        .split_once("\nmembers")
        .map(|(_, rest)| rest)
        .and_then(|rest| rest.trim_start().strip_prefix('='))
        .and_then(|rest| rest.trim_start().strip_prefix('['))
    else {
        return Vec::new();
    };
    let Some((body, _)) = after.split_once(']') else {
        return Vec::new();
    };
    body.split(',')
        .map(|entry| entry.trim().trim_matches(['"', '\'']).to_owned())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn root_file(name: &str) -> String {
    let path = Path::new(REPO_ROOT).join(name);
    let text = fs::read_to_string(&path).unwrap_or_default();
    assert!(!text.is_empty(), "`{}` would not read", path.display());
    text
}

/// Clippy says nothing about a path into a crate it doesn't know, so a renamed or dropped
/// dependency would take its bans along with every check still green.
#[test]
fn every_ban_names_a_crate_the_workspace_has() {
    let config = root_file("clippy.toml");
    let banned = banned_paths(&config);
    assert!(!banned.is_empty(), "`clippy.toml` bans nothing, or the parse broke");

    let manifest = root_file("Cargo.toml");
    let members = member_manifests();
    let known: BTreeSet<String> = workspace_dependencies(&manifest)
        .chain(members.iter().map(|(name, _)| name.as_str()))
        .chain(["std"])
        .map(|name| name.replace('-', "_"))
        .collect();

    let orphaned: Vec<&str> = banned
        .into_iter()
        .filter(|path| path.split("::").next().is_none_or(|krate| !known.contains(krate)))
        .collect();
    assert!(
        orphaned.is_empty(),
        "{orphaned:?} are banned in `clippy.toml` but start at no crate of ours, so Clippy skips \
         them in silence. Follow the rename, or drop the ban with the dependency"
    );
}

/// The paths `clippy.toml` bans, one to a line in either form Clippy takes: the bare string, or a
/// table's `path`, wherever on its line that key stands since a table can wrap.
fn banned_paths(config: &str) -> Vec<&str> {
    config
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let path_value = line
                .match_indices("path")
                .find_map(|(at, key)| line[at + key.len()..].trim_start().strip_prefix('='));
            let entry = path_value.map_or(line, str::trim_start);
            entry.strip_prefix('"')?.split('"').next()
        })
        .collect()
}

/// Every key of the root manifest's `[workspace.dependencies]`. A wrapped feature list indents its
/// entries and closes on a bracket, so only a key opens a line with a letter.
fn workspace_dependencies(manifest: &str) -> impl Iterator<Item = &str> {
    manifest
        .lines()
        .skip_while(|line| *line != "[workspace.dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| line.starts_with(|c: char| c.is_ascii_alphabetic()))
        .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
}
