//! The capability contracts of a Cascade node, for every place that is not the node.
//!
//! The registry in `cascade-capabilities` declares each capability once, with its input, output and error schemas. A browser cannot link that crate (it is built on the node's files and database), but it must validate against exactly what the daemon registers. The build script of this crate builds the registry on the host and embeds its contracts, so the PWA's core and the in-browser worker read the same declaration the daemon serves, and a change to a capability changes them in the same build.

#![forbid(unsafe_code)]

pub mod typescript;

use herald::Contract;
use serde::Deserialize;
use std::collections::BTreeSet;

/// The contracts as the build script wrote them.
const PUBLISHED: &str = include_str!(concat!(env!("OUT_DIR"), "/contracts.json"));

/// What the build script embedded.
#[derive(Debug, Deserialize)]
struct Published {
    contracts: Vec<Contract>,
    network: BTreeSet<String>,
}

/// Every capability the node declares, and which of them a network caller is offered.
#[derive(Debug, Clone)]
pub struct Contracts {
    all: Vec<Contract>,
    network: BTreeSet<String>,
}

impl Contracts {
    /// The contracts of this build.
    ///
    /// # Panics
    ///
    /// When the embedded declaration cannot be read, which the build script's own output never is.
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn embedded() -> Self {
        let published: Published = serde_json::from_str(PUBLISHED)
            .expect("the build script wrote the contracts as this crate reads them");
        Self {
            all: published.contracts,
            network: published.network,
        }
    }

    /// Every contract, by name.
    pub fn all(&self) -> impl Iterator<Item = &Contract> {
        self.all.iter()
    }

    /// The contracts a network caller (the HTTP API, a browser) is offered, by name.
    pub fn network(&self) -> impl Iterator<Item = &Contract> {
        self.all
            .iter()
            .filter(|contract| self.network.contains(&contract.id.name))
    }

    /// The contract named `name`, at any version this build declares.
    #[must_use]
    pub fn named(&self, name: &str) -> Option<&Contract> {
        self.all.iter().find(|contract| contract.id.name == name)
    }

    /// The embedded declaration as JSON, for a tool that generates code from it.
    ///
    /// # Panics
    ///
    /// Never in practice: the contracts serialise as they were read.
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(&serde_json::json!({
            "contracts": self.all,
            "network": self.network,
        }))
        .expect("contracts serialise")
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
