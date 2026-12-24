//! One install of a published update, from picking the asset to the replaced binary.
//!
//! What stays with the caller is what needs the window: refusing a second click, the painting and
//! the restart.

use crate::state::AppState;
use tunebirch_core::error::{AppError, describe};
use tunebirch_updater::asset_cache::{self, CachedAsset};
use tunebirch_updater::check::{Checked, Verdict, check_for_update};
use tunebirch_updater::event::{UpdateFailure, UpdateResult};
use tunebirch_updater::github::RELEASES_BASE;
use tunebirch_updater::install::{InstallOutcome, download_and_install, installed_version};

/// Installs the published release, reporting the download as 0..=100 through `on_progress`. `None`
/// when the manifest offers nothing newer by now.
pub async fn run_install(
    state: &AppState,
    on_progress: impl Fn(u8) + Send + Sync,
) -> UpdateResult<Option<InstallOutcome>> {
    let http = state.http_client();
    let Some(CachedAsset { version, asset }) = resolve_asset(http).await? else {
        return Ok(None);
    };

    // The signature must carry `version=<version>`, so a manifest that flipped release between the
    // Available toast and the click fails rather than installs.
    let outcome = download_and_install(http, &asset, &version, on_progress).await?;
    if outcome == InstallOutcome::Installed {
        asset_cache::clear();
    }
    Ok(Some(outcome))
}

/// The asset to download, `None` with nothing newer published. A fresh manifest read picks up any
/// URL or signature change since the check; where it fails, the asset cached at the last
/// `Available` stands in, the downstream signature check catching any drift.
async fn resolve_asset(http: &reqwest::Client) -> UpdateResult<Option<CachedAsset>> {
    // A full read rather than a revalidation: a `304` carries no asset, and the manifest is small
    // against the download it precedes.
    match check_for_update(http, RELEASES_BASE, &installed_version()).await {
        Ok(Checked { manifest, verdict, .. }) => match verdict {
            Verdict::Available(asset) => {
                asset_cache::store(manifest.version.clone(), asset.clone());
                Ok(Some(CachedAsset { version: manifest.version, asset }))
            }
            Verdict::UpToDate => {
                log::warn!(
                    "updater: install clicked but server now reports up-to-date \
                     (manifest changed between check and install)"
                );
                Ok(None)
            }
            // The schema moved between the last Available and the click.
            Verdict::UnsupportedSchema => Err(AppError::updater_msg(format!(
                "manifest schema {} is newer than this binary supports",
                manifest.manifest_schema_version
            ))
            .into()),
            Verdict::NoAssetForTarget => {
                Err(AppError::updater_msg("no installable asset for this platform").into())
            }
        },
        Err(e) => {
            // The user saw an Available toast, so the click acts on what it told them about.
            let Some(cached) = asset_cache::snapshot() else {
                return Err(UpdateFailure {
                    kind: e.kind,
                    error: AppError::updater("re-fetch before install failed", e.error),
                });
            };
            log::warn!(
                "updater: re-fetch before install failed ({:?}); \
                 falling back to cached asset: {}",
                e.kind,
                describe(&e)
            );
            Ok(Some(cached))
        }
    }
}
