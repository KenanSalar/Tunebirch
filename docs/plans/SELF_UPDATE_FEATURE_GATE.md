# Plan: `self-update` Cargo feature gate

Status: **proposed** · Owner: Kenan · Created: 2026-06-16

> **Validated 2026-06-16** against The Cargo Book (Context7
> `/websites/doc_rust-lang_cargo`, feature-flags reference) and the live source
> tree. Corrections from the first draft are flagged inline with **[fix]**.

> **This plan predates the workspace split and now has to argue against
> `docs/adr/0018-what-is-not-split-and-zero-features.md`, which holds the feature count at zero.**
> That ADR names the one condition that would justify the first feature and it is exactly this
> plan's premise: a distribution channel requiring the network fetch and self-replace code to be
> provably absent rather than disabled. So this is not overruled, it is gated. Pursuing a channel
> that asks for it supersedes ADR 18; wanting a smaller binary does not.

## Goal

Make the in-app auto-updater a **compile-time Cargo feature** (`self-update`,
default-on) so we can ship two build configurations from one codebase:

- **GitHub-release artifacts** (the current release pipeline: tarball, AppImage,
  RPM, DEB, MSI) — feature **on**. These *are* the self-update channel: the updater
  downloads the matching signed artifact and installs it (Linux via the polkit
  helper / `pkexec`, Windows via `msiexec`).
- **External package-manager builds** (future: COPR/dnf, Flatpak/Flathub, AUR,
  Debian/Ubuntu repos, Microsoft Store MSIX) — feature **off**. The repository /
  store owns updates, and the network-fetch + self-replace code is *provably
  absent* from the binary (what distro/Flathub/Store reviewers require), not
  merely hidden at runtime.

This is **not "two versions of the app."** It is one codebase, one version
number, two build configs selected by `--no-default-features`. Same `Cargo.toml`
version everywhere; the disabled build simply lacks the update UI and code.

**Why this is an *additive* feature (per Cargo guidance).** The Cargo Book's
rule is that features should be additive — enabling one only *adds* capability.
Here the base build (feature off) is the smaller, repo-friendly binary; enabling
`self-update` *adds* the updater. So `--no-default-features` yields a valid,
smaller build, never a broken one. This is the correct polarity.

## Non-goals

- Authoring the per-repo packaging pipelines (COPR `.spec`, Flatpak manifest,
  AUR `PKGBUILD`, Store MSIX). Tracked separately — see *Follow-ups*.
- Touching the runtime install-detection (`linux_pkg::detect`,
  `system_install::probe`). It stays; the feature flag complements it.
- Gating `desktop_integration` self-deploy (separate concern — see *Follow-ups*).

## Which channel gets which feature state

| Artifact | Built by | `self-update` |
|---|---|---|
| tarball / AppImage / RPM / DEB / MSI in **GitHub Releases** | existing release pipeline | **on** (unchanged) |
| COPR / dnf repo RPM | new `.spec` pipeline | **off** |
| Flatpak / Flathub | new manifest | **off** |
| AUR (`-bin` or source) | `PKGBUILD` | **off** |
| Debian / Ubuntu repo / PPA | new source package | **off** |
| Microsoft Store MSIX | new pipeline | **off** |

> Note: the GitHub-release RPM/DEB keep the updater **on** — the polkit helper
> ships in those packages precisely so the updater can `pkexec`-install the next
> version. The feature-off builds are only the externally-hosted repo artifacts.

## The feature

Three crates name `tunebirch-updater`, so each declares the feature, and only the binary's is on by
default:

```toml
# crates/tunebirch-app/Cargo.toml
[features]
self-update = ["dep:tunebirch-updater"]

# crates/tunebirch-views/Cargo.toml, whose updater callbacks call the app's `run_check` and
# `run_install`
[features]
self-update = ["dep:tunebirch-updater", "tunebirch-app/self-update"]

# crates/tunebirch/Cargo.toml
[features]
default = ["self-update"]
self-update = [
    "dep:tunebirch-updater",
    "tunebirch-app/self-update",
    "tunebirch-views/self-update",
]
```

- The `dep:tunebirch-updater` form is the Cargo-recommended syntax for gating an
  optional dependency: it **suppresses the implicit `tunebirch-updater` feature**,
  so the crate can be pulled in *only* via `self-update` (no second way to enable
  it, no accidental exposure).
- Normal `cargo run` / `cargo build` / GitHub CI → feature on (no change to
  current behavior).
- Feature-off build: `cargo build --release -p tunebirch --no-default-features`
  (still needs the usual Linux GUI/system deps — features only drop the updater).

## Dependency change

`tunebirch-updater` becomes an optional dependency of the three crates that name it:

```toml
tunebirch-updater = { path = "../tunebirch-updater", optional = true }
```

`minisign-verify`, `tar` and the `filetime` under it leave a feature-off build with it, which is
three fewer crates for distro auditors. `semver` leaves the binary but not the build,
`rustc_version` taking it as well. `flate2` stays, `lofty`, `png` and `zip` each needing it.

`reqwest` stays unconditional — it is **shared** with
`crates/tunebirch-net/src/media/fetch/deezer.rs` and
`crates/tunebirch-app/src/services/artist_images.rs`, so it can't be made update-only. (All the
*update-side* reqwest usage lives in `tunebirch-updater`, so the feature-off
build still won't perform any update network I/O.)

## The split

Already made. `tunebirch-updater` holds everything that fetches, verifies or replaces a binary, and
`install_kind` in `tunebirch-platform` everything that only asks what kind of install this is, so no
module inside either needs a gate. Three files in `tunebirch-app` do, each naming the new crate:
`services/update_check.rs`, `services/update_install.rs` and `tasks/updater_daily.rs`.

## Rust touch points

`crates/tunebirch/src/main.rs`
- **Keep ungated:** the `--version` literal-first branch (forward-compat
  contract; it only prints, never calls into the gated install path).
- **[fix] Gate the `.old` reaper** in `prepare_process()` — it calls
  `tunebirch_updater::install::install_target_old()`. Change `#[cfg(target_os = "linux")]` to
  `#[cfg(all(target_os = "linux", feature = "self-update"))]`. (A feature-off
  build never produces a `.old`, so reaping it is moot anyway.)

`crates/tunebirch/src/boot/ui_setup/install.rs`
- **Gate** (`#[cfg(feature = "self-update")]`) the updater sites, which are not one block:
  - in `install_updater_and_onboarding`, the `updater_event_tx/rx` channel,
    `ui::settings::updater_settings::install_event_subscriber(...)` and
    `ui::callbacks::wire_updater(...)`
  - the `updater_daily::spawn(...)` gate (incl. the `else` log branch). It sits inside
    `ui::onboarding::install`'s deferred closure, after the crash notice, which stays: gate the
    `if`/`else` alone, plus the `deferred_spawner` and `updater_event_tx` captures only it uses.
  - the `prune_stale_staging()` boot task in `install_platform_hooks`
  - the imports only those sites use: `watch`, `UpdaterEvent` and `prune_stale_staging`

`crates/tunebirch-app/src/tasks/mod.rs` and `src/services/mod.rs`
- Gate `pub mod updater_daily;`, `pub mod update_check;` and `pub mod update_install;`.

`crates/tunebirch-app/src/state/mod.rs`
- Gate `AppState::http_client()`. It is `pub(crate)` and only the two update services call it, so a
  feature-off build reports it as dead code. `http_client_cell()` stays, serving the rest.

`crates/tunebirch-views/src/ui/callbacks/mod.rs`
- Gate `mod updater;` and `pub use updater::{check_painter, wire as wire_updater};`. The
  `crates/tunebirch-views/src/ui/callbacks/updater/` dir (`check.rs`, `install.rs`, `paint.rs`,
  `mod.rs`) is reached only through those two names: `wire_updater` and the `check_painter`
  handed to `updater_daily::spawn`, both among the `install.rs` sites gated above, so gating the
  whole dir is clean.

`crates/tunebirch-views/src/ui/settings/updater_settings.rs`
- **`install()` stays ungated** — it seeds `UpdaterUi.current-version`
  (also read by `about-section.slint` for the About version row) and
  `system-managed` (via the ungated `is_system_install`).
  Gating it would blank the About version. **[fix]** It also already seeds
  `updates-supported` from `can_self_update()`, the runtime source-build gate, which
  landed after this plan was written and takes the same card by the same route.
  Fold into it rather than adding a second boolean:
  `updater.set_updates_supported(cfg!(feature = "self-update") && can_self_update());`
  (`cfg!(...)` is a runtime bool literal that compiles in both configs).
- **Gate the `UpdaterEvent` import**, `tunebirch_updater` not resolving with the feature off, and
  the imports only the toast subscriber uses. The `install_kind` one stays, both of its functions
  being in `tunebirch-platform`.
- **Gate `install_event_subscriber()` and the private `dispatch()`**
  (`#[cfg(feature = "self-update")]`) — both consume `UpdaterEvent`.

## Slint touch points

**[fix] Nothing to add — the property already exists.**
`crates/tunebirch-ui/ui/globals/updater.slint` carries
`in property <bool> updates-supported: true;`, and
`crates/tunebirch-ui/ui/views/settings/update-section.slint` already ANDs it into
`has-matches`, which takes the card and its settings-search hits together (every
row lives inside `if has-matches: SectionCard`, so no per-row AND is needed).
Seed it as above and the feature-off build gets the same collapse the source-build
gate gets. The `install()` / `restart()` / `check()` callbacks stay defined; with
the feature off the Rust side simply never wires or invokes them (unwired Slint
callbacks are no-ops).

> **Slint pitfall — do NOT wrap the mount in `if`.** In
> `crates/tunebirch-ui/ui/views/settings/pages/updates-page.slint:12` the section is
> `updates := UpdateSection { … }`, and the page's `has-matches` references it by
> id (`updates.has-matches`, line 9), which the no-results predicate in
> `settings-router.slint` then reads. Wrapping `updates` in an `if` would put the id
> inside a conditional and break that sibling reference (and the
> `vertical-stretch` collapse math). Keep the component mounted; gate its content
> + `has-matches` internally instead.
>
> **Updates is its own Settings category now**, so a feature-off build that hides the
> card leaves the panel's Updates row opening an empty page, as a source build does
> today. The panel's rows are an inline literal array, so dropping one is a decision
> for this plan rather than a flag to flip.

`crates/tunebirch-ui/ui/views/settings/about-section.slint` — unchanged (reads `current-version`,
still seeded by the ungated `install()`).

## Doc-comment cleanup (avoids `cargo doc --no-default-features` warnings)

**[fix]** Two ungated files carry intra-doc links to now-gated items. Under
`cargo doc --no-default-features` the link targets won't exist → broken
intra-doc-link warnings. These do **not** fail the clippy/build gate below
(rustdoc lints fire only under `cargo doc`), but per house style fix them by
converting the `[path]` links to plain backticked text:
- `crates/tunebirch-views/src/ui/settings/updater_settings.rs`'s header → `UpdaterEvent`
- `crates/tunebirch-app/src/library/settings/updates.rs`'s header → `run_check`

## CI changes

`.github/workflows/release-build.yml`
- **No `--no-default-features` here.** Existing artifacts are the self-update
  channel and stay feature-on.
- **Add a dual-config build check** so the feature-off path can't bit-rot — one
  cheap job (or a step in the existing lint job):
  ```bash
  cargo clippy --no-default-features --all-targets -- -D warnings
  ```
  (Optionally also `--all-features`, but with a single feature that's identical
  to the default build.)

`--no-default-features` lands in the **new** per-repo pipelines (COPR, Flatpak,
AUR, Store) when those are authored — out of scope here.

## Tests

**[fix]** Test modules are declared per-source-file
(`#[cfg(test)] #[path = "tests/<name>_tests.rs"] mod tests;`), so each rides with
its parent module automatically — no separate gating step:
- Gated parents auto-gate their tests: `update_check_tests` and `updater_daily_tests`.
- The updater's own suites are in `tunebirch-updater`, a workspace member either way, so they run
  under both configs, as `install_kind`'s do.
- `crates/tunebirch/tests/updater_contract.rs` names the crate, so the file opens with
  `#![cfg(feature = "self-update")]`.

Run matrix:
- `cargo test` (default features) — full suite as today.
- `cargo test --no-default-features`: everything but the gated suites, must pass.

## Verification checklist

- [ ] `cargo clippy --all-targets -- -D warnings` (feature on) — clean.
- [ ] `cargo clippy --no-default-features --all-targets -- -D warnings` — clean,
      no dead-code / unused-import warnings (watch the `updater_settings` import).
- [ ] `cargo build -p tunebirch --no-default-features` then
      `cargo tree -p tunebirch --no-default-features | grep -i -e minisign -e updater` → **empty**.
- [ ] (Optional) `cargo doc --no-default-features` — no broken intra-doc links
      after the doc cleanup above.
- [ ] Feature-on run: Settings → Updates section visible, check/install works,
      About shows the version.
- [ ] Feature-off run: Settings → Updates section absent, no-results predicate
      and trailing spacer still behave, About **still shows the version**, no
      daily-check task spawns (the `updater_daily: not spawning` log line is also
      absent because the whole block is gone), no panics.
- [ ] `cargo test` and `cargo test --no-default-features` both green.

## Risks / notes

- **Dead-code / unused-import drift** when feature off — mitigated by the
  dual-config clippy job. The easy-to-miss sites are the imports in
  `updater_settings.rs` and in the binary's `boot/ui_setup/install.rs`.
- **About version regression** — guarded by keeping `install()` ungated; called
  out in the checklist.
- **Slint id-reference breakage** — avoided by the "gate inside, don't `if` the
  mount" approach above.
- **`install_target` vs `install_target_old`**: easy to gate the wrong one; `install_target()`
  is `install_kind`'s and stays, while `install_target_old()` is `tunebirch-updater`'s, so its
  reaper goes behind the flag.
- Binary-size win on feature-off builds is modest (`minisign-verify` is small)
  but the real value is reviewer-facing: the self-replace + network path is
  *gone*, not dormant.

## Follow-ups (separate efforts)

- Per-repo packaging using the feature-off build: AUR `PKGBUILD`, winget
  manifest (uses the feature-on MSI), COPR `.spec`, Flathub manifest +
  `<releases>` in `metainfo.xml`, Chocolatey, apt repo/PPA, Store MSIX.
- Optional sibling feature `desktop-self-deploy` to compile out
  `desktop_integration::refresh_user_install` for Flatpak/sandboxed builds
  (currently runtime-skipped on AppImage/RPM/DEB).
