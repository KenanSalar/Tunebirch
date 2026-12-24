//! The lyrics feature's contract with the user, in the parts only the markup carries: the lookup
//! switch worded alike on both cards, the menu's reserved height, and what the panel mounts.

use tunebirch_testkit::strip_line_comments;

const SETTINGS_CARD: &str =
    include_str!("../../tunebirch-ui/ui/views/settings/lyrics-section.slint");
const WELCOME_CARD: &str =
    include_str!("../../tunebirch-ui/ui/components/onboarding/features-panel.slint");

/// **One switch, one sentence.** The Services card and the welcome card offer the same setting, and
/// the features panel says in its own header that both must describe it identically. Two copies of
/// a label drift the moment one is reworded, and the reader who met the feature on the welcome card
/// then cannot find it in Settings.
#[test]
fn the_lyrics_switch_reads_the_same_on_both_cards() {
    const LABEL: &str = r#"@tr("Look up lyrics online")"#;
    const DESCRIPTION: &str = r#"@tr("Let Tunebirch ask lrclib.net for lyrics")"#;

    assert!(SETTINGS_CARD.contains(LABEL), "the Settings card no longer spells the label");
    assert!(WELCOME_CARD.contains(LABEL), "the welcome card no longer spells the label");
    assert!(SETTINGS_CARD.contains(DESCRIPTION), "the Settings card reworded its description");
    assert!(WELCOME_CARD.contains(DESCRIPTION), "the welcome card reworded its description");
}

const LYRICS_MENU: &str =
    include_str!("../../tunebirch-ui/ui/components/now-playing/lyrics-menu.slint");

/// What the menu draws as a row, each a menu row's height.
const LYRICS_MENU_ROWS: [&str; 2] = ["OverflowRow {", "FlyoutStepper {"];

/// **The popup reserves its height by hand, so the rows it draws have to be counted right.**
/// `menu-h` multiplies `FlyoutMetrics.menu-row-h` by a literal that nothing derives, and another
/// row added without touching it is clipped off the bottom of a popup that still looks deliberate.
///
/// The menu this one replaced carried the same pin and took it along when that file was deleted.
/// The menu came back a few commits later and the pin did not, which is the shape to watch for:
/// a pin keyed on one file's name dies with the file, and nothing says so.
#[test]
fn the_lyrics_menu_reserves_a_row_for_every_row_it_draws() {
    let source = strip_line_comments(LYRICS_MENU);
    let rows: usize = LYRICS_MENU_ROWS.iter().map(|row| source.matches(row).count()).sum();
    let reserved = format!("FlyoutMetrics.menu-row-h * {rows}");

    assert!(
        rows > 0,
        "no row left in the lyrics menu, so the count below would pass against nothing"
    );
    assert!(
        source.contains(&reserved),
        "the lyrics menu draws {rows} row(s) but `menu-h` does not reserve `{reserved}`"
    );
}

/// **Every row is drawn whether or not it can act.** That is what lets the reserve above be a
/// constant, and it keeps a row from moving under the pointer between one open and the next.
///
/// A row mounted behind an `if` leaves the count above correct and breaks both, so the check is
/// its spelling: `button-enabled` or `enabled` gates the action, never the mount.
#[test]
fn no_lyrics_menu_row_is_mounted_behind_a_condition() {
    let source = strip_line_comments(LYRICS_MENU);
    let conditional: Vec<&str> =
        LYRICS_MENU_ROWS.into_iter().filter(|row| source.contains(&format!(": {row}"))).collect();

    assert_eq!(
        conditional,
        [] as [&str; 0],
        "a lyrics menu row is mounted conditionally, so the popup's fixed reserve is now wrong \
         for one of its two states. Gate the action with `button-enabled` or `enabled` and draw \
         the row either way"
    );
}

/// The panel itself, whose contract is mostly what it refuses to declare.
const LYRICS_PANEL: &str =
    include_str!("../../tunebirch-ui/ui/components/now-playing/lyrics-panel.slint");

/// The leaves the panel mounts inside that same branch, which inherit its prohibition.
///
/// Named rather than walked: the panel's own imports are the list, and a leaf that stops being
/// mounted here is a change to the panel this pin already reads.
const PANEL_LEAVES: [(&str, &str); 2] = [
    (
        "np-empty-state.slint",
        include_str!("../../tunebirch-ui/ui/components/now-playing/np-empty-state.slint"),
    ),
    (
        "np-overlay-scrollbar.slint",
        include_str!("../../tunebirch-ui/ui/components/now-playing/np-overlay-scrollbar.slint"),
    ),
];

/// The view that decides which of three things the right-hand column is.
const NOW_PLAYING_VIEW: &str = include_str!("../../tunebirch-ui/ui/views/now-playing-view.slint");

/// **The panel is mounted behind an `if`, so it may declare no change tracker.**
///
/// A tracker in a dropped branch stays registered against whatever it watched, and the shape that
/// panics is one re-dirtied on the frame the branch goes. The follow is driven from a `Timer`
/// instead and the glide is arithmetic, so the file's own header states this as a rule. Nothing
/// enforced it, and the two spellings that would put it back both read as ordinary Slint.
///
/// **The leaves it mounts are read too**, the branch dropping them with it: markup lifted out of
/// this file to be shared is markup that would otherwise leave the prohibition behind.
#[test]
fn nothing_in_the_lyrics_panel_watches_a_property() {
    let source = strip_line_comments(LYRICS_PANEL);

    for (name, leaf) in PANEL_LEAVES {
        let leaf = strip_line_comments(leaf);
        assert!(!leaf.contains("changed "), "`{name}` holds a tracker the panel may not mount");
        assert!(!leaf.contains("animate "), "`{name}` holds an animation the panel may not mount");
    }

    assert!(!source.contains("changed "), "a `changed` handler is a tracker this may not hold");
    assert!(
        !source.contains("animate "),
        "an `animate` on the scroll target is a tracker too, and the one re-dirtied every frame"
    );
    assert!(
        source.contains("Timer {"),
        "the timer is what the prohibition exists to leave in place, so its absence means this \
         pin is guarding a file that no longer follows anything"
    );
}

/// The three arms are each other's negations, and the heading is a fourth spelling of the same
/// decision. A pair that stops agreeing mounts two panels into one slot or none at all.
#[test]
fn the_now_playing_column_mounts_exactly_one_arm() {
    let source = tunebirch_testkit::code_tokens(NOW_PLAYING_VIEW);

    let arms = [
        "if !Player.vm.has_station && !Lyrics.enabled: UpNextList {",
        "if !Player.vm.has_station && Lyrics.enabled: LyricsPanel {",
        "if Player.vm.has_station: Rectangle {",
    ];
    for arm in arms {
        assert_eq!(
            source.matches(arm).count(),
            1,
            "the column's arms have to stay one apiece, and `{arm}` is not"
        );
    }

    // The heading names whichever arm is up, so it has to branch on the same two properties in
    // the same order. Read the other way round it labels a station panel "Lyrics".
    let station_at = source.find("Player.vm.has_station ? @tr(\"Station\")");
    let lyrics_at = source.find("Lyrics.enabled ? @tr(\"Lyrics\")");
    assert!(
        matches!((station_at, lyrics_at), (Some(station), Some(lyrics)) if station < lyrics),
        "the column heading must test the station before the lyrics switch, as the mounts do"
    );
}

/// **The bar's lane is one number and the panel spells it three times.**
///
/// The column pads itself by it, the bar is drawn at it, and the width handed to Rust has it
/// subtracted. Drop the last and every line is measured against a width the panel does not have,
/// so the wrap estimate and the drawn text disagree by exactly a scrollbar down a whole sheet.
#[test]
fn the_lyrics_panel_reserves_its_scrollbar_lane_everywhere_it_matters() {
    let source = tunebirch_testkit::code_tokens(LYRICS_PANEL);

    let roles = [
        ("the column's own padding", "padding-right: Theme.scrollbar-slot;"),
        ("the bar drawn in it", "width: Theme.scrollbar-slot;"),
        ("the width reported to Rust", "sv.visible-width - Theme.scrollbar-slot"),
    ];
    for (role, spelling) in roles {
        assert!(source.contains(spelling), "{role} no longer reads the shared lane");
    }
}
