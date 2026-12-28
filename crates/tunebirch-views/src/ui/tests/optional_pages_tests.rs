use super::{OptionalPage, fold_nav_index};
use crate::ui::home::NAV_HOME;
use crate::ui::my_library::NAV_MY_LIBRARY;
use crate::ui::radio::NAV_RADIO;

/// The fold runs at boot against a persisted `views.json` and again live from
/// [`super::leave_behind`], and the two share this one function so they cannot disagree about
/// where the user lands. Unfolded, a boot with a page off selects a router branch that is gated
/// away and paints nothing at all, the `PlaceholderView` fall-through passing over both indices.
#[test]
fn a_page_folds_onto_my_library_only_while_its_own_switch_is_off() {
    let only_home = |page| page == OptionalPage::Home;
    let only_radio = |page| page == OptionalPage::Radio;

    assert_eq!(fold_nav_index(NAV_RADIO, only_home), NAV_MY_LIBRARY);
    assert_eq!(fold_nav_index(NAV_RADIO, only_radio), NAV_RADIO, "on, so it stays put");
    assert_eq!(fold_nav_index(NAV_HOME, only_radio), NAV_MY_LIBRARY);
    assert_eq!(fold_nav_index(NAV_HOME, only_home), NAV_HOME, "on, so it stays put");

    // Out of range in either direction is the caller's problem, as it is for the retired fold.
    for other in [0, 1, 2, 3, 8, 9, -1, 42] {
        assert_eq!(fold_nav_index(other, |_| false), other, "{other} has no switch to fold by");
        assert_eq!(fold_nav_index(other, |_| true), other);
    }
}
