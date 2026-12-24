//! The shared client as a user's switch hands it out.

use std::marker::PhantomData;
use std::sync::OnceLock;

use tunebirch_core::utils::online_switch::OnlineSwitch;

use super::build_http_client;

/// The shared client, handed out by switch `S` while it's on. A fetch names the switch it sits
/// behind, so a client another switch let through doesn't fit it.
///
/// One already handed out still works once the switch goes off, so a caller asks for one per request
/// or batch rather than keeping it.
#[derive(Clone)]
pub struct SwitchedClient<S> {
    client: reqwest::Client,
    switch: PhantomData<S>,
}

impl<S> SwitchedClient<S> {
    /// `None` with the switch off, which leaves `shared` unbuilt.
    pub fn when_on(switch: &OnlineSwitch<S>, shared: &OnceLock<reqwest::Client>) -> Option<Self> {
        switch.flag().get().then(|| Self {
            client: shared.get_or_init(build_http_client).clone(),
            switch: PhantomData,
        })
    }

    /// For the request itself.
    pub fn raw(&self) -> &reqwest::Client {
        &self.client
    }
}

/// A client from a switch that is on, for this crate's suites.
#[cfg(test)]
pub(crate) fn switched_on<S>() -> SwitchedClient<S> {
    #[expect(clippy::disallowed_methods, reason = "a test has no setting to take one from")]
    let Some(client) = SwitchedClient::when_on(&OnlineSwitch::new(true), &OnceLock::new()) else {
        unreachable!("the switch was built on")
    };
    client
}
