//! The product-side ports Herald asks of Cascade: who may do what, whether consent was given, what time it is and what to record.

use herald::{
    Authorizer, Clock, Confirmer, Contract, DispatchError, Observer, Outcome, PortFuture, Request,
};
use std::time::{SystemTime, UNIX_EPOCH};

/// The identity of the local operator: the process's own user, who owns the node. A stdio MCP server and the command line run as this principal, which no network caller can claim because the boundary names network callers itself.
pub const LOCAL_OWNER: &str = "local-owner";

/// Cascade's ports for a process that serves only its own operator.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ports;

impl Authorizer for Ports {
    fn authorize<'a>(&'a self, request: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        let allowed = request.identity == LOCAL_OWNER;
        Box::pin(async move { allowed })
    }
}

impl Confirmer for Ports {
    // The operator's `--yes` arrives as `confirmed`: this process is the trusted local caller.
    fn confirm<'a>(&'a self, request: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        let confirmed = request.confirmed;
        Box::pin(async move { confirmed })
    }
}

impl Clock for Ports {
    fn now(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs())
    }
}

impl Observer for Ports {
    fn finished(&self, _: &Request, _: u64, _: &Result<Outcome, DispatchError>) {}

    fn subscription_opened(&self, _: &Request, _: u64, _: &Result<(), DispatchError>) {}
}
