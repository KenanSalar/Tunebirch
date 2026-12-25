//! Signing in to Last.fm and `ListenBrainz`, through to the stored credential. A failure comes back
//! as the [`LoginError`] the connect dialog has a line for.

use tunebirch_core::error::AppError;

use super::ScrobbleService;
use super::credentials::ListenBrainzCredentials;
use super::providers::lastfm::{self, LastfmError};
use super::providers::listenbrainz;

/// A token the user has yet to approve, and the page to approve it on. No `Debug`, both fields
/// carrying the token.
pub struct LastfmApproval {
    pub token: String,
    pub page: String,
}

#[derive(Debug, thiserror::Error)]
pub enum LoginError {
    #[error("ListenBrainz token rejected")]
    InvalidToken,
    /// Any failure to trade the token for a session, one still to be approved being the usual.
    #[error(transparent)]
    NotApproved(LastfmError),
    #[error(transparent)]
    Unreachable(Box<dyn std::error::Error + Send + Sync>),
    /// The service issued the credential and writing it to disk failed.
    #[error(transparent)]
    NotSaved(AppError),
}

impl ScrobbleService {
    /// Desktop auth, step one. The token goes to [`Self::finish_lastfm_login`] once approved.
    pub async fn begin_lastfm_login(&self) -> Result<LastfmApproval, LoginError> {
        let (api_key, secret) = lastfm_keys()?;
        let token = lastfm::get_token(&self.client(), api_key, secret)
            .await
            .map_err(|e| LoginError::Unreachable(e.into()))?;
        let page = format!("https://www.last.fm/api/auth/?api_key={api_key}&token={token}");
        Ok(LastfmApproval { token, page })
    }

    /// Desktop auth, step two: trades the approved token for a session and stores it.
    pub async fn finish_lastfm_login(&self, token: &str) -> Result<(), LoginError> {
        let (api_key, secret) = lastfm_keys()?;
        let credentials = lastfm::get_session(&self.client(), api_key, secret, token)
            .await
            .map_err(LoginError::NotApproved)?;
        self.set_lastfm_credentials(Some(credentials)).await.map_err(LoginError::NotSaved)
    }

    /// Checks a pasted token and stores it with the name of the account it belongs to.
    pub async fn connect_listenbrainz(&self, token: String) -> Result<(), LoginError> {
        let checked = listenbrainz::validate_token(&self.client(), &self.listenbrainz_base, &token)
            .await
            .map_err(|e| LoginError::Unreachable(e.into()))?;
        if !checked.valid {
            return Err(LoginError::InvalidToken);
        }
        let credentials =
            ListenBrainzCredentials { token, username: checked.user_name.unwrap_or_default() };
        self.set_listenbrainz_credentials(Some(credentials)).await.map_err(LoginError::NotSaved)
    }
}

fn lastfm_keys() -> Result<(&'static str, &'static str), LoginError> {
    lastfm::keys().ok_or_else(|| {
        LoginError::Unreachable(AppError::network_msg("this build has no Last.fm keys").into())
    })
}

#[cfg(test)]
#[path = "tests/login_tests.rs"]
mod tests;
