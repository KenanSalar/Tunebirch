//! Connecting `ListenBrainz`: what a pasted token leaves stored, and which failure the dialog is
//! handed when it leaves nothing. Last.fm's sign-in has no case here for the reason `helpers`
//! gives.

use tunebirch_testkit::http::{TestResponse, TestServer};

use super::super::credentials::{self, ListenBrainzCredentials};
use super::super::tests::helpers::{TestResult, init_service, lb_love_service, paths_in};
use super::LoginError;
use tunebirch_core::entities::integrations::ScrobbleFlags;

const ACCEPTED: &str =
    r#"{"code": 200, "message": "Token valid.", "valid": true, "user_name": "listener"}"#;

/// `ListenBrainz` answers a token it doesn't know with a 200.
const REJECTED: &str = r#"{"code": 200, "message": "Token invalid.", "valid": false}"#;

#[tokio::test]
async fn an_accepted_token_is_stored_with_the_account_it_belongs_to() -> TestResult {
    let server = TestServer::start(|_| TestResponse::ok(ACCEPTED))?;
    let dir = tempfile::tempdir()?;
    let paths = paths_in(dir.path());
    let service =
        init_service(&paths, &ScrobbleFlags::default()).with_listenbrainz_base(server.base_url());

    service.connect_listenbrainz("tok".to_owned()).await?;

    let stored = credentials::load(&paths.scrobble_credentials_path)?;
    let expected =
        ListenBrainzCredentials { token: "tok".to_owned(), username: "listener".to_owned() };
    assert_eq!(stored.listenbrainz, Some(expected));
    Ok(())
}

/// A mistyped token must not sign out the account that is already connected.
#[tokio::test]
async fn a_rejected_token_is_named_and_leaves_the_connected_account_alone() -> TestResult {
    let server = TestServer::start(|_| TestResponse::ok(REJECTED))?;
    let dir = tempfile::tempdir()?;
    let service = lb_love_service(&paths_in(dir.path()), false)
        .await?
        .with_listenbrainz_base(server.base_url());

    let outcome = service.connect_listenbrainz("mistyped".to_owned()).await;

    assert!(matches!(outcome, Err(LoginError::InvalidToken)), "{outcome:?}");
    assert_eq!(service.status().listenbrainz.username.as_deref(), Some("lb-user"));
    Ok(())
}

/// Told their token is bad during an outage, a user replaces one that works.
#[tokio::test]
async fn a_service_that_is_down_is_unreachable_rather_than_a_bad_token() -> TestResult {
    let server = TestServer::start(|_| TestResponse::status(503))?;
    let dir = tempfile::tempdir()?;
    let service = init_service(&paths_in(dir.path()), &ScrobbleFlags::default())
        .with_listenbrainz_base(server.base_url());

    let outcome = service.connect_listenbrainz("tok".to_owned()).await;

    assert!(matches!(outcome, Err(LoginError::Unreachable(_))), "{outcome:?}");
    Ok(())
}

/// The account shows as connected either way, so this failure is all that says it won't be after a
/// restart.
#[tokio::test]
async fn an_accepted_token_that_cannot_be_written_is_reported_as_unsaved() -> TestResult {
    let server = TestServer::start(|_| TestResponse::ok(ACCEPTED))?;
    let dir = tempfile::tempdir()?;
    let paths = paths_in(dir.path());
    // A directory in the file's place is what the write can't replace.
    std::fs::create_dir(&paths.scrobble_credentials_path)?;
    let service =
        init_service(&paths, &ScrobbleFlags::default()).with_listenbrainz_base(server.base_url());

    let outcome = service.connect_listenbrainz("tok".to_owned()).await;

    assert!(matches!(outcome, Err(LoginError::NotSaved(_))), "{outcome:?}");
    Ok(())
}
