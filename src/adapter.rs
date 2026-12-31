//! What this adapter says it is, and the kit that serves its contract.

use std::sync::Arc;

use lemonfiber_adapter_kit::{Kit, Readiness};
use lemonfiber_contract::adapter::{About, Release, Statement};
use lemonfiber_contract::capabilities::network::egress;
use lemonfiber_contract::Spoken;

use crate::gluetun::Gluetun;

/// Where Gluetun's control server answers, by its service id and the port it listens on.
pub const ADDRESS: &str = "http://gluetun:8000";

/// Where Gluetun's health server answers, by its service id and the port the manifest
/// has it listen on beside its control server.
pub const HEALTH: &str = "http://gluetun:9999";

/// Where Gluetun's configuration directory is, in the adapter's container, which the
/// adapter shares and Gluetun reads its control server's roles from.
pub const SHARED: &str = "/gluetun";

/// The part of `upstream.json` holding the key Gluetun's control server answers to.
pub const API_KEY: &str = "api_key";

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "Gluetun";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// The minor of `network.egress-guard` this adapter knows every operation and field up to.
const EGRESS_GUARD_MINOR: u32 = 0;

/// Each contract this adapter speaks, offering every operation of it.
const SPEAKS: &[Spoken] = &[egress::speaking(EGRESS_GUARD_MINOR)];

/// What this adapter states of itself: what it speaks and offers, and the release it supports.
fn statement() -> Statement {
    Statement {
        speaks: SPEAKS,
        upstream: UPSTREAM,
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// What this adapter says it is.
#[must_use]
pub fn about() -> About {
    statement().about()
}

/// The contract, served from `gluetun` under `key`, ready while its control server
/// answers.
#[must_use]
pub fn kit(key: String, gluetun: Arc<Gluetun>) -> Kit {
    let asked = Arc::clone(&gluetun);
    let ready: Readiness = Arc::new(move || {
        let asked = Arc::clone(&asked);
        Box::pin(async move { asked.answers().await })
    });
    Kit::new(key, statement())
        .ready_when(ready)
        .serving(egress::served(gluetun))
}

#[cfg(test)]
mod tests;
