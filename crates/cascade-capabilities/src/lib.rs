//! Cascade's management capabilities, declared once as Herald contracts.
//!
//! Every surface that reaches the node (the command line, the MCP server, and later the HTTP API and the peer protocol) goes through the registry [`registry`] builds, so a capability has one name, one set of schemas and one handler, whichever surface a caller used.

pub mod adopt;
pub mod node;
pub mod ports;
mod schema;

pub use node::{Liveness, Node};
pub use ports::{Caller, LOCAL_OWNER, Ports};

use herald::{
    CapabilityId, Contract, DispatchError, Dispatcher, Kind, Metadata, Secrets, Support,
    exposure::{Exposure, Surface},
};
use schemars::JsonSchema;
use serde_json::Value;
use std::sync::Arc;

/// The version every capability declared here has.
pub const VERSION: u32 = 1;

/// The id of the capability named `name`.
#[must_use]
pub fn id(name: &str) -> CapabilityId {
    CapabilityId {
        name: name.to_owned(),
        version: VERSION,
    }
}

/// What a capability declares about itself that is not its schemas.
struct Declaration {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    /// The Cascade capability a caller needs, as `authorises` knows it.
    needed: &'static str,
}

/// A read-only capability over input `I` that answers with `O` or fails with [`schema::Failure`].
fn query<I: JsonSchema, O: JsonSchema>(declaration: &Declaration) -> Contract {
    Contract {
        id: id(declaration.name),
        kind: Kind::Query,
        input_schema: schema::of::<I>(),
        output_schema: schema::of::<O>(),
        error_schema: schema::of::<schema::Failure>(),
        event_schema: Value::Bool(true),
        required_capabilities: vec![declaration.needed.to_owned()],
        confirmation_required: false,
        support: Support::Supported,
        metadata: Metadata {
            title: Some(declaration.title.to_owned()),
            description: Some(declaration.description.to_owned()),
            destructive: false,
            idempotent: true,
        },
        resource: None,
        secrets: Secrets::default(),
        content: None,
    }
}

/// Every capability the node offers, with its handler.
///
/// # Errors
///
/// A duplicate name or an invalid schema is a defect in the declarations here, and the registry test builds them all.
pub fn registry(node: &Arc<Node>, ports: &Arc<Ports>) -> Result<Dispatcher, DispatchError> {
    let mut dispatcher =
        Dispatcher::new(ports.clone(), ports.clone(), ports.clone(), ports.clone())
            .with_auditor(ports.clone());
    for (contract, handler) in node::capabilities(node) {
        dispatcher.register(contract, handler)?;
    }
    Ok(dispatcher)
}

/// Where each capability is reachable: the local command line, the TUI, MCP and the API.
#[must_use]
pub fn exposure(dispatcher: &Dispatcher) -> Exposure {
    dispatcher
        .contracts()
        .fold(Exposure::none(), |exposure, contract| {
            [Surface::Cli, Surface::Tui, Surface::Mcp]
                .into_iter()
                .fold(exposure, |exposure, surface| {
                    exposure.allow(surface, contract.id.clone())
                })
        })
}
