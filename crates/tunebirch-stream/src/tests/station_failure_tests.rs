//! What a failing station puts in the log: why it failed, and not its address, which can carry a
//! session token into a public issue.

use std::error::Error;
use std::io;
use std::iter::successors;

use reqwest::Url;
use stream_download::source::SourceStream;
use tunebirch_audio::player::source::prebuffer::StreamShared;
use tunebirch_core::error::{AppError, describe};
use tunebirch_testkit::http::{TestResponse, TestServer};

use super::{HttpStream, IcyClient, StationUrl, connect, open_failure};

const TOKEN: &str = "s3cr3t";

/// Nothing can listen on port 0, so a connection to it fails without a server to stage.
const NOBODY_LISTENING: &str = "http://127.0.0.1:0";

fn station_at(origin: &str) -> Result<Url, AppError> {
    Url::parse(&format!("{origin}/live.mp3?token={TOKEN}"))
        .map_err(|e| AppError::network("test station URL", e))
}

async fn failure_to_open(origin: &str) -> Result<AppError, AppError> {
    let url = station_at(origin)?;
    let opened = connect(&reqwest::Client::new(), &url, &StreamShared::new()).await;
    opened.err().ok_or_else(|| AppError::validation_msg("the station opened"))
}

#[tokio::test]
async fn a_station_that_fails_to_open_is_reported_without_its_address() -> Result<(), AppError> {
    let refusing = TestServer::start(|_| TestResponse::status(403))?;
    let origins = [("refused", refusing.base_url()), ("unreachable", NOBODY_LISTENING.to_owned())];

    for (what, origin) in origins {
        let logged = describe(&failure_to_open(&origin).await?);

        assert!(!logged.contains(TOKEN), "{what}: {logged}");
    }
    Ok(())
}

/// `HttpStreamError` returns no source, so handed on whole it ends the chain at "error sending
/// request".
#[tokio::test]
async fn an_unreachable_station_is_reported_down_to_the_sockets_own_error() -> Result<(), AppError>
{
    let failure = failure_to_open(NOBODY_LISTENING).await?;

    let mut causes = successors(failure.source(), |&cause| cause.source());

    assert!(causes.any(<dyn Error>::is::<io::Error>), "{}", describe(&failure));
    Ok(())
}

/// stream-download logs this error itself when a mount ends short of its stated length, so nothing
/// of ours gets to take the address out on the way.
#[tokio::test]
async fn a_refused_range_request_is_reported_without_the_stations_address() -> Result<(), AppError>
{
    let server = TestServer::start(|request| match request.header("range") {
        Some(_) => TestResponse::status(403),
        None => TestResponse::ok("audio"),
    })?;
    let url = StationUrl(station_at(&server.base_url())?);
    let mut stream =
        HttpStream::new(IcyClient(reqwest::Client::new()), url).await.map_err(open_failure)?;

    let refused = stream.seek_range(1, None).await;

    let logged = refused.err().map_or_default(|e| e.to_string());
    assert!(logged.contains("403"), "the range request was refused: {logged:?}");
    assert!(!logged.contains(TOKEN), "{logged}");
    Ok(())
}
