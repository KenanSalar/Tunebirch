//! Source pin for the scrollbar convention: nothing in the Slint tree paints
//! Slint's stock scrollbar.
//!
//! Also for what a scroller does with a *drag*, which lands here rather than beside itself
//! because it is answered on the same elements by the same block walk.
//!
//! The rule is both policies `always-off` on every scroller, with a sibling
//! `OverlayScrollbar` pinned by absolute coordinates, because std-widgets' bar paints
//! inside padded containers and can't be reskinned. A drifted scroller reads as a
//! different app the moment its content overflows, and looks fine in the file it lives in.
//!
//! Two checks, because the two failures are different shapes. A wrong *value* is the one
//! you can grep for. An *omitted* policy is what only the per-block walk sees: a flat
//! search would let a scroller borrow the opt-out of a scroller nested inside it, which
//! is exactly the arrangement both composite views have.

use tunebirch_testkit::{
    MIN_SLINT_SOURCES, UI_DIR, blocks_named, normalize_ws as normalized, own_binding,
    stripped_sources,
};

/// The element the two opt-out walks recognise, [`LIST_VIEW`]'s own among them. `Flickable` is
/// deliberately absent, and the reason differs per walk: it owns no scrollbar pair to turn off, and
/// its own `mouse-drag-pan-enabled` defaults on where every style's `ScrollView` pins it off. The
/// tree declares none — held by [`the_tree_declares_no_bare_flickable`], since one that
/// appears is outside every walk in this file.
const SCROLLER: &str = "ScrollView";

/// The `ListView` every list is made of, which turns off for them all what a `ScrollView` turns off
/// at its mount.
const LIST_VIEW: &str = "components/list-view.slint";
const AXES: [&str; 2] = ["horizontal", "vertical"];
const OPT_OUT: &str = "always-off";

/// Everything under this directory mounts inside the dialog card, so its scrollbars sit
/// on `surface0` rather than on the page. `multiline-input.slint` is named beside it
/// because it is only ever mounted there, despite living a directory up.
const DIALOG_DIR: &str = "components/dialog/";
const DIALOG_STRAYS: [&str; 1] = ["multiline-input.slint"];
const CARD_TRACK: &str = "track-color: Theme.scrollbar-track-on-card;";

/// The card surfaces, every one of them click-to-open. Scoped to the directory rather than
/// listed, so a new one is held on the day it lands.
const GRID_DIR: &str = "components/grid/";

const DRAG_PAN: &str = "mouse-drag-pan-enabled";
const DRAG_PAN_OPT_OUT: &str = "false";

/// The two components that own a `TrackList`'s bar — the plain page and the
/// nested-under-another-scroller case. They are the only files allowed to bind a list's
/// vertical metrics onto an `OverlayScrollbar`.
const SCROLLBAR_COMPONENTS: [&str; 2] =
    ["components/track-list-scrollbars.slint", "components/composite-scrollbars.slint"];

/// The band a `TrackList`'s vertical bar has to clear and the height of what's left —
/// the two metrics **only** a `TrackList` publishes, only it having a column header
/// above its scrolling region.
///
/// Deliberately not `v-viewport-height` / `v-visible-height`, which every entity card
/// grid publishes too: those mount a *single* bar over a body with no header and no
/// horizontal axis. Either name inside an `OverlayScrollbar` block is a hand-rolled
/// pair; both appear in the converted hosts as hand-overs *outside* one, which is what
/// the block walk separates.
const TRACK_LIST_V_METRICS: [&str; 2] = ["body-y", "body-height"];

/// The whole tree, comment-stripped, paired with the file it came from.
fn sources() -> Vec<(String, String)> {
    stripped_sources(UI_DIR, "slint", MIN_SLINT_SOURCES)
}

/// Whether `src` mounts `component` at all.
fn mounts(src: &str, component: &str) -> bool {
    !blocks_named(src, component).is_empty()
}

/// Whether `body` turns the stock bar off on `axis`. Its own binding only: the composite views nest
/// a `TrackList`'s scrollers inside their own, so one binding nothing would pass on its child's.
fn opts_out_of_stock_bar(body: &str, axis: &str) -> bool {
    own_binding(body, &format!("{axis}-scrollbar-policy")) == Some(OPT_OUT)
}

/// Whether `body` turns drag-to-pan off at its own depth.
fn opts_out_of_drag_pan(body: &str) -> bool {
    own_binding(body, DRAG_PAN) == Some(DRAG_PAN_OPT_OUT)
}

/// The check that catches an omission, which is the shape most drift takes.
#[test]
fn every_scroller_opts_out_of_the_stock_scrollbar() {
    let sources = sources();
    let mut blocks = 0usize;
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        for body in blocks_named(src, SCROLLER) {
            blocks += 1;
            for axis in AXES {
                if !opts_out_of_stock_bar(body, axis) {
                    offenders.push(format!(
                        "{path}: {SCROLLER} does not set {axis}-scrollbar-policy: {OPT_OUT}"
                    ));
                }
            }
        }
    }

    assert!(blocks >= 10, "only {blocks} scrollers found, so the walk is broken");
    assert!(
        offenders.is_empty(),
        "every ScrollView must turn both stock scrollbars off and mount an OverlayScrollbar \
         instead, std-widgets' bar painting inside padded containers:\n{}",
        offenders.join("\n")
    );
}

/// A click on a card or a row and a drag-pan are one gesture, and which of them a scroller gets is
/// the *style's* answer unless it states one: every style's `ScrollView` publishes
/// `mouse-drag-pan-enabled` off today, so a scroller binding nothing rides a default no file here
/// owns. Where the pan is on, an early drift hands a press to the flickable and every item under it
/// is sent a cancel, so it never lands as a click, on a list long enough to flick and nowhere else.
#[test]
fn every_list_and_card_strip_opts_out_of_drag_to_pan() {
    let sources = sources();
    let mut found = Vec::new();
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        if !path.contains(GRID_DIR) && path != LIST_VIEW {
            continue;
        }
        for body in blocks_named(src, SCROLLER) {
            found.push(path.as_str());
            if !opts_out_of_drag_pan(body) {
                offenders.push(format!("{path}: {SCROLLER} does not set {DRAG_PAN} false"));
            }
        }
    }

    assert!(found.contains(&LIST_VIEW), "the walk never reached `{LIST_VIEW}`: {found:?}");
    assert!(
        found.iter().any(|path| path.contains(GRID_DIR)),
        "the walk never reached a scroller under `{GRID_DIR}`: {found:?}"
    );
    assert!(
        offenders.is_empty(),
        "a click acts on a card or a row, so drag-to-pan costs a click it intercepts and buys a \
         gesture nothing here wants:\n{}",
        offenders.join("\n")
    );
}

/// What [`LIST_VIEW`] turns off holds only for a list that is one of its own and binds none of it
/// back. std's `ListView` has the same name, so the import is all that tells the two apart.
#[test]
fn every_list_is_our_own_and_leaves_its_scroller_alone() {
    let sources = sources();
    let mut lists = 0usize;
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        let imports_stds = src.lines().any(|line| {
            line.starts_with("import") && line.contains("ListView") && line.contains("std-widgets")
        });
        if imports_stds {
            offenders.push(format!("{path}: imports std's ListView"));
        }
        for body in blocks_named(src, "ListView") {
            lists += 1;
            let policies = AXES.map(|axis| format!("{axis}-scrollbar-policy"));
            for name in policies.iter().map(String::as_str).chain([DRAG_PAN]) {
                if own_binding(body, name).is_some() {
                    offenders.push(format!("{path}: a ListView binds {name}"));
                }
            }
        }
    }

    assert!(lists >= 15, "only {lists} lists found, so the walk is broken");
    assert!(
        offenders.is_empty(),
        "every list is `{LIST_VIEW}`'s, which answers for its bars and its drag-pan:\n{}",
        offenders.join("\n")
    );
}

/// The two opt-out walks key on [`SCROLLER`], so what makes them complete is that nothing
/// declares a bare `Flickable`, which carries the `true` drag-pan default the opt-outs exist
/// to pin against and is invisible to every needle here.
#[test]
fn the_tree_declares_no_bare_flickable() {
    let offenders: Vec<_> = sources()
        .iter()
        .filter(|(_, src)| mounts(src, "Flickable"))
        .map(|(path, _)| format!("{path}: declares a bare Flickable"))
        .collect();

    assert!(
        offenders.is_empty(),
        "a bare `Flickable` sits outside every walk in this file and opts into drag-to-pan \
         by writing nothing at all — reach for `ScrollView` or `ListView`:\n{}",
        offenders.join("\n")
    );
}

/// A bar on a dialog card takes a track colour of its own. The default is `surface0` at
/// half alpha, which over a `surface0` card composites to exactly `surface0` — zero
/// contrast, so the thumb floats with nothing saying how far the list runs. It looks
/// like a missing feature rather than a wrong colour, and a new dialog scrollbar
/// inherits it by writing nothing at all.
///
/// Most dialog scrollers reach it through `DialogScrollPane`, which states it once for every
/// host it serves; what this still covers is that pane plus the bars whose scroller is shaped
/// differently enough to hand-roll one. So the floor is well under the count — a host moving
/// onto the pane *lowers* it, which is the direction that means the colour is stated in fewer
/// places rather than in none.
#[test]
fn every_dialog_scrollbar_takes_the_track_that_reads_on_a_card() {
    let sources = sources();
    let mut bars = 0usize;
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        let in_dialog =
            path.contains(DIALOG_DIR) || DIALOG_STRAYS.iter().any(|stray| path.ends_with(stray));
        if !in_dialog {
            continue;
        }
        for body in blocks_named(src, "OverlayScrollbar") {
            bars += 1;
            if !normalized(body).contains(CARD_TRACK) {
                offenders.push(format!("{path}: OverlayScrollbar does not set {CARD_TRACK}"));
            }
        }
    }

    assert!(bars >= 3, "only {bars} dialog scrollbars found — the walk is broken");
    assert!(
        offenders.is_empty(),
        "an OverlayScrollbar on a dialog card composites the default track into the \
         card exactly, leaving only the thumb visible:\n{}",
        offenders.join("\n")
    );
}

/// The check that catches a wrong value, wherever it is spelled — including on an
/// element this walk doesn't know about yet.
#[test]
fn no_scrollbar_policy_asks_for_the_stock_bar() {
    let sources = sources();
    let mut policies = 0usize;
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        let mut from = 0;
        while let Some(at) = src[from..].find("scrollbar-policy:").map(|rel| rel + from) {
            let value_at = at + "scrollbar-policy:".len();
            from = value_at;
            let Some(end) = src[value_at..].find(';').map(|rel| rel + value_at) else {
                continue;
            };
            policies += 1;
            let value = src[value_at..end].trim();
            if value != OPT_OUT {
                offenders.push(format!("{path}: scrollbar-policy: {value}"));
            }
        }
    }

    assert!(policies >= 25, "only {policies} policies found — the walk is broken");
    assert!(
        offenders.is_empty(),
        "the only scrollbar in the tree is OverlayScrollbar, so every policy reads \
         `{OPT_OUT}`:\n{}",
        offenders.join("\n")
    );
}

/// **A `TrackList`'s bar comes from a component; nobody hand-rolls it again.**
///
/// Six pages had — the three Songs tabs and the Album / Genre / Playlist detail bodies —
/// and they had already drifted into two spellings of the vertical anchor:
/// `tl.absolute-position.y - root.absolute-position.y + tl.body-y` in the details, a bare
/// `tl.y + tl.body-y` in the tabs. Both are right at their own nesting depth, and the
/// short one stops being right the moment a wrapper appears above it — silently, since
/// nothing about it reads wrong.
///
/// **Anchored on the header-band metrics, inside a bar's own block.** The six hosts still
/// spell `body-y:` and `body-height:` — as property hand-overs to `TrackListScrollbars`,
/// *outside* any `OverlayScrollbar { … }` — so the block walk is what tells a hand-over
/// from a mount. Every entity card grid stays out for the same reason and is worth naming,
/// since widening the needle would sweep them in: each mounts a lone vertical bar over a
/// body with no header.
#[test]
fn no_page_hand_rolls_a_track_lists_scrollbars() {
    let sources = sources();
    let mut bars = 0usize;
    let mut offenders = Vec::new();

    for (path, src) in &sources {
        if SCROLLBAR_COMPONENTS.iter().any(|owner| path.ends_with(owner)) {
            continue;
        }
        for body in blocks_named(src, "OverlayScrollbar") {
            bars += 1;
            if let Some(metric) = TRACK_LIST_V_METRICS.iter().find(|m| body.contains(**m)) {
                offenders.push(format!("{path}: OverlayScrollbar binds {metric}"));
            }
        }
    }

    assert!(bars >= 10, "only {bars} non-component scrollbars found — the walk is broken");
    assert!(
        offenders.is_empty(),
        "a plain `TrackList` page mounts `components/track-list-scrollbars.slint`'s \
         `TrackListScrollbars` on its root, after the list, at `x: 0; y: 0; width: 100%; \
         height: 100%` — never a hand-rolled bar, which drifts on the anchor. A list nested \
         *under* another scroller wants `CompositeScrollbars` instead:\n{}",
        offenders.join("\n")
    );
}
