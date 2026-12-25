//! The commands the capability registry derives, and the servers that run it.
//!
//! `cascade status`, `cascade backend-list` and `cascade pin-list` are not defined here by hand: they are the capabilities `node.status`, `backend.list` and `pin.list`, named as the command line has always called them. Their options, help and output come from the contracts, so the command line cannot disagree with the MCP server about what they accept or return.

use super::{CliContext, daemon_lock};
use anyhow::{Result, anyhow};
use cascade_capabilities::{
    EngineSource, Node, OwnerIdentity, Ports, Reach, authority, cache, config, exposure, files,
    folders, grants, id, membership, node, peers, policy, push, registry, replicas, session,
    shares, store, tokens,
};
use herald::{Dispatcher, Outcome, cancellation};
use herald_cli::{Derived, Invocation, Naming, Overrides, derive, invoke};
use std::{path::PathBuf, sync::Arc};

/// The names the command line has always used, for the capabilities that replace those commands.
fn overrides() -> Overrides {
    Overrides::new()
        .name(id("node.status"), Naming::new(["status"]))
        .name(id("backend.list"), Naming::new(["backend-list"]))
        .name(id("pin.list"), Naming::new(["pin-list"]))
        .name(
            id("adopt.plan"),
            Naming::new(["adopt", "plan"]).positional("dir"),
        )
        .name(
            id("adopt.run"),
            Naming::new(["adopt", "run"]).positional("dir"),
        )
        .name(id("audit.list"), Naming::new(["grant", "audit"]))
        .name(
            id("grant.add"),
            Naming::new(["grant", "add"])
                .positional("grantee")
                .option("capabilities", "cap")
                .delimited("capabilities", ','),
        )
        .name(
            id("grant.revoke"),
            Naming::new(["grant", "revoke"]).positional("id"),
        )
        .name(
            id("share.add"),
            Naming::new(["share", "add"])
                .positional("peer")
                .positional("folder"),
        )
        .name(
            id("share.revoke"),
            Naming::new(["share", "revoke"])
                .positional("peer")
                .positional("folder"),
        )
        .name(
            id("share.restrict"),
            Naming::new(["share", "restrict"]).positional("peer"),
        )
        .name(
            id("share.unrestrict"),
            Naming::new(["share", "unrestrict"]).positional("peer"),
        )
        .name(
            id("membership.import"),
            Naming::new(["membership", "import"])
                .positional("group")
                .delimited("records", ',')
                .delimited("signer_records", ',')
                .delimited("revocations", ','),
        )
        .name(
            id("membership.unlink"),
            Naming::new(["membership", "unlink"]).positional("peer"),
        )
        .name(
            id("token.issue"),
            Naming::new(["token", "issue"])
                .positional("bearer")
                .option("capability", "cap"),
        )
        .name(
            id("token.revoke"),
            Naming::new(["token", "revoke"]).positional("token_id"),
        )
        .name(
            id("replica.add"),
            Naming::new(["replica", "add"])
                .positional("path")
                .delimited("exclude", ','),
        )
        .name(
            id("replica.remove"),
            Naming::new(["replica", "remove"]).positional("name"),
        )
        .name(
            id("replica.status"),
            Naming::new(["replica", "status"]).positional("name"),
        )
        .name(
            id("config.show"),
            Naming::new(["config-show"]).positional("path"),
        )
        .name(id("config.validate"), Naming::new(["config-validate"]))
        .name(id("node.identity"), Naming::new(["node-identity"]))
        .name(id("pin.add"), Naming::new(["pin"]).positional("path_glob"))
        .name(
            id("pin.remove"),
            Naming::new(["unpin"]).positional("path_glob"),
        )
        .name(id("cache.stats"), Naming::new(["cache", "status"]))
        .name(
            id("cache.warm"),
            Naming::new(["cache", "warm"]).positional("path_glob"),
        )
        .name(
            id("cache.clear"),
            Naming::new(["cache", "clear"]).positional("path"),
        )
        .name(
            id("folder.children"),
            Naming::new(["folder", "children"])
                .positional("folder")
                .positional("path"),
        )
        .name(
            id("folder.entry"),
            Naming::new(["folder", "entry"])
                .positional("folder")
                .positional("path"),
        )
        .name(
            id("folder.search"),
            Naming::new(["folder", "search"])
                .positional("folder")
                .positional("query"),
        )
        .name(
            id("folder.holdings"),
            Naming::new(["folder", "holdings"])
                .positional("folder")
                .positional("path"),
        )
        .name(
            id("folder.replication"),
            Naming::new(["folder", "replication"]).positional("folder"),
        )
        .name(
            id("file.mkdir"),
            Naming::new(["folder", "mkdir"])
                .positional("folder")
                .positional("path"),
        )
        .name(
            id("file.move"),
            Naming::new(["folder", "move"])
                .positional("folder")
                .positional("from")
                .positional("to"),
        )
        .name(
            id("file.remove"),
            Naming::new(["folder", "remove"])
                .positional("folder")
                .positional("path"),
        )
        .name(
            id("store.offer"),
            Naming::new(["store", "offer"])
                .positional("peer")
                .positional("cap"),
        )
        .name(
            id("store.withdraw"),
            Naming::new(["store", "withdraw"]).positional("peer"),
        )
        .name(
            id("store.evict"),
            Naming::new(["store", "evict"])
                .positional("owner")
                .positional("content"),
        )
        .name(
            id("store.publish"),
            Naming::new(["store", "publish"]).positional("path"),
        )
        .name(
            id("store.unpublish"),
            Naming::new(["store", "unpublish"]).positional("content"),
        )
        .group(["folder"], "Read and change what a folder holds")
        .group(["cache"], "Cache management commands")
        .group(["policy"], "Lifecycle policy management")
        .group(["config"], "Merge configuration into a folder")
        .group(["peer"], "The peers this node knows")
        .group(["session"], "The calling session")
        .human(id("node.status"), node::status_text)
        .human(id("backend.list"), node::backends_text)
        .human(id("pin.list"), node::pins_text)
        .human(id("policy.list"), policy::policies_text)
        .human(id("peer.list"), peers::peers_text)
        .human(id("config.push"), push::pushed_text)
        .human(id("policy.set"), policy::set_text)
        .human(id("policy.remove"), policy::removed_text)
        .human(id("grant.list"), authority::grants_text)
        .human(id("audit.list"), authority::audit_text)
        .human(id("grant.add"), grants::conferred_text)
        .human(id("grant.revoke"), grants::revoked_text)
        .human(id("config.show"), config::show_text)
        .human(id("config.validate"), config::validate_text)
        .human(id("node.identity"), session::identity_text)
        .human(id("replica.add"), replicas::added_text)
        .human(id("replica.remove"), replicas::removed_text)
        .human(id("replica.list"), replicas::list_text)
        .human(id("replica.status"), replicas::status_text)
        .human(id("membership.import"), membership::imported_text)
        .human(id("membership.link"), membership::linked_text)
        .human(id("membership.unlink"), membership::unlinked_text)
        .human(id("membership.list"), membership::list_text)
        .human(id("share.add"), shares::shared_text)
        .human(id("share.revoke"), shares::revoked_text)
        .human(id("share.restrict"), shares::restricted_text)
        .human(id("share.unrestrict"), shares::restricted_text)
        .human(id("share.list"), shares::list_text)
        .human(id("store.offer"), store::offered_text)
        .human(id("store.withdraw"), store::withdrawn_text)
        .human(id("store.status"), store::status_text)
        .human(id("store.evict"), store::removed_text)
        .human(id("store.publish"), store::published_text)
        .human(id("store.unpublish"), store::removed_text)
        .human(id("token.issue"), tokens::issued_text)
        .human(id("token.revoke"), tokens::revoked_text)
        .human(id("token.list"), authority::tokens_text)
        .human(id("pin.add"), cache::pinned_text)
        .human(id("pin.remove"), cache::unpinned_text)
        .human(id("cache.stats"), cache::usage_text)
        .human(id("cache.evict"), cache::evicted_text)
        .human(id("cache.warm"), cache::warmed_text)
        .human(id("cache.clear"), cache::cleared_text)
        .human(id("folder.children"), folders::children_text)
        .human(id("file.mkdir"), files::made_text)
        .human(id("file.move"), files::moved_text)
        .human(id("file.remove"), files::removed_text)
        .human(id("adopt.plan"), cascade_capabilities::adopt::human)
        .human(id("adopt.run"), cascade_capabilities::adopt::run_text)
}

/// The registry over the node whose files are in `config_dir`.
pub fn dispatcher(config_dir: PathBuf) -> Result<Dispatcher> {
    let owner = config_dir.clone();
    let node = Arc::new(
        Node::new(config_dir.clone(), daemon_lock::is_daemon)
            .with_owner(OwnerIdentity::new(move || {
                super::identity::resolve_owner_identity(&owner)
                    .map_err(|error| format!("{error:#}"))
            }))
            .with_engine(EngineSource::new(move || {
                let ctx = CliContext {
                    db_path: config_dir.join("state.db"),
                    pid_path: config_dir.join("cascade.pid"),
                    config_dir: config_dir.clone(),
                };
                super::files::build_engine(&ctx)
                    .map(Arc::new)
                    .map_err(|error| format!("{error:#}"))
            })),
    );
    registry(&node, &Arc::new(Ports::new(Arc::clone(&node))))
        .map_err(|error| anyhow!("the capability registry is invalid: {error:?}"))
}

/// The commands derived from the registry. They do not depend on where the node's files are, so they can be built before `--config` is read.
pub fn derived() -> Result<Derived> {
    let dispatcher = dispatcher(PathBuf::new())?;
    derive(
        dispatcher.contracts(),
        &exposure(&dispatcher, Reach::Local),
        &overrides(),
    )
    .map_err(|error| anyhow!("the capability commands cannot be derived: {error}"))
}

/// Runs a derived command against the node `ctx` names, prints its result, and returns the exit code.
pub async fn run(ctx: &CliContext, derived: &Derived, call: &Invocation) -> Result<i32> {
    let dispatcher = dispatcher(ctx.config_dir.clone())?;
    let (notes, mut progress) = tokio::sync::mpsc::unbounded_channel::<serde_json::Value>();
    // A local call is not recorded, so its handler's progress notes arrive here as they are sent and go to standard error: each note's `text` line, or with `--json` the note as one JSON object without it. The channel closes when the dispatch drops its cancellation, which ends the printer.
    let json = call.json;
    let printer = tokio::spawn(async move {
        while let Some(mut note) = progress.recv().await {
            if json {
                if let Some(fields) = note.as_object_mut() {
                    fields.remove("text");
                }
                eprintln!("{note}");
            } else if let Some(text) = note.get("text").and_then(serde_json::Value::as_str) {
                eprintln!("{text}");
            }
        }
    });
    let result = invoke(
        &dispatcher,
        call,
        cascade_capabilities::LOCAL_OWNER,
        cancellation().1.with_progress(notes),
    )
    .await;
    printer.await?;
    let rendered = derived.render(call, &result);
    print!("{}", rendered.stdout);
    eprint!("{}", rendered.stderr);
    Ok(rendered.code)
}

/// Runs the capability `name` for the operator of this host, for a surface that is not the command line.
///
/// # Errors
///
/// The capability's own failure, or the dispatcher's refusal.
pub async fn call_local(
    dispatcher: &Dispatcher,
    name: &str,
    input: serde_json::Value,
) -> Result<serde_json::Value> {
    let call = Invocation {
        capability: id(name),
        input,
        json: false,
        yes: false,
        key: None,
    };
    let outcome = invoke(
        dispatcher,
        &call,
        cascade_capabilities::LOCAL_OWNER,
        cancellation().1,
    )
    .await?;
    match outcome {
        Outcome::Success(value) => Ok(value),
        Outcome::Error(error) => Err(anyhow!(
            "{}",
            error
                .get("message")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("the capability failed")
        )),
        Outcome::Unknown(_) => Err(anyhow!("the outcome is unknown")),
    }
}

/// How many operations the daemon runs at once, and how many one caller may have running.
const RUNNING_OPERATIONS: (usize, usize) = (64, 16);

/// The longest one operation may run before the daemon stops it and records it as interrupted.
const OPERATION_CEILING: std::time::Duration = std::time::Duration::from_hours(1);

/// How many operation records one caller may hold, and how long a finished one is kept, in seconds.
const OPERATION_RECORDS: (usize, u64) = (10_000, 30 * 24 * 60 * 60);

/// The capability registry a running daemon serves to every surface that reaches it from outside: the HTTP API and the node protocol share this one, so a retry with the same key replays the same outcome on either.
pub struct DaemonRegistry {
    node: Arc<Node>,
    service: Arc<herald::service::Service>,
    #[cfg(feature = "web")]
    served: Arc<cascade_capabilities::served::ServedByCaller>,
    store: Arc<herald_sqlite::SqliteStore>,
}

/// The operation store is released with the registry. The engine's backends keep the service, and so the store, beyond a daemon's failed attempt to mount, and the next attempt has to open it again in the same process.
impl Drop for DaemonRegistry {
    fn drop(&mut self) {
        use herald::runtime::OperationStore as _;
        self.store.release();
    }
}

impl DaemonRegistry {
    /// The record of what each caller read, shared by the registry's file capabilities and any hand-written file route.
    #[cfg(feature = "web")]
    #[must_use]
    pub fn served(&self) -> Arc<cascade_capabilities::served::ServedByCaller> {
        Arc::clone(&self.served)
    }

    /// The registry as the HTTP API serves it.
    #[cfg(feature = "web")]
    #[must_use]
    pub fn http(&self) -> cascade_web_api::capabilities::Capabilities {
        cascade_web_api::capabilities::Capabilities::new(Arc::clone(&self.service))
    }

    /// Offer the registry to peers, who call it over the node protocol as the device the connection proved.
    pub async fn offer_to_peers(&self, engine: &Arc<cascade_engine::engine::NativeEngine>) {
        engine
            .wire_capability_service(Arc::new(cascade_capabilities::peer::PeerService::new(
                Arc::clone(&self.node),
                Arc::clone(&self.service),
            )))
            .await;
    }
}

/// Opens the capability registry over a running daemon, with a durable runtime that records every operation in `operations.db` beside the state database, so a retry with the same key replays the outcome and an operation lost with the daemon reads as unknown after a restart.
///
/// # Errors
///
/// An error naming what could not be opened: the registry, the operation store, or the runtime.
pub async fn daemon_registry(
    ctx: &CliContext,
    engine: &Arc<cascade_engine::engine::NativeEngine>,
) -> Result<DaemonRegistry> {
    use herald::{
        runtime::{RunningLimit, Runtime, StoreBounds},
        service::Service,
    };
    let served = Arc::new(cascade_capabilities::served::ServedByCaller::default());
    // The daemon is the device its engine runs as, which signs the tokens it issues and verifies the ones peers present. A node with no P2P backend has no identity, so those capabilities fail naming that.
    let identity = engine.device_identity().cloned();
    let node = Arc::new(
        Node::new(ctx.config_dir.clone(), daemon_lock::is_daemon)
            .with_owner(OwnerIdentity::new(move || {
                identity.clone().ok_or_else(|| {
                    "this node has no device identity: configure a P2P backend".to_owned()
                })
            }))
            .with_engine(EngineSource::running(Arc::clone(engine)))
            .with_served(Arc::clone(&served)),
    );
    engine.wire_membership(node.membership());
    let ports = Arc::new(Ports::new(Arc::clone(&node)));
    let dispatcher = Arc::new(
        registry(&node, &ports)
            .map_err(|error| anyhow!("the capability registry is invalid: {error:?}"))?,
    );
    let exposure = exposure(&dispatcher, Reach::Network);
    let bounds = StoreBounds::new(OPERATION_RECORDS.0, OPERATION_RECORDS.1)
        .map_err(|error| anyhow!("the operation record bounds are invalid: {}", error.0))?;
    let store = Arc::new(herald_sqlite::SqliteStore::bounded(
        ctx.config_dir.join("operations.db"),
        bounds,
        ports,
    ));
    let limit = RunningLimit::new(
        RUNNING_OPERATIONS.0,
        RUNNING_OPERATIONS.1,
        OPERATION_CEILING,
    )
    .map_err(|error| anyhow!("the running limit is invalid: {error:?}"))?;
    let claimed: Arc<dyn herald::runtime::OperationStore> = store.clone();
    let (runtime, interrupted) = Runtime::open_limited(dispatcher, claimed, limit)
        .await
        .map_err(|error| anyhow!("the operation store cannot be opened: {error:?}"))?;
    if !interrupted.is_empty() {
        tracing::warn!(
            count = interrupted.len(),
            "operations the last daemon was running when it stopped now read as unknown"
        );
    }
    Ok(DaemonRegistry {
        node,
        service: Arc::new(Service::new(Arc::new(runtime), exposure)),
        #[cfg(feature = "web")]
        served,
        store,
    })
}

/// Opens the daemon's registry and offers it to the peers its backends serve, so the HTTP API and the node protocol share one: the peers a node trusts reach every capability the browser does, as the device their connection proved.
///
/// # Errors
///
/// As [`daemon_registry`].
pub async fn serve_registry(
    ctx: &CliContext,
    engine: &Arc<cascade_engine::engine::NativeEngine>,
) -> Result<DaemonRegistry> {
    let registry = daemon_registry(ctx, engine).await?;
    registry.offer_to_peers(engine).await;
    Ok(registry)
}

/// Serves the registry to an MCP client over stdio, as the local owner. Stdout carries protocol traffic only, so nothing else may print to it.
#[cfg(feature = "mcp")]
pub async fn serve_mcp(ctx: &CliContext) -> Result<()> {
    use herald::{
        runtime::{MemoryOperationStore, Runtime},
        service::{Principal, Service},
    };
    let dispatcher = Arc::new(dispatcher(ctx.config_dir.clone())?);
    let exposure = exposure(&dispatcher, Reach::Local);
    let (runtime, _) = Runtime::open(
        Arc::clone(&dispatcher),
        Arc::new(MemoryOperationStore::default()),
    )
    .await
    .map_err(|error| anyhow!("the operation store cannot be opened: {error:?}"))?;
    let service = Arc::new(Service::new(Arc::new(runtime), exposure));
    let owner = Principal::new(cascade_capabilities::LOCAL_OWNER)?;
    herald_mcp::serve_stdio(service, owner)
        .await
        .map_err(|error| anyhow!("the MCP server stopped: {error}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use cascade_engine::{db::StateDb, manage::DeviceId};
    use tempfile::TempDir;

    fn parse(args: &[&str]) -> Invocation {
        let derived = derived().unwrap();
        let matches = super::super::command(&derived)
            .try_get_matches_from(std::iter::once("cascade").chain(args.iter().copied()))
            .unwrap();
        derived
            .invocation(&matches)
            .unwrap()
            .expect("a derived command")
    }

    #[test]
    fn the_commands_the_registry_replaced_keep_their_names() {
        for (command, capability) in [
            ("status", "node.status"),
            ("backend-list", "backend.list"),
            ("pin-list", "pin.list"),
        ] {
            assert_eq!(parse(&[command]).capability, id(capability), "{command}");
        }
        assert!(parse(&["pin-list", "--json"]).json);
    }

    /// A node that has a P2P backend, and so a device identity to stamp what it confers with.
    fn seed_p2p_owner(dir: &std::path::Path) {
        std::fs::write(
            dir.join("config.toml"),
            "[backends.shared]\ntype = \"p2p\"\n",
        )
        .unwrap();
        // A TOML literal string, so a Windows path's backslashes are not escapes.
        let backend = format!(
            "type = \"p2p\"\nname = \"shared\"\ndata_dir = '{}'\n",
            dir.join("p2p-data").display()
        );
        std::fs::write(dir.join("shared.toml"), backend).unwrap();
    }

    /// A daemon that falls back to its next presenter opens the registry again in the same process, so dropping the first one and its engine must free the operation store.
    #[tokio::test]
    async fn dropping_a_served_registry_and_its_engine_frees_the_operation_store() {
        let dir = TempDir::new().unwrap();
        seed_p2p_owner(dir.path());
        let ctx = CliContext::resolve(dir.path().to_str().unwrap()).unwrap();
        for attempt in 1..=2 {
            let engine = Arc::new(super::super::files::build_engine(&ctx).unwrap());
            let served = serve_registry(&ctx, &engine).await;
            assert!(
                served.is_ok(),
                "attempt {attempt}: {:#}",
                served.err().unwrap()
            );
        }
    }

    #[tokio::test]
    async fn grant_add_confers_as_the_nodes_own_device_and_grant_revoke_asks_first() {
        let dir = TempDir::new().unwrap();
        seed_p2p_owner(dir.path());
        let ctx = CliContext::resolve(dir.path().to_str().unwrap()).unwrap();
        let derived = derived().unwrap();
        let add = parse(&[
            "grant",
            "add",
            "phone",
            "--cap",
            "status:read,pin:write",
            "--scope",
            "*",
        ]);
        assert_eq!(
            add.input["capabilities"],
            serde_json::json!(["status:read", "pin:write"])
        );
        assert_eq!(run(&ctx, &derived, &add).await.unwrap(), 0);
        let owner = DeviceId::new(
            super::super::identity::resolve_owner_identity(&ctx.config_dir)
                .unwrap()
                .device_id,
        );
        let grants = StateDb::open(&ctx.db_path).unwrap().list_grants().unwrap();
        assert_eq!(grants.len(), 2);
        assert!(grants.iter().all(|record| record.grant.granted_by == owner));

        // Revoking asks for consent: without `--yes` nothing is removed, with it the grant goes.
        let id = grants[0].id.to_string();
        let without = parse(&["grant", "revoke", &id]);
        assert_ne!(run(&ctx, &derived, &without).await.unwrap(), 0);
        assert_eq!(
            StateDb::open(&ctx.db_path)
                .unwrap()
                .list_grants()
                .unwrap()
                .len(),
            2
        );
        let with = parse(&["grant", "revoke", &id, "--yes"]);
        assert_eq!(run(&ctx, &derived, &with).await.unwrap(), 0);
        assert_eq!(
            StateDb::open(&ctx.db_path)
                .unwrap()
                .list_grants()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn share_and_token_commands_keep_their_arguments() {
        let share = parse(&["share", "add", "PEER", "work", "--direction", "read-only"]);
        assert_eq!(share.capability, id("share.add"));
        assert_eq!(
            share.input,
            serde_json::json!({"peer": "PEER", "folder": "work", "direction": "read-only"})
        );
        let token = parse(&[
            "token",
            "issue",
            "BEARER",
            "--cap",
            "pin:write",
            "--scope",
            "/work",
            "--expires",
            "2027-01-01T00:00:00Z",
        ]);
        assert_eq!(
            token.input,
            serde_json::json!({
                "bearer": "BEARER",
                "capability": "pin:write",
                "scope": "/work",
                "expires": "2027-01-01T00:00:00Z"
            })
        );
        assert_eq!(
            parse(&["token", "revoke", "abc"]).input,
            serde_json::json!({"token_id": "abc"})
        );
    }

    #[tokio::test]
    async fn token_issue_signs_with_the_nodes_own_key_and_token_revoke_asks_first() {
        let dir = TempDir::new().unwrap();
        let ctx = CliContext {
            db_path: dir.path().join("state.db"),
            pid_path: dir.path().join("cascade.pid"),
            config_dir: dir.path().to_path_buf(),
        };
        seed_p2p_owner(dir.path());
        let derived = derived().unwrap();
        let issue = parse(&[
            "token",
            "issue",
            "BEARER",
            "--cap",
            "pin:write",
            "--scope",
            "/work",
            "--expires",
            "2099-01-01T00:00:00Z",
        ]);
        assert_eq!(run(&ctx, &derived, &issue).await.unwrap(), 0);
        let db = StateDb::open(&ctx.db_path).unwrap();
        let tokens = db.list_tokens().unwrap();
        assert_eq!(tokens.len(), 1);
        let node = DeviceId::new(
            super::super::identity::resolve_owner_identity(&ctx.config_dir)
                .unwrap()
                .device_id,
        );
        tokens[0]
            .token
            .verify(&node, &DeviceId::new("BEARER"), chrono::Utc::now(), &|_| {
                false
            })
            .unwrap();

        let token_id = tokens[0].token.claims.token_id.clone();
        let without = parse(&["token", "revoke", &token_id]);
        assert_ne!(run(&ctx, &derived, &without).await.unwrap(), 0);
        assert!(db.revoked_token_ids().unwrap().is_empty());
        let with = parse(&["token", "revoke", &token_id, "--yes"]);
        assert_eq!(run(&ctx, &derived, &with).await.unwrap(), 0);
        assert!(db.revoked_token_ids().unwrap().contains(&token_id));
    }

    #[test]
    fn replica_commands_keep_their_arguments() {
        let add = parse(&[
            "replica",
            "add",
            "/data/vault",
            "--folder",
            "shared/notes",
            "--exclude",
            "secrets,build",
            "--conflicts",
            "reject",
            "--poll-secs",
            "30",
        ]);
        assert_eq!(add.capability, id("replica.add"));
        assert_eq!(
            add.input,
            serde_json::json!({
                "path": "/data/vault",
                "folder": "shared/notes",
                "exclude": ["secrets", "build"],
                "conflicts": "reject",
                "poll_secs": 30
            })
        );
        assert_eq!(
            parse(&["replica", "status", "vault"]).input,
            serde_json::json!({"name": "vault"})
        );
        assert_eq!(parse(&["replica", "list"]).capability, id("replica.list"));
    }

    #[test]
    fn adopt_plan_takes_the_directory_as_it_always_has() {
        let call = parse(&[
            "adopt",
            "plan",
            "/data/photos",
            "--keep-regenerable",
            "--json",
        ]);
        assert_eq!(call.capability, id("adopt.plan"));
        assert_eq!(
            call.input,
            serde_json::json!({"dir": "/data/photos", "keep_regenerable": true})
        );
        assert!(call.json);
    }

    #[tokio::test]
    async fn a_derived_command_runs_against_the_node_the_config_names() {
        let dir = TempDir::new().unwrap();
        let ctx = CliContext::resolve(dir.path().to_str().unwrap()).unwrap();
        let db = StateDb::open(&ctx.db_path).unwrap();
        db.add_pin_rule("Photos", true, None).unwrap();
        drop(db);

        let derived = derived().unwrap();
        let call = parse(&["pin-list"]);
        let node = dispatcher(ctx.config_dir.clone()).unwrap();
        let result = invoke(
            &node,
            &call,
            cascade_capabilities::LOCAL_OWNER,
            cancellation().1,
        )
        .await;
        let rendered = derived.render(&call, &result);
        assert_eq!(rendered.code, 0);
        assert!(rendered.stdout.contains("Photos"), "{}", rendered.stdout);

        // A node that has never run is not running, and a read does not create its database.
        let empty = TempDir::new().unwrap();
        let ctx = CliContext::resolve(empty.path().to_str().unwrap()).unwrap();
        let node = dispatcher(ctx.config_dir.clone()).unwrap();
        let call = parse(&["status"]);
        let result = invoke(
            &node,
            &call,
            cascade_capabilities::LOCAL_OWNER,
            cancellation().1,
        )
        .await;
        let rendered = derived.render(&call, &result);
        assert_eq!(rendered.code, 0);
        assert!(
            rendered.stdout.contains("not running"),
            "{}",
            rendered.stdout
        );
        assert!(!ctx.db_path.exists());
    }
}

/// The parity check between the command line and the capability registry. A leaf command of the command line is either one the registry derives, a workflow that is not a capability, or a command waiting for its capability, so a command added by hand without a decision fails here, and so does a stale entry.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod parity {
    use std::collections::BTreeSet;

    /// Commands that are not capabilities, and why: supervising a host process, interactive setup, credential bootstrap, and streams.
    const WORKFLOWS: &[(&str, &str)] = &[
        ("init", "interactive setup wizard"),
        ("start", "starts the daemon process"),
        ("mcp", "serves the registry; it is not in it"),
        ("tui", "interactive terminal interface"),
        (
            "service install",
            "installs the daemon with the host's service manager",
        ),
        (
            "service uninstall",
            "removes the daemon from the host's service manager",
        ),
        (
            "service start",
            "starts the daemon through the host's service manager",
        ),
        (
            "service stop",
            "stops the daemon through the host's service manager",
        ),
        ("service status", "reads the host's service manager"),
        ("mount-watch", "supervises a mount for the host"),
        ("backend-auth", "an OAuth flow in the browser"),
        (
            "auth pair",
            "mints the credential the boundary later verifies",
        ),
        (
            "auth device approve",
            "approves a device on the local owner's say",
        ),
        ("auth secret", "reads or sets a credential on this host"),
        ("adopt manifest", "unbounded text for piping, not a result"),
        (
            "stop",
            "signals this host's daemon process and unmounts; daemon.stop acts on the workers of a daemon a network surface reaches",
        ),
        (
            "restart",
            "restarts this host's daemon process; daemon.restart acts on the cache manager of a daemon a network surface reaches",
        ),
        (
            "backend-add",
            "an interactive wizard that writes this host's configuration; backend.add mounts a backend into a running daemon",
        ),
        (
            "backend-remove",
            "edits this host's configuration; backend.remove unmounts a backend from a running daemon",
        ),
        (
            "ls",
            "reads a path of the mounted tree, which the folder capabilities name as a folder id plus a path inside it",
        ),
        (
            "mkdir",
            "changes a path of the mounted tree, which file.mkdir names as a folder id plus a path inside it",
        ),
        (
            "mv",
            "moves between paths of the mounted tree, including across backends, which file.move does not",
        ),
        (
            "rm",
            "removes a path of the mounted tree, which file.remove names as a folder id plus a path inside it",
        ),
        (
            "cat",
            "prints a path of the mounted tree, which file.read names as a folder id plus a path inside it",
        ),
        (
            "cp",
            "copies between paths of the mounted tree, including local files and across backends, which file.read and file.write do one end of",
        ),
        (
            "remote exec",
            "drives a peer's execution over the node protocol's own exec frames, which carry the stream between peers; terminal.open and process.open are the capabilities for a node's own surfaces",
        ),
        (
            "remote shell",
            "drives a peer's terminal over the node protocol's own exec frames, which carry the stream between peers",
        ),
        (
            "p2p-identity",
            "reads and creates this host's identity files",
        ),
        (
            "store keep",
            "seals a file of this host and stores it with peers it dials, and its key stays in this host's record",
        ),
        ("store kept", "reads this host's record, which holds keys"),
        ("store repair", "copies between peers that this host dials"),
        (
            "store share",
            "writes a key to a file of this host and tells the peers it dials; store.share is what each of them does",
        ),
        (
            "store unshare",
            "tells the peers that this host dials; store.unshare is what each of them does",
        ),
        (
            "store fetch",
            "reads from peers that this host dials into a file of this host; store.read is what each of them does",
        ),
        (
            "store forget",
            "tells the peers that this host dials and destroys the key in this host's record; store.remove is what each of them does",
        ),
    ];

    /// Commands that will be capabilities, and the item in the plan that makes each one. Each leaves this table when its capability lands and the command is derived.
    const PENDING: &[(&str, &str)] = &[
        (
            "remote status",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote pin",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote unpin",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote cache evict",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote cache warm",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote config push",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote policy set",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote backend add",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote backend remove",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote restart",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote stop",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote grant add",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
        (
            "remote grant revoke",
            "P7 legacy management frame; `remote call` reaches the capability",
        ),
    ];

    fn leaves(command: &clap::Command) -> BTreeSet<String> {
        fn walk(command: &clap::Command, path: &mut Vec<String>, out: &mut BTreeSet<String>) {
            let subs: Vec<_> = command
                .get_subcommands()
                .filter(|c| c.get_name() != "help")
                .collect();
            if subs.is_empty() {
                out.insert(path.join(" "));
                return;
            }
            for sub in subs {
                path.push(sub.get_name().to_owned());
                walk(sub, path, out);
                path.pop();
            }
        }
        let mut out = BTreeSet::new();
        let mut path = Vec::new();
        for sub in command.get_subcommands().filter(|c| c.get_name() != "help") {
            path.push(sub.get_name().to_owned());
            walk(sub, &mut path, &mut out);
            path.pop();
        }
        out
    }

    #[test]
    fn every_command_is_derived_a_workflow_or_waiting_for_its_capability() {
        let derived = super::derived().unwrap();
        // `remote <device> call` mounts every derived command again, so its leaves are the derived ones by construction.
        let whole: BTreeSet<String> = leaves(&super::super::command(&derived))
            .into_iter()
            .filter(|leaf| !leaf.starts_with("remote call "))
            .collect();
        let capability_commands = {
            let holder = derived
                .commands()
                .iter()
                .fold(clap::Command::new("x"), |c, d| c.subcommand(d.clone()));
            leaves(&holder)
        };
        let accounted: BTreeSet<String> = WORKFLOWS
            .iter()
            .chain(PENDING)
            // `cascade mcp` exists only when the `mcp` feature is on.
            .filter(|(leaf, _)| *leaf != "mcp" || cfg!(feature = "mcp"))
            .map(|(leaf, _)| (*leaf).to_owned())
            .collect();
        assert_eq!(
            WORKFLOWS.iter().chain(PENDING).count(),
            WORKFLOWS
                .iter()
                .chain(PENDING)
                .map(|(leaf, _)| *leaf)
                .collect::<BTreeSet<_>>()
                .len(),
            "a command is listed twice"
        );
        assert!(
            capability_commands.is_disjoint(&accounted),
            "derived and still listed: {:?}",
            capability_commands
                .intersection(&accounted)
                .collect::<Vec<_>>()
        );
        let by_hand: BTreeSet<String> = whole.difference(&capability_commands).cloned().collect();
        let unlisted: Vec<_> = by_hand.difference(&accounted).collect();
        let stale: Vec<_> = accounted.difference(&by_hand).collect();
        assert!(
            unlisted.is_empty(),
            "commands defined by hand with no capability, no workflow entry and no pending entry: {unlisted:?}"
        );
        assert!(
            stale.is_empty(),
            "listed but no longer a command: {stale:?}"
        );
    }
}
