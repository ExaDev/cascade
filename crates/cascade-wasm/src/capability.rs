//! The worker's capabilities.
//!
//! The daemon, the command line and a peer reach the node through one registry of capabilities, each declared once with its input, output and error schemas. The in-browser node answers the same capabilities through a [`Dispatcher`] built from those same contracts (`cascade-contracts` embeds them from the registry), so the page validates and calls a capability the same way whether a daemon or the worker serves it, and a change to a contract reaches both in one build.
//!
//! The worker serves the capabilities its own state can answer: what the browser's storage holds (backends, folders, pins, policies, peers). A capability whose handler needs the node's files, a database or a process has no handler here and is not registered, so the worker never offers what it cannot do.
//!
//! The page is the node's only user, so every request is the local owner's and the authoriser admits it, as it does for the command line. A request that needs consent carries `confirmed` from the page's own prompt.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use cascade_contracts::Contracts;
use cascade_engine::portable::wasm::WasmStateStorage;
use herald::wire::{ErrorCode, WireError};
use herald::{
    Authorizer, CapabilityId, Clock, Confirmer, Contract, DispatchError, Dispatcher, Handler,
    Observer, Outcome, PortFuture, Request, cancellation,
};
use serde_json::{Value, json};

/// Who a worker request is acting as: the page's own user, the node's owner.
const OWNER: &str = "local-owner";

/// How many entries a page of a folder holds when the caller names no limit, and the most it may name.
const DEFAULT_PAGE: usize = 50;
const MAX_PAGE: usize = 200;

/// The worker's ports: the page's user may do anything, and says so when asked to confirm.
struct Ports;

impl Authorizer for Ports {
    fn authorize<'a>(&'a self, _: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        Box::pin(async { true })
    }
}

impl Confirmer for Ports {
    fn confirm<'a>(&'a self, request: &'a Request, _: &'a Contract) -> PortFuture<'a, bool> {
        let confirmed = request.confirmed;
        Box::pin(async move { confirmed })
    }
}

impl Clock for Ports {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "milliseconds since the epoch are positive and far below the range of u64"
    )]
    fn now(&self) -> u64 {
        #[cfg(target_arch = "wasm32")]
        {
            (js_sys::Date::now().max(0.0) / 1000.0) as u64
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs())
        }
    }
}

impl Observer for Ports {
    fn finished(&self, _: &Request, _: u64, _: &Result<Outcome, DispatchError>) {}

    fn subscription_opened(&self, _: &Request, _: u64, _: &Result<(), DispatchError>) {}
}

/// A capability that failed, as the contract's error schema has it.
struct Failure {
    code: &'static str,
    message: String,
}

impl Failure {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// A handler that answers from the browser's storage without waiting for anything.
struct Answer<F>(F);

impl<F> Handler for Answer<F>
where
    F: Fn(&Value) -> Result<Value, Failure> + Send + Sync,
{
    fn invoke<'a>(
        &'a self,
        request: &'a Request,
        _: herald::Cancellation,
    ) -> PortFuture<'a, Outcome> {
        let outcome = match (self.0)(&request.input) {
            Ok(value) => Outcome::Success(value),
            Err(failure) => {
                Outcome::Error(json!({"code": failure.code, "message": failure.message}))
            }
        };
        Box::pin(async move { outcome })
    }
}

fn field<'a>(input: &'a Value, name: &str) -> Result<&'a str, Failure> {
    input
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::new("invalid_input", format!("{name} is required")))
}

fn rfc3339(time: chrono::DateTime<chrono::Utc>) -> String {
    time.to_rfc3339()
}

fn pin_list(storage: &WasmStateStorage) -> Value {
    let pins: Vec<Value> = storage
        .list_pin_rules_sync()
        .iter()
        .map(|rule| json!({"path_glob": rule.path_glob, "recursive": rule.recursive}))
        .collect();
    json!({"pins": pins})
}

fn policy_json(record: &cascade_engine::db::LifecyclePolicyRecord) -> Value {
    json!({
        "id": record.id,
        "path_glob": record.path_glob,
        "max_age_secs": record.max_age,
        "max_file_size": record.max_file_size,
        "priority": record.priority,
    })
}

fn children(storage: &WasmStateStorage, input: &Value) -> Result<Value, Failure> {
    let folder = field(input, "folder")?;
    let path = input
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let limit = input
        .get("limit")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_PAGE, |limit| {
            usize::try_from(limit).map_or(MAX_PAGE, |limit| limit.min(MAX_PAGE))
        });
    let start = match input.get("cursor").and_then(Value::as_str) {
        None => 0,
        Some(cursor) => cursor
            .parse::<usize>()
            .map_err(|_| Failure::new("bad_cursor", "the cursor is not one this node issued"))?,
    };
    let mut listed = storage.list_children_sync(folder);
    listed.sort_by(|a, b| a.name.cmp(&b.name));
    let page: Vec<Value> = listed
        .iter()
        .skip(start)
        .take(limit)
        .map(|entry| {
            json!({
                "id": entry.id.0,
                "name": entry.name,
                "path": entry.path,
                "kind": if entry.is_dir { "dir" } else { "file" },
                "size": entry.size,
                "mtime": entry.mod_time.map(rfc3339),
                "etag": entry.hash,
            })
        })
        .collect();
    let next = start.saturating_add(limit);
    Ok(json!({
        "folder": folder,
        "path": path,
        "entries": page,
        "next_cursor": (next < listed.len()).then(|| next.to_string()),
    }))
}

/// The handlers the worker has, by capability name.
fn handlers(storage: &Arc<WasmStateStorage>) -> Vec<(&'static str, Arc<dyn Handler>)> {
    let list = Arc::clone(storage);
    let backends = Arc::clone(storage);
    let folder = Arc::clone(storage);
    let pins = Arc::clone(storage);
    let pin_add = Arc::clone(storage);
    let pin_remove = Arc::clone(storage);
    let policies = Arc::clone(storage);
    let policy_set = Arc::clone(storage);
    let policy_remove = Arc::clone(storage);
    let remove = Arc::clone(storage);
    let table: Vec<(&'static str, Arc<dyn Handler>)> = vec![
        (
            "backend.list",
            Arc::new(Answer(move |_: &Value| {
                let listed: Vec<Value> = backends
                    .list_backends_sync()
                    .iter()
                    .map(|record| {
                        json!({
                            "id": record.id,
                            "backend_type": record.backend_type,
                            "display_name": record.display_name,
                            "mount_path": null,
                            "cursor": null,
                            "folder_id": null,
                        })
                    })
                    .collect();
                Ok(json!({"backends": listed}))
            })),
        ),
        (
            "folder.children",
            Arc::new(Answer(move |input: &Value| children(&folder, input))),
        ),
        (
            "pin.list",
            Arc::new(Answer(move |_: &Value| Ok(pin_list(&pins)))),
        ),
        (
            "pin.add",
            Arc::new(Answer(move |input: &Value| {
                let glob = field(input, "path_glob")?;
                let recursive = input
                    .get("recursive")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let held = pin_add
                    .list_pin_rules_sync()
                    .iter()
                    .any(|rule| rule.path_glob == glob && rule.recursive == recursive);
                if !held {
                    pin_add.add_pin_rule_sync(glob, recursive, None);
                }
                Ok(json!({"path_glob": glob, "changed": !held}))
            })),
        ),
        (
            "pin.remove",
            Arc::new(Answer(move |input: &Value| {
                let glob = field(input, "path_glob")?;
                let ids: Vec<i64> = pin_remove
                    .list_pin_rules_sync()
                    .iter()
                    .filter(|rule| rule.path_glob == glob)
                    .map(|rule| rule.id)
                    .collect();
                // Every rule for the glob goes, so this does not stop at the first.
                let changed = ids
                    .iter()
                    .filter(|id| pin_remove.remove_pin_rule_sync(**id))
                    .count()
                    > 0;
                Ok(json!({"path_glob": glob, "changed": changed}))
            })),
        ),
        (
            "policy.list",
            Arc::new(Answer(move |_: &Value| {
                let mut records = policies.list_lifecycle_policies_sync();
                records.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
                let listed: Vec<Value> = records.iter().map(policy_json).collect();
                Ok(json!({"policies": listed}))
            })),
        ),
        (
            "policy.set",
            Arc::new(Answer(move |input: &Value| {
                let glob = field(input, "path_glob")?;
                let max_age = input.get("max_age_secs").and_then(Value::as_i64);
                let max_size = input.get("max_file_size").and_then(Value::as_i64);
                let priority = input
                    .get("priority")
                    .and_then(Value::as_i64)
                    .and_then(|priority| i32::try_from(priority).ok())
                    .unwrap_or(0);
                policy_set.add_lifecycle_policy_sync(glob, max_age, max_size, priority, None);
                let added = policy_set
                    .list_lifecycle_policies_sync()
                    .into_iter()
                    .max_by_key(|record| record.id)
                    .ok_or_else(|| Failure::new("store", "the policy was not stored"))?;
                Ok(policy_json(&added))
            })),
        ),
        (
            "policy.remove",
            Arc::new(Answer(move |input: &Value| {
                let id = input
                    .get("id")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| Failure::new("invalid_input", "id is required"))?;
                Ok(json!({"removed": policy_remove.remove_lifecycle_policy_sync(id)}))
            })),
        ),
        (
            "peer.list",
            Arc::new(Answer(move |_: &Value| {
                let peers: Vec<Value> = list
                    .list_peers_sync()
                    .iter()
                    .map(|peer| {
                        json!({
                            "device_id": peer.device_id,
                            "name": peer.name,
                            "last_seen": peer.last_seen.map(rfc3339),
                            "online": peer.online,
                            "data_verb_grants": [],
                            "explicit_control": [],
                        })
                    })
                    .collect();
                Ok(json!({"peers": peers}))
            })),
        ),
        (
            "file.remove",
            Arc::new(Answer(move |input: &Value| {
                let folder = field(input, "folder")?;
                let path = field(input, "path")?;
                let scoped = format!("{folder}/{path}");
                if remove.remove_file_sync(&scoped) {
                    Ok(json!({"folder": folder, "path": path}))
                } else {
                    Err(Failure::new(
                        "not_found",
                        format!("{path} is not in {folder}"),
                    ))
                }
            })),
        ),
    ];
    table
}

/// A dispatcher over the contracts the worker has handlers for, answering from `storage`.
///
/// # Errors
///
/// A message naming a handler whose contract the registry does not declare, or a contract the dispatcher refuses. Either is a defect in this module or in the registry, and the tests build the dispatcher.
pub fn dispatcher(storage: &Arc<WasmStateStorage>) -> Result<Dispatcher, String> {
    let ports = Arc::new(Ports);
    let mut dispatcher = Dispatcher::new(ports.clone(), ports.clone(), ports.clone(), ports);
    let contracts = Contracts::embedded();
    for (name, handler) in handlers(storage) {
        let contract = contracts
            .named(name)
            .ok_or_else(|| format!("the registry declares no capability {name}"))?;
        dispatcher
            .register(contract.clone(), handler)
            .map_err(|error| format!("{name}: {error}"))?;
    }
    Ok(dispatcher)
}

/// Polls `future` once. Every handler here answers from memory without waiting, so a future that is not ready is a defect, reported by `None`.
fn ready<F: Future>(future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

/// The HTTP status of a typed error, as the daemon's boundary gives it.
const fn status_for(code: ErrorCode) -> u16 {
    match code {
        ErrorCode::NotFound => 404,
        ErrorCode::Denied | ErrorCode::ForbiddenOrigin => 403,
        ErrorCode::Unauthenticated => 401,
        ErrorCode::Unsupported => 501,
        ErrorCode::ConfirmationRequired => 428,
        ErrorCode::InvalidInput => 422,
        ErrorCode::KeyConflict | ErrorCode::InProgress => 409,
        ErrorCode::BadRequest => 400,
        _ => 503,
    }
}

/// Runs the capability `name` at `version` for a body of the daemon's form, `{"input": ..., "confirmed"?: ...}`, and answers with the status and body the daemon's call route gives: the outcome, flagged `failed` or `uncertain` as the daemon flags it, or a typed error.
#[must_use]
pub fn call(dispatcher: &Dispatcher, name: &str, version: u32, body: &Value) -> (u16, Value) {
    let request = Request {
        capability: CapabilityId {
            name: name.to_owned(),
            version,
        },
        identity: OWNER.to_owned(),
        input: body.get("input").cloned().unwrap_or_else(|| json!({})),
        confirmed: body
            .get("confirmed")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        confirmation: None,
        context: None,
        resource: herald::Resource::Unscoped,
    };
    match ready(dispatcher.dispatch(request, cancellation().1)) {
        Some(Ok(outcome)) => {
            let failed = matches!(outcome, Outcome::Error(_));
            let uncertain = matches!(outcome, Outcome::Unknown(_));
            let mut result = json!({"outcome": outcome});
            if let Some(fields) = result.as_object_mut() {
                if failed {
                    fields.insert("failed".to_owned(), Value::Bool(true));
                }
                if uncertain {
                    fields.insert("uncertain".to_owned(), Value::Bool(true));
                }
            }
            (200, result)
        }
        Some(Err(error)) => {
            let wire = WireError::from(&error);
            (status_for(wire.code), json!({"error": wire}))
        }
        None => {
            let wire = WireError::new(
                ErrorCode::ContractViolation,
                "the worker's handler did not answer at once",
            );
            (502, json!({"error": wire}))
        }
    }
}

#[cfg(test)]
#[path = "capability_tests.rs"]
mod tests;
