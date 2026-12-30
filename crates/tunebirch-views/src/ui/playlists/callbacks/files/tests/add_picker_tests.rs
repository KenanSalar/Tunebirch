//! Which playlists the Add-to-Playlist picker lists.

use std::collections::HashMap;

use super::pick_rows;
use crate::ui::fixtures::playlist_stats;
use tunebirch_core::entities::playlist::PlaylistStats;

/// The menus decide whether to offer the picker by counting regular playlists, less one where the
/// menu names its own, so a row listed or dropped by any other rule opens it empty or hides it.
#[test]
fn the_picker_lists_every_regular_playlist_but_the_one_left_out() {
    let playlists = [
        playlist_stats(1, "Mix"),
        PlaylistStats { is_smart: true, ..playlist_stats(2, "Loved") },
        playlist_stats(3, "Focus"),
    ];
    let cases: [(i64, &[i32], &str); 3] = [
        (-1, &[1, 3], "the queue, which is no playlist"),
        (0, &[1, 3], "a menu with no playlist of its own to leave out"),
        (3, &[1], "a playlist's own card or page"),
    ];

    for (exclude, expected, case) in cases {
        let rows = pick_rows(playlists.to_vec(), &HashMap::new(), exclude);
        let listed: Vec<i32> = rows.iter().map(|row| row.id).collect();

        assert_eq!(listed, expected, "{case}");
    }
}
