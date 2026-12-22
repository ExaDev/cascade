//! Pinning and the cache: the capabilities that decide which files this node keeps offline and which it gives back.
//!
//! Every one of them acts through the cache manager over the node's state database, as the command line always has, so the daemon's background worker sees the same rules. Evicting or clearing the cache only reverts files to online-only: the backend still holds them, so none of it asks for confirmation.

use crate::{
    Declaration, Flags, act_query,
    node::Node,
    operation,
    schema::{Failure, Nothing},
};
use cascade_engine::{
    cache::manager::{CacheManager, CacheManagerConfig},
    portable::native::{SqliteStorage, TokioRuntimeHandle},
    types::CacheState,
};
use herald::Contract;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

fn manager(
    db: Arc<cascade_engine::db::StateDb>,
    config: CacheManagerConfig,
) -> CacheManager<TokioRuntimeHandle> {
    let runtime = TokioRuntimeHandle::current();
    let storage = SqliteStorage::new(db, runtime.clone());
    CacheManager::new(Arc::new(storage), runtime, config)
}

fn store(error: &impl std::fmt::Display) -> Failure {
    Failure::store(error)
}

/// Which path to pin, and whether everything beneath it is pinned too.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PinAdd {
    /// The path or glob to keep offline.
    #[schemars(length(min = 1))]
    pub path_glob: String,
    /// Pin everything beneath it too. On unless turned off.
    #[serde(default = "yes")]
    pub recursive: bool,
}

const fn yes() -> bool {
    true
}

/// Which pin to remove.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PinRemove {
    /// The path or glob that was pinned.
    #[schemars(length(min = 1))]
    pub path_glob: String,
}

/// What a pin change did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Changed {
    /// The path or glob the change was about.
    pub path_glob: String,
    /// The rule now differs from what it was: it was added, or it was removed.
    pub changed: bool,
}

/// How much of the cache to give back.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Evict {
    /// Give back every file that is not pinned, instead of only what lifecycle policy and the size limit select.
    #[serde(default)]
    pub all: bool,
}

/// What an eviction gave back.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct Evicted {
    /// Files evicted in all.
    pub evicted: usize,
    /// Of those, the ones lifecycle policy selected.
    pub lifecycle_evicted: usize,
    /// Of those, the ones the size limit selected.
    pub size_evicted: usize,
    /// Bytes the size limit freed.
    pub bytes_freed: u64,
}

/// A path to warm.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Warm {
    /// The path or glob to download on the next sync.
    #[schemars(length(min = 1))]
    pub path_glob: String,
}

/// What warming a path did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Warmed {
    /// The path that is now pinned so its files download.
    pub path_glob: String,
}

/// A path to clear from the cache.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clear {
    /// The path whose cached files revert to online-only. A file is matched when its name is the path or is beneath it.
    #[schemars(length(min = 1))]
    pub path: String,
}

/// What clearing a path did.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Cleared {
    /// The path that was cleared.
    pub path: String,
    /// How many files reverted to online-only.
    pub cleared: usize,
}

/// How full the cache is.
#[derive(Debug, Clone, Copy, Serialize, JsonSchema)]
pub struct CacheUsage {
    /// Files that exist only on their backend.
    pub online: usize,
    /// Files cached locally and not pinned.
    pub cached: usize,
    /// Files pinned to stay offline.
    pub pinned: usize,
    /// Bytes held locally.
    pub total_bytes: u64,
    /// The size limit, when there is one.
    pub max_bytes: Option<u64>,
}

fn input<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, Failure> {
    serde_json::from_value(value).map_err(|error| Failure {
        code: "invalid_input".to_owned(),
        message: error.to_string(),
    })
}

fn out(value: &impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(value).map_err(|error| Failure {
        code: "output".to_owned(),
        message: error.to_string(),
    })
}

async fn pin_add(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PinAdd {
        path_glob,
        recursive,
    } = input(value)?;
    let db = Arc::new(node.open_db()?);
    let existing = db.list_pin_rules().map_err(|e| store(&e))?;
    let changed = !existing
        .iter()
        .any(|rule| rule.path_glob == path_glob && rule.recursive == recursive);
    manager(db, CacheManagerConfig::default())
        .pin(&path_glob, recursive)
        .await
        .map_err(|e| store(&e))?;
    out(&Changed { path_glob, changed })
}

async fn pin_remove(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let PinRemove { path_glob } = input(value)?;
    let db = Arc::new(node.open_db()?);
    let changed = manager(db, CacheManagerConfig::default())
        .unpin(&path_glob)
        .await
        .map_err(|e| store(&e))?;
    out(&Changed { path_glob, changed })
}

async fn cache_stats(node: Arc<Node>, _: Value) -> Result<Value, Failure> {
    let Some(db) = node.db_if_present()? else {
        return out(&CacheUsage {
            online: 0,
            cached: 0,
            pinned: 0,
            total_bytes: 0,
            max_bytes: None,
        });
    };
    let stats = manager(Arc::new(db), CacheManagerConfig::default())
        .stats()
        .await
        .map_err(|e| store(&e))?;
    out(&CacheUsage {
        online: stats.online_count,
        cached: stats.cached_count,
        pinned: stats.pinned_count,
        total_bytes: stats.total_bytes,
        max_bytes: stats.max_bytes,
    })
}

async fn cache_evict(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Evict { all } = input(value)?;
    let config = if all {
        // A limit of nothing evicts every file that is not pinned.
        CacheManagerConfig {
            max_size: Some(0),
            ..CacheManagerConfig::default()
        }
    } else {
        CacheManagerConfig::default()
    };
    let report = manager(Arc::new(node.open_db()?), config)
        .evict()
        .await
        .map_err(|e| store(&e))?;
    out(&Evicted {
        evicted: report.total_evicted(),
        lifecycle_evicted: report.lifecycle_evicted,
        size_evicted: report.size_evicted,
        bytes_freed: report.bytes_freed,
    })
}

async fn cache_warm(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Warm { path_glob } = input(value)?;
    manager(Arc::new(node.open_db()?), CacheManagerConfig::default())
        .pin(&path_glob, true)
        .await
        .map_err(|e| store(&e))?;
    out(&Warmed { path_glob })
}

async fn cache_clear(node: Arc<Node>, value: Value) -> Result<Value, Failure> {
    let Clear { path } = input(value)?;
    let db = Arc::new(node.open_db()?);
    // Drop the pin rule if there is one, so the background worker does not fetch the files again.
    manager(Arc::clone(&db), CacheManagerConfig::default())
        .unpin(&path)
        .await
        .map_err(|e| store(&e))?;
    // "foo/bar" matches "foo/bar" and "foo/bar/baz" but not "foo/barbaz".
    let beneath = format!("{}/", path.trim_end_matches('/'));
    let cached = db
        .list_files_by_cache_state(CacheState::Cached)
        .map_err(|e| store(&e))?;
    let pinned = db
        .list_files_by_cache_state(CacheState::Pinned)
        .map_err(|e| store(&e))?;
    let mut cleared = 0;
    for file in cached.iter().chain(&pinned) {
        if file.name == path || file.name.starts_with(&beneath) {
            db.update_cache_state(&file.id, CacheState::Online)
                .map_err(|e| store(&e))?;
            cleared += 1;
        }
    }
    out(&Cleared { path, cleared })
}

/// The cache capabilities with their handlers.
pub fn capabilities(node: &Arc<Node>) -> Vec<(Contract, Arc<dyn herald::Handler>)> {
    vec![
        operation::<PinAdd, Changed, _, _>(
            node,
            &Declaration {
                name: "pin.add",
                title: "Pin a path",
                description: "Keep a path available offline: its files are downloaded and kept until it is unpinned.",
                needed: "pin:write",
            },
            Flags::IDEMPOTENT,
            pin_add,
        ),
        operation::<PinRemove, Changed, _, _>(
            node,
            &Declaration {
                name: "pin.remove",
                title: "Unpin a path",
                description: "Stop keeping a path offline. Its cached files stay until the cache gives them back.",
                needed: "pin:write",
            },
            Flags::IDEMPOTENT,
            pin_remove,
        ),
        operation::<Evict, Evicted, _, _>(
            node,
            &Declaration {
                name: "cache.evict",
                title: "Evict from the cache",
                description: "Give back cached files that lifecycle policy or the size limit selects, or with `all`, every file that is not pinned. Evicted files stay on their backend and download again when needed.",
                needed: "cache:manage",
            },
            Flags::DESTRUCTIVE,
            cache_evict,
        ),
        operation::<Warm, Warmed, _, _>(
            node,
            &Declaration {
                name: "cache.warm",
                title: "Warm a path",
                description: "Pin a path so its files download on the next sync.",
                needed: "cache:manage",
            },
            Flags::IDEMPOTENT,
            cache_warm,
        ),
        operation::<Clear, Cleared, _, _>(
            node,
            &Declaration {
                name: "cache.clear",
                title: "Clear a path from the cache",
                description: "Unpin a path and revert its cached files to online-only. They stay on their backend.",
                needed: "cache:manage",
            },
            Flags::DESTRUCTIVE,
            cache_clear,
        ),
        act_query::<Nothing, CacheUsage, _, _>(
            node,
            &Declaration {
                name: "cache.stats",
                title: "Cache usage",
                description: "How many files are online-only, cached and pinned, and how many bytes are held locally.",
                needed: "status:read",
            },
            cache_stats,
        ),
    ]
}

/// `pin.add` as text for a terminal.
#[must_use]
pub fn pinned_text(result: &Value) -> String {
    let path = result["path_glob"].as_str().unwrap_or_default();
    if result["changed"] == Value::Bool(true) {
        format!("Pinned: {path}")
    } else {
        format!("Already pinned: {path}")
    }
}

/// `pin.remove` as text for a terminal.
#[must_use]
pub fn unpinned_text(result: &Value) -> String {
    let path = result["path_glob"].as_str().unwrap_or_default();
    if result["changed"] == Value::Bool(true) {
        format!("Unpinned: {path}")
    } else {
        format!("Not pinned: {path}")
    }
}

/// `cache.warm` as text for a terminal.
#[must_use]
pub fn warmed_text(result: &Value) -> String {
    format!(
        "Warmed: {}\nFiles will be downloaded on next sync.",
        result["path_glob"].as_str().unwrap_or_default()
    )
}

/// `cache.clear` as text for a terminal.
#[must_use]
pub fn cleared_text(result: &Value) -> String {
    let path = result["path"].as_str().unwrap_or_default();
    match result["cleared"].as_u64().unwrap_or_default() {
        0 => format!("Cleared: {path} (no locally cached files matched)"),
        n => format!("Cleared: {path} ({n} file(s) reverted to online-only)"),
    }
}

/// `cache.evict` as text for a terminal.
#[must_use]
pub fn evicted_text(result: &Value) -> String {
    let number = |name: &str| result[name].as_u64().unwrap_or_default();
    if number("evicted") == 0 {
        return "No files to evict.".to_owned();
    }
    format!(
        "Evicted {} files ({} lifecycle, {} size, {} bytes freed)",
        number("evicted"),
        number("lifecycle_evicted"),
        number("size_evicted"),
        number("bytes_freed")
    )
}

/// `cache.stats` as text for a terminal.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn usage_text(usage: &Value) -> String {
    let number = |name: &str| usage[name].as_u64().unwrap_or_default();
    let megabytes = |bytes: u64| bytes as f64 / (1024.0 * 1024.0);
    let limit = usage["max_bytes"].as_u64().map_or_else(String::new, |max| {
        format!(" / {:.1} MB limit", megabytes(max))
    });
    let total = format!(
        "  Total:   {:.1} MB{limit}",
        megabytes(number("total_bytes"))
    );
    format!(
        "Cache Status:\n  Online:  {} files\n  Cached:  {} files\n  Pinned:  {} files\n{total}",
        number("online"),
        number("cached"),
        number("pinned")
    )
}
