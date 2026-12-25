//! Cascade's management capabilities, declared once as Herald contracts.
//!
//! Every surface that reaches the node (the command line, the MCP server, and later the HTTP API and the peer protocol) goes through the registry [`registry`] builds, so a capability has one name, one set of schemas and one handler, whichever surface a caller used.

#![forbid(unsafe_code)]

pub mod adopt;
pub mod authority;
pub mod cache;
pub mod config;
pub mod content;
pub mod daemon;
pub mod exec;
pub mod files;
pub mod folders;
pub mod grants;
pub mod membership;
pub mod node;
pub mod peer;
pub mod peers;
pub mod policy;
pub mod ports;
pub mod push;
pub mod replicas;
mod schema;
pub mod served;
pub mod session;
pub mod shares;
pub mod store;
pub mod tokens;
pub mod watch;

pub use node::{EngineSource, Liveness, Node, OwnerIdentity};
pub use ports::{Caller, LOCAL_OWNER, Ports, Withdrawal};

use herald::{
    Cancellation, CapabilityId, Contract, DispatchError, Dispatcher, Handler, Kind, Metadata,
    Outcome, PortFuture, Request, Secrets, Support,
    exposure::{Exposure, Surface},
};
use schemars::JsonSchema;
use serde_json::Value;
use std::{future::Future, sync::Arc};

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
pub(crate) struct Declaration {
    pub(crate) name: &'static str,
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    /// The Cascade capability a caller needs, as `authorises` knows it.
    pub(crate) needed: &'static str,
}

/// What a client may rely on about a capability beyond its schemas.
#[derive(Clone, Copy)]
pub(crate) struct Flags {
    /// It can destroy data or change it in a way that cannot be undone, so a client may ask before calling it.
    pub(crate) destructive: bool,
    /// Calling it again with the same input has no further effect.
    pub(crate) idempotent: bool,
    /// The product asks for consent first, whatever the surface.
    pub(crate) confirm: bool,
}

impl Flags {
    pub(crate) const READ: Self = Self {
        destructive: false,
        idempotent: true,
        confirm: false,
    };
    pub(crate) const IDEMPOTENT: Self = Self::READ;
    pub(crate) const DESTRUCTIVE: Self = Self {
        destructive: true,
        idempotent: false,
        confirm: false,
    };
}

pub(crate) fn contract<I: JsonSchema, O: JsonSchema>(
    kind: Kind,
    declaration: &Declaration,
    flags: Flags,
) -> Contract {
    Contract {
        id: id(declaration.name),
        kind,
        input_schema: schema::of::<I>(),
        output_schema: schema::of::<O>(),
        error_schema: schema::of::<schema::Failure>(),
        event_schema: Value::Bool(true),
        required_capabilities: vec![declaration.needed.to_owned()],
        confirmation_required: flags.confirm,
        support: Support::Supported,
        metadata: Metadata {
            title: Some(declaration.title.to_owned()),
            description: Some(declaration.description.to_owned()),
            destructive: flags.destructive,
            idempotent: flags.idempotent,
        },
        resource: None,
        secrets: Secrets::default(),
        content: None,
    }
}

/// A read-only capability over input `I` that answers with `O` or fails with [`schema::Failure`].
pub(crate) fn query<I: JsonSchema, O: JsonSchema>(declaration: &Declaration) -> Contract {
    contract::<I, O>(Kind::Query, declaration, Flags::READ)
}

/// Runs `run` for a request: the input is the request's JSON, the node is the one the registry serves, and a failure is the capability's error outcome.
struct Act<F> {
    node: Arc<Node>,
    run: F,
}

impl<F, Fut> Handler for Act<F>
where
    F: Fn(Arc<Node>, Value) -> Fut + Send + Sync,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    fn invoke<'a>(&'a self, request: &'a Request, _: Cancellation) -> PortFuture<'a, Outcome> {
        let running = (self.run)(Arc::clone(&self.node), request.input.clone());
        Box::pin(async move {
            match running.await {
                Ok(value) => Outcome::Success(value),
                Err(failure) => Outcome::Error(serde_json::to_value(&failure).unwrap_or_default()),
            }
        })
    }
}

/// Who is acting, as the authoriser admitted them: a verified caller, or the local operator when none was attached.
#[derive(Clone, Debug)]
pub(crate) struct Acting {
    pub(crate) caller: Option<Caller>,
}

impl Acting {
    /// The authority of the node itself: the local operator, or an owner session.
    pub(crate) fn is_node(&self) -> bool {
        self.caller.as_ref().is_none_or(|caller| caller.owner)
    }
}

/// Like [`Act`], for a handler whose effect depends on who is acting.
struct ActAs<F> {
    node: Arc<Node>,
    run: F,
}

impl<F, Fut> Handler for ActAs<F>
where
    F: Fn(Arc<Node>, Value, Acting) -> Fut + Send + Sync,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    fn invoke<'a>(&'a self, request: &'a Request, _: Cancellation) -> PortFuture<'a, Outcome> {
        let acting = Acting {
            caller: request
                .context
                .as_ref()
                .and_then(|context| context.get::<Caller>())
                .cloned(),
        };
        let running = (self.run)(Arc::clone(&self.node), request.input.clone(), acting);
        Box::pin(async move {
            match running.await {
                Ok(value) => Outcome::Success(value),
                Err(failure) => Outcome::Error(serde_json::to_value(&failure).unwrap_or_default()),
            }
        })
    }
}

/// An operation whose effect depends on who is acting, such as conferring authority, which is bounded by the authority the actor holds.
pub(crate) fn operation_as<I, O, F, Fut>(
    node: &Arc<Node>,
    declaration: &Declaration,
    flags: Flags,
    run: F,
) -> (Contract, Arc<dyn Handler>)
where
    I: JsonSchema,
    O: JsonSchema,
    F: Fn(Arc<Node>, Value, Acting) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    let handler: Arc<dyn Handler> = Arc::new(ActAs {
        node: Arc::clone(node),
        run,
    });
    (
        contract::<I, O>(Kind::Operation, declaration, flags),
        handler,
    )
}

/// An operation: it changes state, so it is recorded and replayed by its idempotency key wherever a durable runtime serves it.
pub(crate) fn operation<I, O, F, Fut>(
    node: &Arc<Node>,
    declaration: &Declaration,
    flags: Flags,
    run: F,
) -> (Contract, Arc<dyn Handler>)
where
    I: JsonSchema,
    O: JsonSchema,
    F: Fn(Arc<Node>, Value) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    let handler: Arc<dyn Handler> = Arc::new(Act {
        node: Arc::clone(node),
        run,
    });
    (
        contract::<I, O>(Kind::Operation, declaration, flags),
        handler,
    )
}

/// A read that is asynchronous, for state that is read through the engine's async interfaces.
pub(crate) fn act_query<I, O, F, Fut>(
    node: &Arc<Node>,
    declaration: &Declaration,
    run: F,
) -> (Contract, Arc<dyn Handler>)
where
    I: JsonSchema,
    O: JsonSchema,
    F: Fn(Arc<Node>, Value) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    let handler: Arc<dyn Handler> = Arc::new(Act {
        node: Arc::clone(node),
        run,
    });
    (
        contract::<I, O>(Kind::Query, declaration, Flags::READ),
        handler,
    )
}

/// A read whose answer depends on who is asking, such as a caller describing its own authority.
pub(crate) fn query_as<I, O, F, Fut>(
    node: &Arc<Node>,
    declaration: &Declaration,
    run: F,
) -> (Contract, Arc<dyn Handler>)
where
    I: JsonSchema,
    O: JsonSchema,
    F: Fn(Arc<Node>, Value, Acting) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, schema::Failure>> + Send + 'static,
{
    let handler: Arc<dyn Handler> = Arc::new(ActAs {
        node: Arc::clone(node),
        run,
    });
    (
        contract::<I, O>(Kind::Query, declaration, Flags::READ),
        handler,
    )
}

/// A subscription: it reports `E` whenever what it watches changes, until the caller stops listening.
pub(crate) fn subscription<I: JsonSchema, E: JsonSchema>(declaration: &Declaration) -> Contract {
    let mut contract = contract::<I, schema::Nothing>(Kind::Subscription, declaration, Flags::READ);
    contract.event_schema = schema::of::<E>();
    contract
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
    for (contract, handler) in node::capabilities(node)
        .into_iter()
        .chain(adopt::capabilities(node))
        .chain(cache::capabilities(node))
        .chain(authority::capabilities(node))
        .chain(peers::capabilities(node))
        .chain(policy::capabilities(node))
        .chain(push::capabilities(node))
        .chain(session::capabilities(node))
        .chain(config::capabilities(node))
        .chain(daemon::capabilities(node))
        .chain(files::capabilities(node))
        .chain(folders::capabilities(node))
        .chain(grants::capabilities(node))
        .chain(membership::capabilities(node))
        .chain(replicas::capabilities(node))
        .chain(shares::capabilities(node))
        .chain(store::capabilities(node))
        .chain(tokens::capabilities(node))
    {
        dispatcher.register(contract, handler)?;
    }
    for (contract, handler) in content::capabilities(node) {
        dispatcher.register_content(contract, handler)?;
    }
    for (contract, handler) in exec::capabilities(node) {
        dispatcher.register_stream(contract, handler)?;
    }
    for (contract, handler) in watch::capabilities(node) {
        dispatcher.register_subscription(contract, handler)?;
    }
    Ok(dispatcher)
}

/// Capabilities that read or act on this host's own files and so are never offered to a network caller: planning or running an adoption reads a directory of the machine the daemon runs on, and a run sends it to an address the caller names, and a replica names one to keep in sync with the shared tree. What this machine stores for peers and publishes is its operator's to say, for the same reason: it is this host's disk.
const LOCAL_ONLY: &[&str] = &[
    "adopt.plan",
    "adopt.run",
    "config.show",
    "config.validate",
    "node.identity",
    "replica.add",
    "replica.remove",
    "replica.list",
    "replica.status",
    "store.offer",
    "store.withdraw",
    "store.status",
    "store.evict",
    "store.publish",
    "store.unpublish",
];

/// Capabilities that only another device uses, over its proven connection: it stores content here and reads it back, and what it may reach is what this node's operator offered it and what other owners shared with it. No person or agent calls them by hand.
const PEER_ONLY: &[&str] = &[
    "store.begin",
    "store.put",
    "store.read",
    "store.held",
    "store.share",
    "store.unshare",
    "store.remove",
];

/// Capabilities that act on the engine a daemon is running, so there is nothing for them to act on from the command line or a local MCP server, which open the node's files without a daemon.
const DAEMON_ONLY: &[&str] = &[
    "daemon.stop",
    "daemon.restart",
    "backend.add",
    "backend.remove",
];

/// Who is on the other end of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// The operator at this machine: the command line, the terminal interface and an MCP server over stdio.
    Local,
    /// Another device or a browser, over the HTTP API, a network MCP server or the node protocol. Capabilities that act on this host's own files are left out.
    Network,
}

/// Where each capability is reachable for `reach`. The authoriser still decides who may use what a surface offers.
#[must_use]
pub fn exposure(dispatcher: &Dispatcher, reach: Reach) -> Exposure {
    let surfaces: &[Surface] = match reach {
        Reach::Local => &[Surface::Cli, Surface::Tui, Surface::Mcp],
        Reach::Network => &[Surface::Api, Surface::Mcp, Surface::Peer],
    };
    dispatcher
        .contracts()
        .filter(|contract| {
            let name = contract.id.name.as_str();
            match reach {
                Reach::Local => !DAEMON_ONLY.contains(&name) && !PEER_ONLY.contains(&name),
                Reach::Network => !LOCAL_ONLY.contains(&name),
            }
        })
        .fold(Exposure::none(), |exposure, contract| {
            let peer_only = PEER_ONLY.contains(&contract.id.name.as_str());
            surfaces
                .iter()
                .filter(|surface| !peer_only || **surface == Surface::Peer)
                .fold(exposure, |exposure, surface| {
                    exposure.allow(*surface, contract.id.clone())
                })
        })
}
