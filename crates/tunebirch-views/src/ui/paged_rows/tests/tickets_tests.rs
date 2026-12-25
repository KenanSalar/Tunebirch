use super::{KeysetTickets, Load, Ticket};

/// The ticket inside a load, whichever kind it runs as.
fn ticket(load: Load) -> Ticket {
    match load {
        Load::Requery(ticket) | Load::Reload(ticket) => ticket,
    }
}

#[test]
fn only_the_newest_ticket_is_latest() {
    let tickets = KeysetTickets::default();
    let older = tickets.issue_reload();

    let newer = tickets.issue_reload();

    assert_eq!((tickets.is_latest(older), tickets.is_latest(newer)), (false, true));
}

#[test]
fn a_requery_with_no_reload_owed_runs_as_a_requery() {
    let tickets = KeysetTickets::default();

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Requery(_)), "{load:?}");
}

/// A header click right after a heart: the click's load is the one shown, so it has to re-read
/// the rows the heart's library tick would have.
#[test]
fn a_requery_overtaking_a_reload_runs_as_one() {
    let tickets = KeysetTickets::default();
    let _ = tickets.issue_reload();

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Reload(_)), "{load:?}");
}

#[test]
fn a_reload_that_showed_is_owed_no_more() {
    let tickets = KeysetTickets::default();
    let reload = tickets.issue_reload();
    tickets.reload_shown(reload);

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Requery(_)), "{load:?}");
}

#[test]
fn a_requery_standing_in_for_a_reload_settles_it_when_shown() {
    let tickets = KeysetTickets::default();
    let _ = tickets.issue_reload();
    let stand_in = ticket(tickets.issue_requery());
    tickets.reload_shown(stand_in);

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Requery(_)), "{load:?}");
}

/// The older reload lands first, but a second library change came after it asked.
#[test]
fn an_older_reload_showing_leaves_a_newer_one_owed() {
    let tickets = KeysetTickets::default();
    let older = tickets.issue_reload();
    let _ = tickets.issue_reload();
    tickets.reload_shown(older);

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Reload(_)), "{load:?}");
}

/// An open overtaken by a keystroke on the page it leaves asks again before that keystroke's load
/// lands, which is then refused, so the reload the open owed rides on the second requery.
#[test]
fn a_requery_overtaking_a_stand_in_still_runs_as_the_reload() {
    let tickets = KeysetTickets::default();
    let _ = tickets.issue_reload();
    let _ = tickets.issue_requery();

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Reload(_)), "{load:?}");
}

/// A close or a section leave empties the list a load in flight would land in.
#[test]
fn a_revoke_refuses_the_newest_load() {
    let tickets = KeysetTickets::default();
    let reload = tickets.issue_reload();

    tickets.revoke();

    assert!(!tickets.is_latest(reload));
}

/// The next load seats a fresh keyset, so a released list owes no re-read.
#[test]
fn a_revoke_leaves_no_reload_owed() {
    let tickets = KeysetTickets::default();
    let _ = tickets.issue_reload();
    tickets.revoke();

    let load = tickets.issue_requery();

    assert!(matches!(load, Load::Requery(_)), "{load:?}");
}

/// A detail reopened after a release shows its load.
#[test]
fn a_load_asked_for_after_a_revoke_is_the_latest() {
    let tickets = KeysetTickets::default();
    tickets.revoke();

    let reload = tickets.issue_reload();

    assert!(tickets.is_latest(reload));
}
