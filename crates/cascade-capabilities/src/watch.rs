//! What a client can wait on: a folder's replication after each placement pass, the changes under a directory, and how far each backend's sync has got.
//!
//! Each is a subscription, so a client is told when something changes and never polls. The engine's loops wake a watcher through a listener, and the watcher reads what it watches when it wakes and reports it only if it differs from what it last reported, so a burst of wake-ups is one event. Events go through a bounded channel: a client that reads slowly slows its own subscription and nothing else.

use crate::{
    Declaration,
    folders::{mounted, resolve},
    grants::{input, refused},
    node::Node,
    schema::Failure,
    subscription,
};
use cascade_engine::{
    backend::Backend,
    changefeed::{ChangeFeed, ChangeQueryResult, SyncProgress},
    holdings::ReplicationStatus,
    observers::Listener,
    types::{Change, FileEntry, ItemId},
    vfs::tree::resolve_listing_native_id,
};
use herald::{Cancellation, Contract, PortFuture, Request, SubscriptionHandler};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::{Notify, mpsc};

/// How many events a subscription holds for a client that has not read them yet.
const EVENTS_HELD: usize = 16;

/// A folder to watch.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FolderRef {
    /// The folder's id.
    pub folder: String,
}

/// A directory to watch.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangesInput {
    /// The folder's id.
    pub folder: String,
    /// The directory in the folder, the folder's root when left out.
    #[serde(default)]
    pub path: String,
    /// Report what happened after this cursor, as an earlier event gave it. Left out, only what happens from now on is reported.
    #[serde(default)]
    pub cursor: Option<u64>,
}

/// One change to a directory's children.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ChangeView {
    /// `created`, `updated`, `deleted` or `moved`.
    pub kind: String,
    /// The entry the change leaves behind: the removed one for a deletion.
    pub name: String,
    /// The entry is a directory.
    pub is_dir: bool,
    /// Its size in bytes, when it has one.
    pub size: Option<u64>,
    /// When it was last modified, when that is known.
    pub mtime: Option<String>,
    /// Its identity in the backend, which a move keeps.
    pub id: String,
    /// What a move was called before it.
    pub from_name: Option<String>,
}

/// What changed under a directory since the last event.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ChangesEvent {
    /// Pass this as `cursor` to resume after this event.
    pub cursor: u64,
    /// The subscription fell behind what the node keeps, so list the directory again: changes were missed before this event.
    pub resync: bool,
    /// The changes, oldest first. Empty when `resync` is set.
    pub changes: Vec<ChangeView>,
}

/// How far one backend's sync has got, counted in work.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BackendProgress {
    /// The backend's id, which is its folder's.
    pub backend: String,
    /// Sync cycles that finished.
    pub cycles: u64,
    /// Changes applied across every cycle.
    pub changes_applied: u64,
    /// Changes the latest finished cycle applied.
    pub last_cycle_changes: usize,
    /// Cycles that failed.
    pub failures: u64,
    /// Why the latest cycle failed, until a later one finishes.
    pub last_error: Option<String>,
}

/// How far every backend's sync has got.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ProgressEvent {
    pub backends: Vec<BackendProgress>,
}

/// Something a subscription watches: it wakes the subscription when it changes and says, when asked, what to report.
trait Source: Send {
    /// Have `listener` run when the watched thing changes. Returns whether there is anything to watch.
    fn observe(&self, listener: &Arc<Listener>) -> bool;

    /// The event to report now: `None` when what is watched is as it was when last reported.
    fn step(&mut self) -> PortFuture<'_, Result<Option<Value>, Failure>>;
}

type Opened = PortFuture<'static, Result<Box<dyn Source>, Failure>>;

/// Opens a [`Source`] for the node and the request's input.
type Open = fn(Arc<Node>, Value) -> Opened;

struct Watching {
    node: Arc<Node>,
    open: Open,
}

fn failure(failure: &Failure) -> Value {
    serde_json::to_value(failure).unwrap_or_default()
}

impl SubscriptionHandler for Watching {
    fn subscribe<'a>(
        &'a self,
        request: &'a Request,
        mut cancellation: Cancellation,
    ) -> PortFuture<'a, Result<mpsc::Receiver<Result<Value, Value>>, Value>> {
        Box::pin(async move {
            let mut source = (self.open)(Arc::clone(&self.node), request.input.clone())
                .await
                .map_err(|refusal| failure(&refusal))?;
            let wake = Arc::new(Notify::new());
            let listener: Arc<Listener> = {
                let wake = Arc::clone(&wake);
                // A permit is kept when nobody is waiting yet, so a change between two reads is not lost.
                Arc::new(move || wake.notify_one())
            };
            if !source.observe(&listener) {
                return Err(failure(&refused(
                    "not_found",
                    "there is nothing here to watch".to_owned(),
                )));
            }
            let (events, receiver) = mpsc::channel(EVENTS_HELD);
            tokio::spawn(async move {
                // The listener lives as long as the subscription does.
                let _listener = listener;
                loop {
                    match source.step().await {
                        Ok(Some(event)) => {
                            if events.send(Ok(event)).await.is_err() {
                                return;
                            }
                        }
                        Ok(None) => {}
                        Err(refusal) => {
                            let _ = events.send(Err(failure(&refusal))).await;
                            return;
                        }
                    }
                    tokio::select! {
                        () = wake.notified() => {}
                        () = cancellation.cancelled() => return,
                        () = events.closed() => return,
                    }
                }
            });
            Ok(receiver)
        })
    }
}

fn out(value: &impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| Failure {
        code: "output".to_owned(),
        message: error.to_string(),
    })
}

/// A folder's replication, reported after each placement pass.
struct Replication {
    backend: Arc<dyn Backend>,
    reported: Option<u64>,
}

impl Source for Replication {
    fn observe(&self, listener: &Arc<Listener>) -> bool {
        self.backend.observe_replication(listener)
    }

    fn step(&mut self) -> PortFuture<'_, Result<Option<Value>, Failure>> {
        Box::pin(async move {
            let Some(status) = self.backend.replication_status() else {
                return Ok(None);
            };
            if self.reported == Some(status.pass) {
                return Ok(None);
            }
            self.reported = Some(status.pass);
            out(&status).map(Some)
        })
    }
}

fn open_replication(node: Arc<Node>, value: Value) -> Opened {
    Box::pin(async move {
        let FolderRef { folder } = input(value)?;
        let (engine, base) = mounted(&node, &folder)?;
        let (backend, _) = resolve(&engine, &base);
        let source: Box<dyn Source> = Box::new(Replication {
            backend,
            reported: None,
        });
        Ok(source)
    })
}

/// The changes the sync runner files under one directory.
struct Changes {
    feed: Arc<ChangeFeed>,
    backend: String,
    parent: ItemId,
    since: Option<u64>,
}

fn view(change: &Change) -> ChangeView {
    let of = |kind: &str, entry: &FileEntry, from: Option<&FileEntry>| ChangeView {
        kind: kind.to_owned(),
        name: entry.name.clone(),
        is_dir: entry.is_dir,
        size: entry.size,
        mtime: entry
            .mod_time
            .map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)),
        id: entry.id.0.clone(),
        from_name: from.map(|from| from.name.clone()),
    };
    match change {
        Change::Created(entry) => of("created", entry, None),
        Change::Updated { new, .. } => of("updated", new, None),
        Change::Deleted(entry) => of("deleted", entry, None),
        Change::Moved { from, to } => of("moved", to, Some(from)),
    }
}

impl Source for Changes {
    fn observe(&self, listener: &Arc<Listener>) -> bool {
        self.feed.observe(listener);
        true
    }

    fn step(&mut self) -> PortFuture<'_, Result<Option<Value>, Failure>> {
        Box::pin(async move {
            match self
                .feed
                .parent_changes_since(&self.backend, &self.parent, self.since)
            {
                ChangeQueryResult::Delta { events, new_seq } if !events.is_empty() => {
                    self.since = Some(new_seq);
                    out(&ChangesEvent {
                        cursor: new_seq,
                        resync: false,
                        changes: events.iter().map(view).collect(),
                    })
                    .map(Some)
                }
                ChangeQueryResult::Evicted => {
                    // The directory has to be listed again; carry on from what is newest now.
                    let ChangeQueryResult::Delta { new_seq, .. } =
                        self.feed
                            .parent_changes_since(&self.backend, &self.parent, None)
                    else {
                        return Ok(None);
                    };
                    self.since = Some(new_seq);
                    out(&ChangesEvent {
                        cursor: new_seq,
                        resync: true,
                        changes: vec![],
                    })
                    .map(Some)
                }
                ChangeQueryResult::Delta { .. } | ChangeQueryResult::Unknown => Ok(None),
            }
        })
    }
}

fn open_changes(node: Arc<Node>, value: Value) -> Opened {
    Box::pin(async move {
        let ChangesInput {
            folder,
            path,
            cursor,
        } = input(value)?;
        let (engine, base) = mounted(&node, &folder)?;
        let directory = base.join(path.trim_start_matches('/'));
        let (backend, backend_path, _) = {
            let vfs = engine.vfs();
            let tree = vfs
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            tree.resolve_listing(&directory)
                .map_err(|error| refused("invalid_input", format!("{error:#}")))?
        };
        let native = resolve_listing_native_id(backend.as_ref(), &backend_path)
            .await
            .map_err(|error| refused("not_found", format!("no directory at {path}: {error:#}")))?;
        let backend_id = backend.id().to_owned();
        let feed = engine.change_feed();
        let parent = ItemId::new(&backend_id, &native);
        // Without a cursor, what is already filed is history and the subscription starts after it.
        let since =
            cursor.or_else(
                || match feed.parent_changes_since(&backend_id, &parent, None) {
                    ChangeQueryResult::Delta { events, new_seq } if !events.is_empty() => {
                        Some(new_seq)
                    }
                    _ => None,
                },
            );
        let source: Box<dyn Source> = Box::new(Changes {
            feed,
            backend: backend_id,
            parent,
            since,
        });
        Ok(source)
    })
}

/// How far each backend's sync has got.
struct Progress {
    feed: Arc<ChangeFeed>,
    reported: Option<Vec<(String, SyncProgress)>>,
}

impl Source for Progress {
    fn observe(&self, listener: &Arc<Listener>) -> bool {
        self.feed.observe(listener);
        true
    }

    fn step(&mut self) -> PortFuture<'_, Result<Option<Value>, Failure>> {
        Box::pin(async move {
            let now = self.feed.progress();
            if self.reported.as_ref() == Some(&now) {
                return Ok(None);
            }
            let event = ProgressEvent {
                backends: now
                    .iter()
                    .map(|(backend, progress)| BackendProgress {
                        backend: backend.clone(),
                        cycles: progress.cycles,
                        changes_applied: progress.changes_applied,
                        last_cycle_changes: progress.last_cycle_changes,
                        failures: progress.failures,
                        last_error: progress.last_error.clone(),
                    })
                    .collect(),
            };
            self.reported = Some(now);
            out(&event).map(Some)
        })
    }
}

fn open_progress(node: Arc<Node>, _: Value) -> Opened {
    Box::pin(async move {
        let source: Box<dyn Source> = Box::new(Progress {
            feed: node.engine()?.change_feed(),
            reported: None,
        });
        Ok(source)
    })
}

/// The subscriptions with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn SubscriptionHandler>)> {
    let handler = |open: Open| -> Arc<dyn SubscriptionHandler> {
        Arc::new(Watching {
            node: Arc::clone(node),
            open,
        })
    };
    let mut replication = subscription::<FolderRef, ReplicationStatus>(&Declaration {
        name: "folder.replication.watch",
        title: "Watch a folder's replication",
        description: "The folder's verified replication after each placement pass, starting with the latest one: how many files meet their minimum copies and which fall short.",
        needed: "status:read",
    });
    replication.resource = Some("/folder".to_owned());
    let mut changes = subscription::<ChangesInput, ChangesEvent>(&Declaration {
        name: "folder.changes",
        title: "Watch a directory for changes",
        description: "What the node applies to a directory's children as it syncs, with a cursor to resume from. When it has fallen behind what the node keeps it says to list the directory again.",
        needed: "status:read",
    });
    changes.resource = Some("/folder".to_owned());
    let progress = subscription::<crate::schema::Nothing, ProgressEvent>(&Declaration {
        name: "sync.progress",
        title: "Watch the sync",
        description: "How far each backend's sync has got, counted in cycles and changes applied, and why the latest cycle failed when it did.",
        needed: "status:read",
    });
    vec![
        (replication, handler(open_replication)),
        (changes, handler(open_changes)),
        (progress, handler(open_progress)),
    ]
}
