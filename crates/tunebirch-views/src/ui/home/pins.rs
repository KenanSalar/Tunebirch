//! Home's pins: the tiles above its rows, and what a card's menu asks to tell Pin from Unpin. Unlike
//! the rows they are kept while the page is off screen, that menu being raised on every page.

use std::rc::Rc;
use std::sync::Arc;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};

use crate::ui::callbacks::macros::spawn_logged;
use crate::ui::model_diff::apply_rows_keyed;
use crate::ui::paged_rows::tickets::KeysetTickets;
use crate::ui::shell::notifications::{NotificationParams, NotificationsUi, TOAST_AUTO_DISMISS_MS};
use crate::ui::signal::on_signal;
use crate::ui::util::{clamp_i64_to_i32, installed, opt_shared, spawn_on_ui};
use tunebirch_app::library;
use tunebirch_app::library::entity_tracks::EntityKind;
use tunebirch_app::library::home::PinnedCard;
use tunebirch_app::state::AppState;
use tunebirch_core::entities::home::{HomePin, MAX_HOME_PINS, PinOutcome};
use tunebirch_core::error::describe;
use tunebirch_ui::{AppWindow, Home, HomePin as UiHomePin, HomeText, NotificationVariant};

/// Wires the pins but for a click on one, which opens a detail and so is wired with the page. Apart
/// from [`super::install`] for the `Rc<NotificationsUi>` a refused pin's toast needs.
pub fn install(ui: &AppWindow, state: &AppState, notifications: &Rc<NotificationsUi>) {
    let pins: Rc<VecModel<UiHomePin>> = Rc::new(VecModel::default());
    ui.global::<Home>().set_pins(ModelRc::from(pins));

    let weak = ui.as_weak();
    ui.global::<Home>().on_is_pinned(move |kind, id, _generation| {
        let Some(ui) = weak.upgrade() else { return false };
        ui.global::<Home>().get_pins().iter().any(|pin| pin.kind == kind && pin.id == id)
    });
    wire_pin(ui, state, notifications);
    wire_unpin(ui, state);
    follow_changes(ui, state);
}

/// The pin a card of `kind` makes, or `None`, logged, for a kind Home takes none of.
pub(super) fn pin_of(kind: &str, id: i32) -> Option<HomePin> {
    let id = i64::from(id);
    match EntityKind::from_token(kind) {
        Some(EntityKind::Album) => Some(HomePin::Album(id)),
        Some(EntityKind::Artist) => Some(HomePin::Artist(id)),
        Some(EntityKind::Playlist) => Some(HomePin::Playlist(id)),
        Some(EntityKind::Genre | EntityKind::Track) | None => {
            log::warn!("home: no pin for card kind {kind}");
            None
        }
    }
}

fn wire_pin(ui: &AppWindow, state: &AppState, notifications: &Rc<NotificationsUi>) {
    let s = state.clone();
    let notifications = Rc::clone(notifications);
    let weak = ui.as_weak();
    ui.global::<Home>().on_pin(move |kind, id| {
        let Some(pin) = pin_of(&kind, id) else { return };
        let (s, notifications, weak) = (s.clone(), Rc::clone(&notifications), weak.clone());
        spawn_on_ui("home::pin", async move {
            match library::home::pin(&s, pin).await {
                Ok(PinOutcome::Pinned) => {}
                Ok(PinOutcome::Full) => tell_full(&weak, &notifications),
                Err(e) => log::warn!("home::pin({pin:?}): {}", describe(&e)),
            }
        });
    });
}

fn tell_full(weak: &Weak<AppWindow>, notifications: &NotificationsUi) {
    let Some(ui) = weak.upgrade() else { return };
    let text = ui.global::<HomeText>();
    let notice = NotificationParams::plain(
        NotificationVariant::Warning,
        text.invoke_pins_full_title(),
        text.invoke_pins_full_message(clamp_i64_to_i32(MAX_HOME_PINS)),
    );
    notifications.show_auto_dismiss(notice, TOAST_AUTO_DISMISS_MS);
}

fn wire_unpin(ui: &AppWindow, state: &AppState) {
    let s = state.clone();
    ui.global::<Home>().on_unpin(move |kind, id| {
        let Some(pin) = pin_of(&kind, id) else { return };
        let s = s.clone();
        spawn_logged!(s, "home::unpin", library::home::unpin(&s, pin));
    });
}

/// Reads the pins now, and again whenever they or what they name may have changed.
fn follow_changes(ui: &AppWindow, state: &AppState) {
    let reads = Arc::new(KeysetTickets::default());
    read(ui, state, &reads);
    for signal in [&state.library_changed, &state.home_pins_changed] {
        let (s, reads) = (state.clone(), Arc::clone(&reads));
        let installed =
            on_signal(signal, ui.as_weak(), "home-pins", move |ui| read(ui, &s, &reads));
        if let Err(e) = installed {
            log::warn!("{}", describe(&e));
        }
    }
}

/// Does nothing while Home is off, turning it on being a change of its own.
fn read(ui: &AppWindow, state: &AppState, reads: &Arc<KeysetTickets>) {
    if !state.home_enabled.get() {
        return;
    }
    let ticket = reads.issue_reload();
    let (s, reads, weak) = (state.clone(), Arc::clone(reads), ui.as_weak());
    state.runtime.spawn(async move {
        let pins: Vec<UiHomePin> = match library::home::pins(&s.db).await {
            Ok(pins) => pins.iter().map(to_slint_pin).collect(),
            Err(e) => {
                log::warn!("home::pins: {}", describe(&e));
                return;
            }
        };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if reads.is_latest(ticket) {
                show(&ui, pins);
            }
        });
    });
}

fn show(ui: &AppWindow, pins: Vec<UiHomePin>) {
    let home = ui.global::<Home>();
    let shown = home.get_pins();
    if let Some(model) = installed::<VecModel<_>, _>(&shown, "Home.pins") {
        apply_rows_keyed(model, pins, |pin| (pin.kind.clone(), pin.id));
        home.set_pins_generation(home.get_pins_generation().wrapping_add(1));
    }
}

fn to_slint_pin(card: &PinnedCard) -> UiHomePin {
    match card {
        PinnedCard::Album(album) => UiHomePin {
            kind: SharedString::from("album"),
            id: clamp_i64_to_i32(album.id),
            title: SharedString::from(album.name.as_str()),
            artwork_path: opt_shared(album.artwork_path.as_deref()),
            artist_id: clamp_i64_to_i32(album.artist_id),
            ..UiHomePin::default()
        },
        PinnedCard::Artist(artist) => UiHomePin {
            kind: SharedString::from("artist"),
            id: clamp_i64_to_i32(artist.id),
            title: SharedString::from(artist.name.as_str()),
            artwork_path: opt_shared(artist.image_path.as_deref()),
            ..UiHomePin::default()
        },
        PinnedCard::Playlist(playlist) => UiHomePin {
            kind: SharedString::from("playlist"),
            id: clamp_i64_to_i32(playlist.id),
            title: SharedString::from(playlist.name.as_str()),
            artwork_path: opt_shared(playlist.thumbnail_path.as_deref()),
            description: opt_shared(playlist.description.as_deref()),
            is_smart: playlist.is_smart,
            ..UiHomePin::default()
        },
    }
}

#[cfg(test)]
#[path = "tests/pins_tests.rs"]
mod tests;
