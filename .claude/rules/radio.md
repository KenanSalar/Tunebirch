---
paths:
  - crates/tunebirch-views/src/ui/radio/**/*.rs
  - crates/tunebirch-views/src/ui/nav_history.rs
  - crates/tunebirch-views/src/ui/optional_pages.rs
  - crates/tunebirch/src/boot/ui_setup/views.rs
  - crates/tunebirch-ui/ui/app-window.slint
  - crates/tunebirch-ui/ui/layout/sidebar.slint
  - crates/tunebirch-app/src/library/radio/**/*.rs
  - crates/tunebirch-app/src/library/playback.rs
  - crates/tunebirch-stream/src/**/*.rs
  - crates/tunebirch-core/src/player/**/*.rs
  - crates/tunebirch-engine/src/player/engine/**/*.rs
---

# Internet radio

- **A new way onto nav 10 owes `ui::optional_pages::leave_behind` a line**, or switching Radio off
  leaves a route onto an empty panel. Home, nav 11, is taken away by the same function.
- **Nothing logs a stream URL**, which can carry a session token without reading as one.
- **`id == 0` means "no database row"**, given that meaning once in `rows::station_has_row` and
  spelled by hand where `tunebirch-views` can't be named: `record_probed_codec` and
  `PlayerState::to_persisted`. Grep the raw spelling when its meaning moves.
