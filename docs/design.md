# Cascade

A cross-platform cloud storage filesystem client built in Rust. Combines on-demand file access, nested `.cascade` config files with directory-walk precedence, offline pinning, policy-driven lifecycle management, P2P block sync, and multi-backend support. Uses native platform APIs where available (File Provider on macOS, ProjFS on Windows, FUSE on Linux) with NFS as a fallback — no kernel extensions required.

## Table of contents

- [Architecture](#architecture)
- [Workspace layout](#workspace-layout)
- [Core types](#core-types)
- [Backend trait](#backend-trait)
- [VFS tree](#vfs-tree)
- [Platform presenter layer](#platform-presenter-layer)
- [`.cascade` config system](#cascade-config-system)
- [Expression language](#expression-language)
- [Cache manager](#cache-manager)
- [P2P engine](#p2p-engine)
- [State database](#state-database)
- [CLI interface](#cli-interface)
- [Adopting existing directories](#adopting-existing-directories)
- [Nested mounts](#nested-mounts)
- [macOS File Provider extension](#macos-file-provider-extension)
- [Google Drive backend](#google-drive-backend)
- [Conflict resolution](#conflict-resolution)
- [Background service](#background-service)
- [Build and run](#build-and-run)
- [Roadmap](#roadmap)

## Architecture

```
┌──────────────────────────────────────────────────────────┐
│  Platform Layer (per-OS)                                 │
│                                                          │
│  macOS: File Provider (Swift) · FSKit (26.0+) · WebDAV · NFS │
│  Linux: FUSE · NFS (root)                                │
│  Windows: ProjFS · WebDAV via WebClient                  │
│  Universal fallback: NFS server · WebDAV server          │
└────────────────────┬─────────────────────────────────────┘
                     │ VfsPresenter trait
┌────────────────────▼─────────────────────────────────────┐
│                    Cascade Engine (Rust)                  │
│                                                          │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────────┐  │
│  │  VFS Tree   │  │  .cascade    │  │  Cache Manager │  │
│  │             │  │  config walk │  │                │  │
│  │  nested     │  │              │  │  pinning       │  │
│  │  backends   │  │  merge +     │  │  lifecycle     │  │
│  │  routing    │  │  precedence  │  │  eviction      │  │
│  └──────┬──────┘  └──────────────┘  └────────────────┘  │
│         │                                                │
│  ┌──────▼──────────────────────────────────────────┐     │
│  │  Backend trait                                   │     │
│  │  gdrive │ s3 │ webdav │ dropbox │ onedrive │ local │  │
│  └─────────────────────────────────────────────────┘     │
│                                                          │
│  ┌──────────────┐  ┌───────────────┐                     │
│  │  Expression  │  │  P2P Engine   │                     │
│  │  Evaluator   │  │  (BEP)        │                     │
│  └──────────────┘  └───────────────┘                     │
└──────────────────────────────────────────────────────────┘
```

Communication between the platform layer and the engine uses a Unix domain socket with a length-prefixed JSON protocol. The same protocol is shared by the CLI, the macOS File Provider extension, and any future GUI.

## Workspace layout

```
cascade/
├── Cargo.toml                    # workspace root
├── crates/
│   ├── engine/                   # Core: VFS tree, backend trait, cache manager
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── vfs/
│   │       │   ├── mod.rs
│   │       │   ├── tree.rs       # VfsTree — routing, nested mounts
│   │       │   └── node.rs       # VfsNode — per-directory state
│   │       ├── cache/
│   │       │   ├── mod.rs
│   │       │   ├── manager.rs    # CacheManager — pinning, eviction, warming
│   │       │   ├── store.rs      # CacheStore — disk operations
│   │       │   └── lifecycle.rs  # LifecyclePolicy evaluation
│   │       ├── backend.rs        # Backend trait definition
│   │       ├── sync/
│   │       │   ├── mod.rs
│   │       │   ├── change.rs     # Change detection and reconciliation
│   │       │   └── conflict.rs   # Conflict detection and resolution
│   │       ├── platform/
│   │       │   ├── mod.rs        # PlatformContext trait
│   │       │   ├── macos.rs      # IOKit, SystemConfiguration
│   │       │   ├── linux.rs      # /sys/class, NetworkManager DBus
│   │       │   └── windows.rs    # WinRT APIs
│   │       ├── p2p/              # What the engine and the P2P backend share
│   │       │   ├── block.rs      # Splits and hashes blocks
│   │       │   ├── store.rs      # BlockStore: reads and writes blocks by hash
│   │       │   ├── identity.rs   # Device ID (TLS certificate fingerprint)
│   │       │   └── folder_id.rs  # Folder id of a P2P backend's name
│   │       ├── db.rs             # SQLite state database
│   │       └── protocol.rs       # Engine ↔ presenter wire protocol
│   ├── cascade/                  # .cascade parsing (4 formats), merge, directory walk
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── parse/
│   │       │   ├── mod.rs
│   │       │   ├── gitignore.rs  # gitignore-style .cascade parser
│   │       │   ├── toml.rs       # .cascade.toml parser
│   │       │   ├── yaml.rs       # .cascade.yaml parser
│   │       │   └── json.rs       # .cascade.json parser
│   │       ├── merge.rs          # ResolvedConfig builder, directory walk
│   │       └── types.rs          # CascadeConfig, IgnoreRule, LifecyclePolicy, PinRule
│   ├── expr/                     # Conditional expression parser and evaluator
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── grammar.pest      # PEG grammar for expression language
│   │       ├── ast.rs            # Expression AST types
│   │       ├── eval.rs           # Expression evaluator against EvalContext
│   │       └── context.rs        # EvalContext, FileContext, DiskContext, etc.
│   ├── backend-gdrive/           # Google Drive (Drive API v3)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs         # HTTP client, rate limiting, retry
│   │       ├── auth.rs           # OAuth2 device code + refresh flow
│   │       ├── changes.rs        # Changes API (cursor-based)
│   │       └── model.rs          # File, Folder, Shared Drive types
│   ├── backend-s3/               # S3-compatible (any provider)
│   ├── backend-webdav/           # Generic WebDAV
│   ├── backend-dropbox/          # Dropbox Files API
│   ├── backend-onedrive/         # OneDrive Graph API
│   ├── backend-local/            # Local filesystem (adopt-and-sync)
│   ├── backend-p2p/              # Peer-to-peer folders: block exchange, discovery, connectivity
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── protocol.rs       # Block exchange messages and their XDR codec
│   │       ├── framed.rs         # Length-prefixed framing over any transport
│   │       ├── connection.rs     # Direct peer connections
│   │       ├── discovery/
│   │       │   ├── mod.rs        # Discovery trait + DiscoveryService (concurrent fan-out, dedupe, priority order)
│   │       │   ├── lan.rs        # UDP multicast (LAN, zero config)
│   │       │   ├── gossip.rs     # Introducer-gossip source (reads the PeerBook)
│   │       │   ├── signing.rs    # Signs and verifies candidate sets for announce + DHT
│   │       │   ├── announce.rs   # Announce-server source
│   │       │   └── dht.rs        # Mainline DHT BEP44 source
│   │       ├── relay.rs          # WebSocket relay client (blind byte-pipe, sealed sessions through it)
│   │       ├── sealed.rs         # Session through a relay, which moves to a direct path when there is one
│   │       ├── traversal.rs      # Whether to dial a peer or go through a relay
│   │       ├── nat.rs            # STUN binding requests, NAT-type detection, candidate gathering
│   │       └── sync.rs           # Runs a session with each peer
│   ├── cascade-announce-wire/    # Candidate, announce and DHT wire types shared with the relay server and the announce Worker
│   ├── presenter-nfs/            # NFS server + FUSE presenter
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── nfs/
│   │       │   ├── mod.rs
│   │       │   ├── server.rs     # RPC server for NFSv3 (RFC 1813) and NFSv4.0 (RFC 7530)
│   │       │   ├── volume.rs     # What a server exports
│   │       │   ├── v4/           # NFSv4.0 operations, clients, opens and locks
│   │       │   ├── mount.rs      # Mount protocol (RFC 1814)
│   │       │   ├── xdr.rs        # XDR codec of NFSv3
│   │       │   └── procedures.rs # NFSv3 procedure handlers
│   │       ├── cas/              # Volumes of a fabric store
│   │       ├── host_adoption.rs  # Which volumes the host may mount
│   │       ├── host_mount.rs     # The mount command of the OS
│   │       └── fuse/
│   │           └── presenter.rs  # fuser-based FUSE presenter (Linux)
│   ├── presenter-fileprovider/   # macOS File Provider bridge (Rust side)
│   │   └── src/
│   │       ├── lib.rs
│   │       └── bridge.rs         # Unix domain socket server for Swift extension
│   ├── presenter-projfs/         # Windows ProjFS presenter (native, via windows crate Win32_Storage_ProjectedFileSystem)
│   └── cascade/                  # Binary crate
│       └── src/
│           ├── main.rs           # CLI entry point, presenter selection
│           ├── cli/
│           │   ├── mod.rs
│           │   ├── mount.rs      # cascade start / stop
│           │   ├── pin.rs        # cascade pin / unpin
│           │   ├── cache.rs      # cascade cache status / evict / warm
│           │   ├── adopt.rs      # cascade adopt
│           │   ├── status.rs     # cascade status
│           │   └── config.rs     # cascade config
│           └── daemon.rs         # Background daemon management
├── swift/
│   └── CascadeFileProvider/
│       ├── CascadeFileProviderExtension.swift
│       ├── CascadeEngineClient.swift    # Unix socket client
│       ├── CascadeFileProviderItem.swift # NSFileProviderItem bridging
│       └── Info.plist
├── windows/
│   └── CascadeShellExt/                 # (optional, later)
└── tests/
    ├── integration/
    │   ├── backend_gdrive.rs
    │   ├── cascade_config.rs
    │   ├── vfs_tree.rs
    │   └── lifecycle.rs
    └── fixtures/
        ├── cascade_configs/             # Sample .cascade files
        └── backends/                    # Mock backend responses
```

## Core types

```rust
/// Unique identifier for a file or directory across all backends.
/// Format: "{backend_id}:{backend_native_id}"
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct ItemId(String);

/// Unique identifier for a file within a single backend.
/// Each backend defines its own concrete type.
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct FileId(String);

/// Cursor for incremental change tracking.
/// Opaque to the engine — stored and passed through to backends.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Cursor(String);

/// A file or directory in the VFS.
#[derive(Debug, Clone)]
struct FileEntry {
    id: ItemId,
    parent_id: ItemId,
    name: String,
    is_dir: bool,
    size: Option<u64>,
    mod_time: Option<DateTime<Utc>>,
    mime_type: Option<String>,
    hash: Option<String>,
}

/// A change event from a backend.
#[derive(Debug)]
enum Change {
    Created(FileEntry),
    Updated { old: FileEntry, new: FileEntry },
    Deleted(FileEntry),
    Moved { from: FileEntry, to: FileEntry },
}

/// Cache state for a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CacheState {
    /// Metadata only — file exists in the backend but not on local disk.
    Online,
    /// Full file is on local disk. May be evicted by lifecycle policies.
    Cached,
    /// Full file on disk. Never evicted by lifecycle. Only removed by explicit unpin.
    Pinned,
    /// Currently downloading from backend.
    Downloading,
}

/// Provenance — where a file's content physically lives.
#[derive(Debug, Clone, PartialEq)]
enum Provenance {
    /// File exists in the cloud backend only, not yet downloaded.
    CloudOnly,
    /// File exists in the local cache (downloaded from cloud or adopted).
    Cached { local_path: PathBuf },
    /// File exists on the local filesystem, managed by a local backend.
    /// Read/write directly from disk, not from cache.
    Local { disk_path: PathBuf },
    /// File exists both locally and in the cloud — synced via adopt-and-sync.
    Synced { disk_path: PathBuf, cloud_id: FileId },
}

/// An item as presented to the platform layer.
#[derive(Debug, Clone)]
struct VfsItem {
    id: ItemId,
    parent_id: ItemId,
    name: String,
    is_dir: bool,
    size: Option<u64>,
    mod_time: Option<DateTime<Utc>>,
    cache_state: CacheState,
    mime_type: Option<String>,
}

/// Storage quota information.
#[derive(Debug, Clone)]
struct Quota {
    total: Option<u64>,
    used: Option<u64>,
    available: Option<u64>,
}
```

## Backend trait

Every cloud provider and the local filesystem implement this trait. The engine never sees provider-specific APIs.

```rust
use async_trait::async_trait;

#[async_trait]
trait Backend: Send + Sync {
    /// Unique identifier for this backend instance (e.g. "gdrive-personal", "s3-work").
    fn id(&self) -> &str;

    /// Display name for the mount point (e.g. "Google Drive (Personal)").
    fn display_name(&self) -> &str;

    /// Total and available quota, if the backend reports it.
    async fn quota(&self) -> Result<Option<Quota>>;

    /// Stream changes since the given cursor. Returns a new cursor.
    /// If cursor is None, returns a full snapshot of the tree.
    async fn changes(&self, cursor: Option<&Cursor>) -> Result<(Vec<Change>, Cursor)>;

    /// Fetch metadata for a single file or directory by path.
    async fn metadata(&self, path: &Path) -> Result<FileEntry>;

    /// Download whole file content.
    async fn download(&self, file: &FileEntry) -> Result<Vec<u8>>;

    /// Read a byte range of a file (for on-demand presenters that fault in
    /// content page by page rather than fetching the whole object).
    async fn read_range(&self, file: &FileEntry, offset: u64, length: u32) -> Result<Vec<u8>>;

    /// Upload new file content under a parent, creating the file.
    async fn upload(&self, path: &Path, data: &[u8], parent_id: &FileId) -> Result<FileEntry>;

    /// Replace the content of an existing file by id.
    async fn update(&self, file_id: &FileId, data: &[u8]) -> Result<FileEntry>;

    /// Write a file's whole content only if a precondition holds
    /// (create-if-absent, or replace-if-version with the version the writer
    /// read) and its fencing token, if any, is not below the highest this
    /// target has seen for the fence scope. Default: CommitError::Unsupported.
    async fn commit(&self, commit: &Commit<'_>) -> Result<Committed>;

    /// The version committed at a path, to pass to a later commit.
    async fn committed_version(&self, path: &Path) -> Result<Option<ContentVersion>>;

    /// Raise the fence high-water mark for a scope, as a new lease holder
    /// does before its first commit.
    async fn advance_fence(&self, fence: &Fence) -> Result<()>;

    /// List the immediate children of a directory by its NATIVE parent id —
    /// the `root` sentinel (see `root_native_id`) or a backend node id such as
    /// a Drive folder id. This is the on-demand listing path `VfsTree::read_dir`
    /// and the presenters' lazy expansion drive; it is never passed a path.
    async fn list_children(&self, parent_native_id: &str) -> Result<Vec<FileEntry>>;

    /// The native id that names this backend's root container (defaults to the
    /// `root` sentinel; the local-filesystem backend uses `/`). `is_root_native_id`
    /// reports whether a given native id is a root.
    fn root_native_id(&self) -> &'static str;
    fn is_root_native_id(&self, native_id: &str) -> bool;

    /// Create a directory (optionally under an explicit native parent id).
    async fn create_dir(&self, path: &Path) -> Result<FileEntry>;
    async fn create_dir_with_parent(&self, name: &str, parent_id: &FileId) -> Result<FileEntry>;

    /// Delete a file or directory.
    async fn delete(&self, file: &FileEntry) -> Result<()>;

    /// Move/rename a file or directory (by path, or by id for backends that key
    /// on a stable node id).
    async fn move_entry(&self, src: &Path, dst: &Path) -> Result<FileEntry>;
    async fn move_by_id(&self, src_id: &FileId, dst_parent_id: &FileId, new_name: &str) -> Result<FileEntry>;

    /// Recommended poll interval for this backend. None if the backend
    /// doesn't support polling (use fixed interval from config instead).
    async fn poll_interval(&self) -> Option<Duration>;

    // The node-management plane also injects collaborators through the trait:
    // `set_manage_dispatch` and `set_data_authority` hand a backend the hooks
    // it needs to serve remote-administration and authority decisions.
}
```

### Commits and preconditions

`upload` and `update` overwrite unconditionally, so a late write silently supersedes a newer one. A commit names what the writer last read and the target checks that and writes in one atomic step, refusing with `CommitError::PreconditionFailed` when the path has moved on. A fenced commit also carries a lease's fencing token; the target keeps the highest token per fence scope and refuses a lower one with `CommitError::StaleFence`, and refuses a fence whose scope does not contain the committed path (`CommitError::FenceOutOfScope`), so every writer of one lease compares tokens under one scope. Each target keeps its own high-water mark, and marks are carried between targets so a stale writer is refused by every one: P2P peers exchange them in the node protocol's `fences` domain (an advance waits for every connected peer to record the mark, each side sends all its marks when a session opens, before its index, and a fenced commit sends the mark it raised), and a composite raises the fence on every child that keeps fences, raises a fenced commit's fence on every `durability` target before writing anything, and writes each `durability` copy under that fence, so a durability target that has seen a newer lease, or a store child that cannot fence (S3), refuses the commit before the authority takes it. A peer that is not connected learns a raised mark only when it next connects, and a write it accepted meanwhile syncs as an ordinary row; granting a lease only once a majority of targets have recorded its fence is separate work. A backend that cannot make the check atomic returns `CommitError::Unsupported` rather than writing unchecked.

A commit's content is either bytes in memory or a `ContentSource` read by position. The WebDAV server receives each `PUT` body into a temporary file in its cache directory and commits from that file, so a P2P store (one block at a time), the local backend (copied in pieces) and a composite (its authority and then each `durability` target) hold a bounded amount of it however long it is, and the file then becomes the cache entry without being written again. A store that takes one object per request (S3, and any backend without commits, such as Google Drive) reads the whole content into memory to send it.

| Backend | Content version | Atomic check | Fencing |
|---------|-----------------|--------------|---------|
| P2P | the row's version vector (a tombstone has none) | `IMMEDIATE` index transaction | `fences` table in the index, same transaction; marks exchanged with peers (`FenceAdvance` / `FenceAck`) |
| Local | SHA-256 of the content with its modification time | exclusive lock on `.cascade-cache/commit.lock` across processes; hard link for create, rename for replace | `.cascade-cache/fences.json` under the lock |
| S3 | the object's ETag | `If-None-Match: *` or `If-Match` on one `PutObject`, only with `conditional_writes = true` (stores such as Garage accept and ignore both headers) | not offered |
| Google Drive and the test backends | none | not offered | not offered |

Writes that name what they read go through the commit. The HTTP file API's `PUT` with `If-Match` commits with the named etag as a replace-if-version precondition (one of several racing writers gets `200`, the rest `412`), and a file's etag there is the version its backend committed (the content hash on a backend without versions). NFS `WRITE` and size `SETATTR` read, patch and store the whole file; the store names the version read and is retried on fresh content when another write landed in between, and `GUARDED` and `EXCLUSIVE` `CREATE` create with create-if-absent. WebDAV `PUT` honours `If-Match` (one entity tag) and `If-None-Match: *` through the commit, answering `412` when the condition fails and `501` for forms the commit cannot check or a backend that cannot check atomically. On a backend with versions, `GET` and `HEAD` send the committed version as `ETag`; `GET` then fetches the file afresh rather than from the cache, and sends the tag only when the version held still across the fetch.

A delete can be conditional too: `delete_if_version` deletes a file only while it holds the version named, checked and deleted in one step, and refuses with `CommitError::PreconditionFailed` otherwise, so a delete never removes an edit its caller did not see. The local backend checks under its commit lock, the P2P backend checks the row and writes the tombstone in one index transaction, the composite checks at its authority and then removes the other copies, and S3, Google Drive and the test backends refuse with `CommitError::Unsupported`.

The engine's `commit_with_policy` applies the scope's policy (below) around a backend commit. The P2P check is against the rows the node holds when the commit is made: a late write after a peer's edit has arrived is caught, while two peers committing while cut off from each other still meet as concurrent rows and resolve as conflict copies.

### Backend registration

Each backend crate exposes a single constructor function:

```rust
// In backend-gdrive:
pub fn create_backend(config: &toml::Value) -> Result<Box<dyn Backend>>;

// In backend-s3:
pub fn create_backend(config: &toml::Value) -> Result<Box<dyn Backend>>;
```

The binary crate registers backends by name at startup:

```rust
fn create_backend_by_name(name: &str, config: &toml::Value) -> Result<Box<dyn Backend>> {
    match name {
        "gdrive" => backend_gdrive::create_backend(config),
        "s3" => backend_s3::create_backend(config),
        "webdav" => backend_webdav::create_backend(config),
        "dropbox" => backend_dropbox::create_backend(config),
        "onedrive" => backend_onedrive::create_backend(config),
        "local" => backend_local::create_backend(config),
        "none" => Ok(Box::new(NullBackend::new())),  // P2P-only
        _ => bail!("unknown backend: {}", name),
    }
}
```

### Backend-specific details

| Backend | Auth | Change detection | Empty dirs | File IDs | Rate limits |
|---------|------|-----------------|------------|----------|-------------|
| Google Drive | OAuth2 (device code + refresh) | Changes API (cursor) | Supported | Stable string IDs | Generous (10k/100s per user) |
| Dropbox | OAuth2 (device code + refresh) | Longpoll cursor | Not natively | Rev-based | Strict (per-app) |
| S3 | Sigv4 / access key | List with prefix | Not supported | Key (path) | Per-account |
| WebDAV | Basic / OAuth2 | PROPFIND | Supported | URL | Varies |
| OneDrive | OAuth2 (device code + refresh) | Delta query | Supported | String IDs | Moderate |
| Local | N/A | FSEvents / inotify / ReadDirectoryChanges | Supported | Path | N/A |

**S3 upload path.** Objects up to 5 GiB are uploaded via a single `PutObject` request. Objects larger than 5 GiB use the S3 multipart upload API: the object is split into parts, each uploaded via `UploadPart`, then finalised with `CompleteMultipartUpload`. Part size is the larger of the S3 minimum part size (5 MiB) and the value needed to keep the part count within S3's 10,000-part ceiling — i.e. `max(ceil(total_bytes / 10,000), 5 MiB)`. No object size limit applies above `PutObject`'s 5 GiB threshold; the multipart path handles arbitrarily large objects up to the S3 service maximum.

## VFS tree

The VFS composes multiple backends into a single tree. Backends are bound to path prefixes. Operations are routed by longest-prefix match.

The tree root is a neutral container — an internal `NullBackend` that owns no content of its own and is never registered in the state database. Every configured backend mounts beneath it as a child at a named prefix, defaulting to the backend's id when no explicit mount is configured. A backend may instead be mounted at `"/"`, which resolves to the empty prefix: it then routes as the catch-all fallback and its content appears directly at the root, reproducing the single-backend-at-root layout. Each backend's mount is persisted in `backends.mount_path` and re-read on restart as the source of truth, so a runtime-added backend reclaims its placement rather than reverting to a config default. A mount prefix is unique per tree; two backends configured at the same prefix are rejected at construction rather than silently shadowing each other.

**Pre-1.0 path-shape change.** Because each backend now mounts at its name under the neutral root, a single configured backend appears at `{name}/…` rather than at the bare root. To keep the previous single-backend-at-root shape, mount that backend explicitly at `"/"`. This is a deliberate, pre-1.0 uniform-mount change. Migration: if you have existing pin rules or lifecycle policies written against bare paths (e.g. `Documents/**`), and the backend is now mounted at `personal`, update the rules to `personal/Documents/**`. An at-root mount (`"/"`) requires no migration — paths are identical to the pre-refactor model.

### Three identifiers, one mount prefix

Three identifiers coexist and must be kept strictly separate:

1. **`ItemId`** — `{backend_id}:{native_id}`. This is the primary key in `files.id`, the changefeed key, the cache key, and the presenter-to-backend dispatch key (`backend_by_id`). The mount prefix is **never** folded into an `ItemId`. Backends emit `ItemId::new(self.id(), native_id)` unchanged.

2. **VFS path** — the `files.path` column and `FileEntry::path` / `VfsItem::path` field. This is the **only** place the mount prefix appears. It is the full, VFS-absolute, mount-prefixed path of the item from the neutral root (e.g. `personal/Documents/report.txt`), with no leading slash. For a backend mounted at `"/"` the prefix is empty, so the VFS path is byte-identical to the pre-refactor mount-relative path.

3. **Mount prefix** — the `PathBuf` the backend is bound at in `VfsTree.children` (empty for a backend at `"/"`). Sourced from exactly one place: the `VfsTree` mount table. The sync runner reads the same table, so the prefix it stamps into item paths cannot drift from the prefix the router resolves on.

### Path assembly

The sync runner assembles the full VFS path once, on the way in, in `repath_entry`:

```
vfs_path(entry) = join(mount_prefix, parent_vfs_path(entry.parent_id), entry.name)
```

`parent_vfs_path` is looked up from the already-stored `files.path` row. Backend root containers (e.g. `gdrive:root`) resolve to the mount prefix itself. If a parent path is genuinely absent, path assembly fails loudly — a missing parent is a changefeed-ordering bug, not a default.

On the write path (`flush_dirty_files`), the VFS path is stripped back to the native, mount-relative path before calling `backend.upload`. The two helpers `apply_mount_prefix` and `strip_mount_prefix` are strict inverses and the only places the prefix is applied or removed.

The sync runner is not the only producer of item paths. A backend whose `changes()` returns nothing concrete on initial sync (Google Drive returns only its four virtual root views, with all real content fetched lazily) has its tree populated on demand by the WebDAV presenter's `expand_root` / `expand_directory`, which call `backend.list_children` directly. Those expanded children must carry the same mount-prefixed VFS path the sync runner would have stamped, or the presenter renders an href without the mount segment and every `PROPFIND` / `GET` under a non-root mount 404s while the DB-persisted `files.path` desyncs from the cache-manager glob match. So the expansion applies the mount prefix too: `expand_root` resolves the owning mount from the same mount table and sets each child's path to `apply_mount_prefix(prefix, name)`; `expand_directory` joins each child's basename onto the parent item's already-prefixed path. A backend mounted at `"/"` yields the empty prefix, so expanded paths stay byte-identical to the pre-refactor shape.

```rust
struct VfsTree {
    /// The root node — handles paths not covered by any child.
    root: Arc<dyn Backend>,

    /// Sorted list of (path_prefix, backend) bindings.
    /// Sorted longest-prefix-first for correct matching.
    children: Vec<(PathBuf, Arc<dyn Backend>)>,
}

impl VfsTree {
    /// Route a path to the correct backend.
    fn resolve(&self, path: &Path) -> (&Arc<dyn Backend>, PathBuf) {
        // Find the longest matching child prefix
        for (prefix, backend) in &self.children {
            if let Ok(rest) = path.strip_prefix(prefix) {
                return (backend, rest.to_path_buf());
            }
        }
        // No child matches — fall through to root
        (&self.root, path.to_path_buf())
    }

    /// List directory entries, merging backend content with child mount points.
    async fn read_dir(&self, path: &Path) -> Result<Vec<DirEntry>> {
        // 1. Route to the owning backend, capturing the backend-relative path
        //    and the names of any child mounts whose parent is this path.
        let (backend, backend_path, mount_names) = self.resolve_listing(path)?;

        // 2. `Backend::list_children` is contracted on a NATIVE parent id (the
        //    `root` sentinel, or a backend node id such as a Drive folder id) —
        //    never a path. Resolve the backend-relative path to that native id
        //    first: the mount root (empty path) maps to `backend.root_native_id()`;
        //    a sub-path resolves through `backend.metadata(path).id`.
        let native_id = resolve_listing_native_id(backend, &backend_path).await?;
        let children = backend.list_children(&native_id).await?;

        // 3. Inject each child mount-point directory, shadowing a same-named
        //    entry from the parent backend (see Shadowing rules).
        Ok(merge_listing(children, &mount_names))
    }

    /// Move a file, handling cross-backend transfers.
    async fn rename(&self, src: &Path, dst: &Path) -> Result<()> {
        let (src_backend, src_path) = self.resolve(src);
        let (dst_backend, dst_path) = self.resolve(dst);

        if Arc::ptr_eq(src_backend, dst_backend) {
            // Same backend — simple rename
            src_backend.move_entry(&src_path, &dst_path).await
        } else {
            // Cross-backend — download, upload, delete original
            let entry = src_backend.metadata(&src_path).await?;
            let mut data = Vec::new();
            src_backend.download(&entry, &mut data).await?;
            dst_backend.upload(&dst_path, &mut &data[..], &entry.parent_id).await?;
            src_backend.delete(&entry).await?;
            Ok(())
        }
    }
}
```

### Shadowing rules

When a child mount shadows a directory from the parent backend:

| Situation | Behaviour |
|-----------|-----------|
| Child mount point doesn't exist in parent | Child appears as a directory. No conflict. |
| Child mount point exists in parent as empty dir | Child takes over. Parent's empty dir is invisible. |
| Child mount point exists in parent with files | Child takes over. Parent's files are hidden (not deleted). Removing the child reveals them. |
| Nested child shadows another child | Deepest (longest prefix) wins. |

## Platform presenter layer

The engine is platform-agnostic. Each OS provides a presenter that implements this trait:

```rust
#[async_trait]
trait VfsPresenter: Send + Sync {
    /// A file was added or updated in the VFS.
    async fn upsert_item(&self, item: VfsItem) -> Result<()>;

    /// A file or directory was deleted from the VFS.
    async fn delete_item(&self, id: &ItemId) -> Result<()>;

    /// A file's cache state changed (online → cached → pinned).
    async fn update_state(&self, id: &ItemId, state: CacheState) -> Result<()>;

    /// Download a file's contents (on-demand). Returns local path.
    async fn fetch_contents(&self, id: &ItemId) -> Result<PathBuf>;

    /// Evict a file (free up space).
    async fn evict_item(&self, id: &ItemId) -> Result<()>;

    /// Start presenting the VFS at the given mount point.
    async fn start(&self, mount_point: &Path) -> Result<()>;

    /// Stop presenting.
    async fn stop(&self) -> Result<()>;
}
```

### Compile-time selection

```rust
// cascade/src/main.rs

#[cfg(target_os = "macos")]
fn create_presenter(engine: EngineHandle) -> Box<dyn VfsPresenter> {
    if file_provider_available() {
        Box::new(FileProviderPresenter::new(engine))
    } else {
        Box::new(NfsPresenter::new(engine))
    }
}

#[cfg(target_os = "linux")]
fn create_presenter(engine: EngineHandle) -> Box<dyn VfsPresenter> {
    Box::new(NfsPresenter::new(engine))  // FUSE via fuser
}

#[cfg(target_os = "windows")]
fn create_presenter(engine: EngineHandle) -> Box<dyn VfsPresenter> {
    Box::new(ProjFsPresenter::new(mount_point))  // native ProjFS; wired via try_projfs in crates/cascade/src/cli/mount.rs
}
```

### NFS presenter

The NFS presenter runs a server on loopback and mounts it with the NFS client of the OS. It needs no kernel extension.

The mount is always NFSv4.0 (`host_mount`), because NFSv3 has no locks of its own and would look the same to a program that relies on them. There is no fallback to another version: a client or a server without NFSv4 makes the mount fail, and `cascade start` with it. The server answers NFSv3 (RFC 1813) as well, for a client that someone mounts by hand.

What the server exports is a `Volume` (`nfs/volume.rs`), a synchronous interface with paths, attributes and positional reads and writes:

| Volume | Files | `fsync(2)` returns when |
|--------|-------|-------------------------|
| `EngineVolume` | the engine's VFS tree | the backend has the file |
| `DirectoryVolume` | a directory of the host | the drive has the file (`F_FULLFSYNC` on APFS) |
| `CasVolume` | a fabric `CasLeaseStore` | the store has committed the file under the volume's lease |

The NFSv4.0 server (`nfs/v4/`, RFC 7530) keeps this state for its clients:

- **Client IDs and leases.** `SETCLIENTID` and `SETCLIENTID_CONFIRM` make a client known, `RENEW` and every use of its state extend its lease. The opens and locks of a client that lets the lease lapse are released.
- **Opens.** `OPEN` with share reservations, `OPEN_CONFIRM` for a new owner, `OPEN_DOWNGRADE` and `CLOSE`.
- **Byte-range locks.** `LOCK`, `LOCKT`, `LOCKU` and `RELEASE_LOCKOWNER`. `fcntl` and `flock` locks therefore hold between all the mounts of one server.
- **Commits.** `COMMIT` commits the file before it answers with the write verifier, which changes when the server restarts, so that a client sends again what it had not committed. The client of macOS does neither: `fsync(2)` succeeds there when `COMMIT` is refused or its verifier has changed, and fails only when a `WRITE` is refused. On macOS the server therefore makes every `WRITE` durable before it answers (`UnstableWrites::HOST`).

State does not outlive the server: a client that reclaims a lock after a restart is refused.

**Which volumes the host may mount.** A client of NFSv4.0 looks for the changes of others when a program opens or locks a file. That is close-to-open consistency with advisory locks, and nothing more, on every version of macOS and Linux. `SharedAccess::check_host_adoption` refuses a volume whose programs need another host's writes to appear in a file that is already open, or in a `MAP_SHARED` mapping that several hosts write to. Such a workload runs in a guest.

**Volumes of a fabric store.** `NfsStatePresenter` is a fabric `StatePresenter`. The caller first admits a snapshot with its terms: how the programs share it, the lease to write under, and where to mount it. A writable volume goes on from its last commit after a crash, and `quiesce_mount` unmounts it and commits what is left.

**VFS cache modes for NFS:**

The cache mode is the typed `NfsCacheMode` enum (`off`, `minimal`, `full`),
deserialised straight from the export config:

| Mode | On-demand? | Writes? | Disk usage |
|------|-----------|---------|------------|
| `off` | Yes | Read-only | None |
| `minimal` | Yes | Yes | Minimal |
| `full` | No | Yes | High |

`minimal` is the default — on-demand reads, write-capable, minimal disk usage.
Write support keys off the mode rather than a separate flag: an `off` export
refuses every write procedure with `NFS3ERR_ROFS` / `NFS4ERR_ROFS`. A
write-capable export (`minimal` or `full`) implements the full write procedure
set for both NFSv3 and NFSv4:

| Procedure | NFSv3 | NFSv4 op |
|-----------|-------|----------|
| Write data at offset | `WRITE` | `WRITE` |
| Create a regular file | `CREATE` | `OPEN` with `CREATE` flag |
| Create a directory | `MKDIR` | `CREATE` (type NF4DIR) |
| Set file attributes (size, mtime) | `SETATTR` | `SETATTR` |
| Remove a file | `REMOVE` | `REMOVE` |
| Remove a directory | `RMDIR` | `REMOVE` |
| Rename / move | `RENAME` | `RENAME` |
| Flush pending writes | `COMMIT` | `COMMIT` |

All write procedures route through the shared `write` helper module, which
translates them into the same backend operations (`upload`, `update`,
`create_dir`, `delete`, `rename`) as the WebDAV presenter uses. The mode
threads from `NfsServerConfig` through dispatch into both the NFSv3 and NFSv4
procedure handlers.

### FUSE presenter (Linux)

A filesystem implements the crate's own `NodeFs` trait, and one mount path serves it by whichever transport the kernel offers:

- **`io_uring`**, where the kernel is built with `CONFIG_FUSE_IO_URING` and `/sys/module/fuse/parameters/enable_uring` is `Y`. One thread holds a ring entry for every possible processor and answers requests there. Write-back and `RELEASE` requests of a batch are served first. If that thread dies, the connection is aborted, so callers get an error and do not hang.
- **`/dev/fuse`** through the [`fuser`](https://crates.io/crates/fuser) crate otherwise. `fuser` also mounts, negotiates the connection, and receives what the kernel never sends through a ring.

On a read-only mount, a `NodeFs` can name a regular file that holds the content of an open file, and the kernel then reads it without asking the process (`FOPEN_PASSTHROUGH`). That needs `CAP_SYS_ADMIN`, and without it the process serves the reads. A writable mount never does this, because a recall has to see every write.

The VFS tree is mounted read-only, and its reads route to the engine's VFS.

Two more presentations use the same mount path, both serving a directory of the host through `HostTree`:

- **`PosixFusePresenter`** is the `posix-fuse` implementation of the `StatePresenter` trait of `fabric-traits`. It materialises the tree of an artifact from the content store into a staging directory and mounts that. Quiescing a writable presentation unmounts it and then stores its files as a new tree. The staging directory is the only copy of those writes until the store has them, so a session whose writes were not stored cannot be presented again before it is quiesced. `TreePresenter` holds these rules for every kind of mount. The mount refuses to create symbolic links, because the store follows them when it takes a tree in.
- **`AdoptedMount`** mounts a directory that a `HostAdoptionBridge` of `fabric-traits` adopted from the owner of the host. It mounts nothing unless the bridge adopts the directory and agrees to lockstep, and it needs `io_uring`. Changes that the bridge reports are dropped from the kernel's caches, and a preemption signal, or a bridge that fails, unmounts the directory.

No file badges or native placeholder support — CLI provides visibility instead.

### macOS File Provider presenter

See [macOS File Provider extension](#macos-file-provider-extension) below.

### Platform context providers

Conditional rules need platform-specific context. Common trait:

```rust
trait PlatformContext: Send + Sync {
    fn disk_info(&self) -> DiskInfo;
    fn network_info(&self) -> NetworkInfo;
    fn power_info(&self) -> PowerInfo;
    fn device_info(&self) -> DeviceInfo;
}

struct DiskInfo {
    total_bytes: u64,
    free_bytes: u64,
}

struct NetworkInfo {
    if_type: NetworkType,      // Wifi, Ethernet, Cellular, Unknown
    metered: bool,
    bandwidth_bps: Option<u64>,
}

struct PowerInfo {
    source: PowerSource,        // AC, Battery, Unknown
    battery_pct: Option<f64>,
}

struct DeviceInfo {
    id: String,
    name: String,
    tags: Vec<String>,
    arch: String,
    os: String,
}
```

Platform implementations:

| Context | macOS | Linux | Windows |
|---------|-------|-------|---------|
| Disk free/used | `statfs` | `statvfs` | `GetDiskFreeSpaceEx` |
| Network type | `SystemConfiguration.framework` | `/sys/class/net/`, NetworkManager DBus | `NetworkInformation` (WinRT) |
| Metered | `SCNetworkReachability` | NetworkManager metered property | `ConnectionProfile` |
| Power source | `IOPSGetPowerSourceDescription` | `/sys/class/power_supply/` | `GetSystemPowerStatus` |
| Device arch | `std::env::consts::ARCH` | Same | Same |

## `.cascade` config system

A single `.cascade` file in any directory controls ignore rules, pinning, lifecycle policies, cache settings, and P2P behaviour. The client walks from mount root to each directory, layering configs with child-overrides-parent precedence — identical mental model to `.gitignore`.

**Glob anchoring.** Ignore, pin, and max-file-length globs match against an item's full, VFS-absolute, mount-prefixed path — the same `files.path` value the item is stored under (e.g. `personal/Documents/report.txt` for a backend mounted at `personal`). This is the one canonical path the sync runner assembles on the way in, before any rule check sees the item, so the same glob anchoring holds across every backend regardless of where it is mounted. For a backend mounted at `"/"` the prefix is empty, so the matched string is byte-identical to the pre-refactor mount-relative path and existing rules behave unchanged.

### Four formats, one type

| File | Parser |
|------|--------|
| `.cascade` (no extension) | Custom gitignore-style line parser |
| `.cascade.toml` | serde + `toml` crate |
| `.cascade.yaml` | serde + `serde_yaml` crate |
| `.cascade.json` | serde + `serde_json` crate |

All deserialise to:

```rust
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct CascadeConfig {
    #[serde(default)]
    ignore: Vec<IgnoreRule>,

    #[serde(default)]
    lifecycle: Vec<LifecyclePolicy>,

    #[serde(default)]
    pin: Vec<PinRule>,

    #[serde(default)]
    unpin: Vec<PinRule>,

    #[serde(default)]
    cache: Option<CacheConfig>,

    #[serde(default)]
    p2p: Option<P2PConfig>,

    #[serde(default)]
    device: Option<DeviceConfig>,
}

#[derive(Debug, Deserialize)]
struct IgnoreRule {
    pattern: String,
    #[serde(default)]
    negated: bool,
    #[serde(default)]
    dir_only: bool,
    #[serde(default)]
    conditions: Vec<Expression>,
}

#[derive(Debug, Deserialize)]
struct LifecyclePolicy {
    path: String,
    max_age: Option<Duration>,
    max_file_size: Option<u64>,
    #[serde(default)]
    priority: i32,
    #[serde(default)]
    conditions: Vec<Expression>,
    /// Shorthand — equivalent to adding a condition.
    #[serde(default)]
    if_expr: Option<Expression>,
}

#[derive(Debug, Deserialize)]
struct PinRule {
    path: String,
    #[serde(default)]
    conditions: Vec<Expression>,
}

#[derive(Debug, Deserialize)]
struct CacheConfig {
    /// Maximum on-disk cache size, parsed from a human-readable byte string
    /// (`5GB`, `512MiB`). Stored as a byte count; malformed values are
    /// rejected during deserialisation rather than at use.
    #[serde(default)]
    max_size: Option<MaxSize>,
    /// Maximum age a cached file may reach before it is eligible for eviction,
    /// parsed from a human-readable duration (`7d`, `1h30m`). Stored as a
    /// `Duration`; malformed values are rejected during deserialisation.
    #[serde(default)]
    max_age: Option<MaxAge>,
    /// Declared default cache-state posture for the subtree. Absent means the
    /// engine's own default applies.
    #[serde(default)]
    default_state: Option<CacheStatePosture>,
}

/// The default cache-state posture a `.cascade` file may declare. Distinct
/// from the engine's per-file runtime `CacheState`, which also models
/// transient states such as downloading.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CacheStatePosture {
    Pinned,   // keep resident on disk; never evict automatically
    Online,   // keep metadata-only; fetch content on demand
    Auto,     // let lifecycle policies and cache limits decide residency
}
```

`max_size` and `max_age` are typed wrappers (`MaxSize`, `MaxAge`) with custom
serde implementations: they accept the same human-readable strings the
gitignore-style directives use and parse them at config load, so a malformed
`5gigs` is a load-time error rather than a value that misbehaves later. The
size accepts both decimal (`GB`) and binary (`GiB`) units.

### Gitignore-style parser

For `.cascade` files (no extension). Every line is one of:

| Line starts with | Meaning |
|-----------------|---------|
| `#` | Comment — skipped |
| `:[<expr>]` | Open conditional block |
| `:[end]` | Close conditional block |
| `:policy key=value ...` | Scope policy directive |
| `:cache`, `:lifecycle`, `:pin`, `:unpin`, `:p2p` | Not read by this format: a parse error (`ConfigError::DirectiveNotInFormat`) naming `.cascade.toml`, `.cascade.yaml` and `.cascade.json`, which read them |
| any other `:name` | A parse error (`ConfigError::UnknownDirective`) |
| `!pattern` | Negated ignore (un-ignore) |
| blank | Skipped |
| anything else | Ignore pattern (`.gitignore` semantics) |

Directive values are `key=value` pairs. Values support durations (`7d`, `1h`), sizes (`50GB`), strings (quoted or unquoted), booleans, and `if=<expression>`:

```rust
fn parse_gitignore_style(content: &str) -> CascadeConfig {
    let mut config = CascadeConfig::empty();
    let mut condition_stack: Vec<Expression> = vec![];

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some(expr) = trimmed.strip_prefix(":[")
            .and_then(|s| s.strip_suffix("]"))
        {
            condition_stack.push(parse_expression(expr.trim()));
            continue;
        }

        if trimmed == ":[end]" {
            condition_stack.pop();
            continue;
        }

        if let Some(directive) = trimmed.strip_prefix(':') {
            parse_directive(directive.trim(), &condition_stack, &mut config);
            continue;
        }

        // Ignore pattern (standard .gitignore syntax)
        let mut rule = parse_ignore_pattern(trimmed);
        rule.conditions = condition_stack.clone();
        config.ignore.push(rule);
    }

    config
}
```

### Merge semantics — directory walk

The walk from mount root to any directory produces a `ResolvedConfig`:

```rust
struct ResolvedConfig {
    ignores: Vec<IgnoreRule>,
    lifecycle: Vec<LifecyclePolicy>,
    pins: Vec<PinRule>,
    cache: CacheConfig,
    p2p: P2PConfig,
}
```

```rust
impl ResolvedConfig {
    fn resolve(mount_root: &Path, target_dir: &Path, config_loader: &dyn ConfigLoader) -> Self {
        let mut builder = ResolvedConfigBuilder::new();

        for dir in ancestors_between(mount_root, target_dir) {
            if let Some(config) = config_loader.load(dir) {
                builder.apply(config);
            }
        }

        builder.build()
    }
}
```

| Concern | Merge strategy |
|---------|---------------|
| Ignore rules | **Accumulated** — every `.cascade` in the path contributes. `!` negation in a child un-ignores a parent's exclusion |
| Lifecycle policies | **Accumulated, child-first** — evaluated in order, first match wins; parent policies skipped |
| Pin rules | **Accumulated** — `[[pin]]` pins; `[[unpin]]` in a child removes |
| Cache settings | **Nearest-wins** — child overrides parent's scalar values |
| Device config | **Root only** — child configs cannot reidentify the machine |
| P2P settings | **Nearest-wins** for folder-level config; global settings from root |
| Scope policy | **Nearest-wins per key**: a child that sets only `block_size` keeps its parent's `writers` |

### Scope policy

A `[policy]` table (`:policy key=value ...` in the gitignore-style format, with `durability=a,b` as a comma list) decides how writes in a subtree are committed:

| Key | Values | Default | Effect |
|-----|--------|---------|--------|
| `writers` | `any`, `lease` | `any` | `lease`: a commit without a fencing token is refused (`CommitError::FenceRequired`) |
| `conflicts` | `fork`, `reject` | `reject` under `writers = lease`, else `fork` | on a failed precondition, `fork` commits the content as a conflict copy beside the current version; `reject` returns `CommitError::Rejected` and writes nothing |
| `durability` | list of target names | empty (the serving backend) | each named target holds the commit before it returns; a plain backend acknowledges only for itself, a composite backend also for its store children and this node's machine target, and anything else is refused before writing (`CommitError::PolicyUnavailable`) |
| `reads` | `local`, `latest` | `local` | `latest`: a read returns content whose committed version held still while it was read (retried, then an error), and the WebDAV presenter refetches instead of serving its cached copy. "Latest" is the newest version the serving target holds: through a composite, only its authority child (the P2P member, else the first fast store) serves the read, the child whose version `committed_version` reports, so a store child's older copy is never returned; a commit made on another machine that this node's P2P member has not yet received is not seen |
| `block_size` | a size such as `64KiB` | the block store's adaptive size | P2P rows record it and peers fetch and range-read by it; at most 8 MiB, half the frame body limit |
| `class` | `sync`, `volume` | `sync` | `volume` parses but the class is disabled until positional writes, durable flush and fencing on every target pass the volume acceptance gate: writing a `.cascade` that sets it through a mount, the API or the CLI is refused, `cascade config-validate` fails on it, and in a scope configured some other way every read and write through those routes is refused other than of its `.cascade` files |
| `min_copies` | a number, at least 1 | 1 | store targets that must hold each block: that many complete copies, or as many holders of every block when no target has room for the whole file |
| `min_zones` | a number, at least 1 | 1 | distinct `zone`s the complete copies must span; must not exceed `max_copies`. A target with no `zone` adds none towards it |
| `max_copies` | a number, at least 1 | unbounded | the most store targets placement names; `min_copies` and the size of `must_hold` must not exceed it, checked on the resolved walk so a child can set one bound and inherit the other |
| `must_hold` | list of target names | empty | targets that hold a complete copy whatever the ranking says; must be declared stores; a nearer list replaces the inherited one |

Every key is nearest-wins on its own, list keys included: a child's `must_hold=` (empty) drops its parent's required target rather than adding to it.

### Replication targets and placement

The root `.cascade` declares the targets (`[[target]]`, or `:target key=value ...`): `name`, `class` (`fast`, `slow`, `archive`; default `fast`), `role` (`store` or `cache`; default `store`), optional `zone`, optional `capacity` (a size) and, for a machine, its P2P `device` id. Targets are root-only, like `[device]`: they describe the fleet, so a nested file's `[[target]]` is never merged in.

`replication::place` names the store targets that hold a file whole: `must_hold` first (still named while down, and counted as a shortfall), then live stores with room for the file in rendezvous order (SHA-256 of the path and target name), one per zone before a second in any. Where `min_zones` asks for more zones than that reaches, targets that add one are named too, up to `max_copies`; a zone no live target can give is a shortfall, never met by a further copy in a zone already held. A file whose verified copies span too few zones counts as under-replicated, keeps the copies it has and gains one in each missing zone. Caches are never named. Every node computes the same placement from the same inputs, so no coordinator is needed and removing a target moves only the files it held.

**A target with no declared `zone` takes one from the local link.** Each machine records the trusted devices whose LAN announcements it hears, and each placement pass asks every connected machine for that list (the `sites` capability domain). Machines joined by hearing, either way round, are one site; a site takes the least zone declared among its targets, so one link never counts as two, and otherwise a name from its least device id. A machine that stops answering, or cannot tell, keeps its last report and so its zone; a machine cannot tell until it has listened for as long as it remembers a device, so a restart does not read as a move. A machine that has never reported and that no other hears has no zone and adds none towards `min_zones`, and so does a store with no device. When nothing is declared and every machine shares one link, no zones are inferred, so placement is unchanged. A machine whose network drops multicast hears nobody and reads as a site of its own, so declare its `zone` where that matters. The status reports each target's zone as `zones`.

**Placement is weighted by free space.** Each store target has a weight: a machine target's stored plus free bytes as that machine measures them (this node reads its own disk, a connected peer is asked over the `budget` capability domain of [`node-protocol.md`](node-protocol.md), which only a peer that may read the folder is answered), rounded down to its top three bits so a drifting figure does not move files; a target with no device weighs its declared `capacity`. A file's copies are then sampled so each target's chance of holding it is `need * weight / total`, capped at one for a target over its share, the rest spread by weight; targets in one zone are a unit weighing the sum of their members, so a zone's chance follows its weight and no two copies share a zone while there are zones left. A `capacity` only caps use. A target's room for a file is what its disk has free, less 40 MiB kept for blocks in flight and index rows, and no more than its `capacity` leaves beside what it stores; the bytes of the file it already has count as room, so the answer does not change while it fetches the rest, and what the files placed earlier in the pass are owed does not. A target with no room for the file is passed over. A cloud store's room is its `capacity` less the files found on it. Placement falls back to the unweighted ranking when every weight is equal or any live store target has none, which is while a machine has never answered; a machine that misses one answer keeps its last measured weight. A file whose verified copies already meet what its policy wants keeps exactly those, so a weight crossing a band edge, or two nodes reading figures at different moments, never adds a copy for it; a new file placed by two nodes that straddle an edge at the same moment can end with one copy more than wanted, never fewer. The weights each pass used are in the replication status as `budgets`. Reading a file back from a host that does not hold it places a copy there, so a run measuring placement counts holders before it reads files back.

**A file too few targets have room for is placed by block range** (`replication::place_ranges`), so neither the largest disk nor the largest file sets a limit. Its blocks are cut into at most 1,024 equal ranges, by the file's row alone, and each range is placed as a small file is: by weight, one zone before a second in any, with `min_copies` and `min_zones` holding for every range. Where a target so named is full the range goes to the one with the most room, and where all that could take it are full another range is moved out of its way, so every copy the targets can hold between them is placed; where they cannot hold them all, every range gets its first copy before any gets a second, and the file counts as under-replicated. A target with room for the whole file still takes it whole and counts for every range. Ranges with their copies stay where they are: when a holder goes, only its ranges are placed again. Only machine targets take ranges, and only those that speak the `block_maps` domain, since a part no one can verify is not a copy; a cloud store holds a file whole or not at all, and so does a `must_hold` target, which belongs on a cloud store or a host large enough: a machine without room for the file stays named, fetches nothing and counts as a shortfall, and the policy's copies are made without it. A file goes back to whole copies when enough targets have room for it again and its ranges are short of copies.

The composite backend (`crates/backend-composite`) applies it. Its children are at most one P2P backend (the node's member of the mesh, through which machine targets are reached) and any whole-object stores, each a declared target of its own name. A placement pass on each node fetches every block of the files placement names its own machine target for (merged rows are prefetched by policy, not for every row), or its ranges of a file placed by them, has the first live named machine copy each file to named store children that lack it (reading what it lacks of a split file from the other holders), and has a cache target over its `capacity` drop the blocks of its least recently read files, keeping any block whose verified copies elsewhere are below `min_copies` or `min_zones`. A machine checks that it has room for its share before it fetches any of it, and a store target never drops what it holds. A copy counts only when it is verified: this node's own blocks read from its store, a store child's copy read from the child, and another machine's copy once that machine has answered the holdings exchange (`HoldingsRequest` / `HoldingsResponse`, the `holdings` capability domain of [`node-protocol.md`](node-protocol.md)) with every block of the version this node holds. A machine that has some of the blocks is asked which (`BlockMapRequest` / `BlockMapResponse`, the `block_maps` domain), and is a verified holder of the ranges it has all of; a file is met when its range with the fewest holders has `min_copies`. A file short of copies that may be spread this way is asked of every connected store. Each confirmation of a complete copy is recorded in the P2P index against that version, so it survives a restart and is not asked again until the file changes. A cache's blocks are never counted. Each answer also carries the peer's count of blocks fetched since it started; a named machine lacking blocks it is named for whose count does not move for `IDLE_PASSES_BEFORE_PROMOTION` consecutive passes (or that reports an error fetching a file on as many passes, or cannot answer at all, as a peer that predates the exchange cannot) is treated as down for those files, so placement names the next-ranked target, which fetches them; the stalled machine is asked again with exponential backoff and is named again once it confirms or moves. Each pass's counts (files, files meeting `min_copies`, how many files are under-replicated, the first 1,000 of those by path with the fewest copies any block has, their verified and pending holders and their causes, stalled targets, promoted files, files placed by range) are kept as the backend's `replication_status`, served by the `folder.replication` capability, and logged when the number of under-replicated files changes. Writes land on the P2P child (or the first fast store child) and then on every `durability` target, through each child's conditional commit; reads go to the fastest child holding the file, and block fetches go to machine targets fastest class first, after the peer the P2P child knows holds the file (see below). The change feed merges every child's under one cursor, a JSON map of child name to child cursor, reporting each path once.

### Block-level status

The P2P child fetches a file's missing blocks with a window of requests in flight, bounded by bytes (one block of the largest block size, across every file, so a full window asks no link for more per request timeout than one largest block did) and yielded in block order. Each request goes first to the peer that last supplied a block of the file, else to the peer that sent the file's row; until a peer has supplied one, the first missing block is asked of the peers one at a time while the rest of the window waits. A peer that fails a block is asked last for the rest of the file, the block is asked of every other connected peer before the read fails, and a block two readers want at once is requested once. Of a file spread over several holders each block is asked first of a peer whose block map has it.

A fetched block is kept while there is room and handed to the reader either way, so a host reads a file larger than its disk. A machine that is a store target keeps what a read fetched only when it has room for the whole file: part of a file too large for it would take the room placement counts on. A losing version in a conflict that a host has no room for is not fetched there; its conflict copy is written once the connected peers hold every block of it between them.

`Backend::path_holdings` answers which blocks of a path each holder has (complete, pending or streaming, the missing block indexes and the version described), from indexes and block stores rather than by reading the file. A block-storing backend implements `holdings::BlockHolder`; a whole-object store reports one block, held when the path exists. A composite also reports `required_copies`, and `degraded` when some block has fewer copies (`PathHoldings::fewest_copies`), which counts holders of parts of a file for the blocks they have. A write lands whole on the machine that makes it before placement spreads it, so that machine needs room for the file; and a file's row, which carries a 32-byte hash per block, has to fit one 16 MiB index frame, so the largest file is about 524,000 blocks: raise `block_size` for one beyond 500 GB. The daemon serves it as the `folder.holdings` capability (`status:read`).

**Mounts follow the policy.** The daemon wraps every backend it mounts in a `ScopedBackend`, which reads the `.cascade` files stored in that backend along each path (a composite instead reads the tree at its `config_root`, the same tree its placement and `durability` use, so one policy governs the whole composite; its children are built unwrapped, since a wrapper around a child would hold none of the leases taken on the composite) (cached for `POLICY_CACHE_TTL`; a `.cascade` written through the node applies at once; one that cannot be read or parsed fails the operation rather than defaulting to `writers = any`). In a `writers = lease` scope every presenter write, delete, move and new directory is refused with `CommitError::FenceRequired` (WebDAV `423 Locked`, NFS `ACCES`) unless the node holds a lease covering the path (`ScopedBackend::hold_lease`), in which case the write is committed under that fence with the path's current version as its precondition. A scope that sets `block_size` commits mount writes so the size applies; a `class = volume` scope refuses every read and write but those of its own `.cascade` files, so the setting can still be removed through the mount, and a `.cascade` setting `class = volume` is refused when written. Blocks a P2P peer requests are served from the block store, below this wrapper.

`conflicts = reject` acts at commit time only: a row a peer sends is merged as before, since it was already accepted where it was written.

The config walk crosses backend boundaries — a `.cascade` at the mount root applies to `Work/` even though that subtree is served by a different backend.

### Coexistence in one directory

If multiple `.cascade*` files exist in the same directory:

1. All are loaded — not an error.
2. Merged in deterministic order: gitignore-style → TOML → YAML → JSON.
3. Scalar settings (cache, P2P) use last-writer-wins (JSON overrides TOML).
4. Ignore/lifecycle/pin rules are accumulated from all sources.

## Expression language

Conditional rules use a small expression language evaluated against a context struct.

### Grammar

```
expression := or_expr
or_expr    := and_expr ("||" and_expr)*
and_expr   := primary ("&&" primary)*
primary    := comparison | "(" expression ")" | "!" primary
comparison := operand operator operand
operator   := "==" | "!=" | "<" | "<=" | ">" | ">=" | "matches" | "in" | "contains"
operand    := identifier | literal
literal    := string | integer | duration | size | boolean | percentage
```

Defined as a PEG grammar for `pest`:

```pest
// expr/src/grammar.pest

expression = { or_expr }
or_expr    = { and_expr ~ ("||" ~ and_expr)* }
and_expr   = { primary ~ ("&&" ~ primary)* }
primary    = { comparison | "(" ~ expression ~ ")" | "!" ~ primary }
comparison = { operand ~ operator ~ operand }

operator   = { "matches" | "contains" | "in" | "<=" | ">=" | "!=" | "==" | "<" | ">" }

operand    = { literal | identifier }
identifier = { ASCII_ALPHA_UPPER ~ (ASCII_ALPHANUMERIC | "." | "_")* }

literal    = { duration | percentage | size_bytes | boolean | string | integer }
duration   = { integer ~ ("ms" | "s" | "m" | "h" | "d" | "w" | "M" | "y") }
percentage = { integer ~ "%" }
size_bytes = { integer ~ ("B" | "KB" | "MB" | "GB" | "TB") }
boolean    = { "true" | "false" }
string     = { "\"" ~ (!"\"" ~ ANY)* ~ "\"" }
integer    = { ASCII_DIGIT+ }
```

### Evaluation context

```rust
struct EvalContext {
    file: FileContext,
    device: DeviceContext,
    disk: DiskContext,
    network: NetworkContext,
    power: PowerContext,
    time: TimeContext,
    peer: PeerContext,
}

struct FileContext {
    size: u64,
    mime: String,
    ext: String,
    name: String,
    modified: DateTime<Utc>,
    owner: String,
    shared: bool,
    starred: bool,
    dirty: bool,
    cached: bool,
    pinned: bool,
}

impl FileContext {
    fn age(&self) -> Duration { Utc::now() - self.modified }
    fn year(&self) -> i32 { self.modified.year() }
}

struct TimeContext {
    now: DateTime<Utc>,
}

impl TimeContext {
    fn hour(&self) -> u32 { self.now.hour() }
    fn is_weekday(&self) -> bool { self.now.weekday().number_from_monday() <= 5 }
}

struct PeerContext {
    online_count: usize,
    peers_with_file: usize,
}
```

### Predicate reference

| Category | Predicates |
|----------|-----------|
| File | `file.size`, `file.mime`, `file.ext`, `file.age`, `file.year`, `file.owner`, `file.shared`, `file.starred`, `file.dirty`, `file.cached`, `file.pinned` |
| Device | `device.id`, `device.name`, `device.tag`, `device.arch`, `device.os` |
| Environment | `disk.free`, `disk.used`, `network.type`, `network.metered`, `network.bandwidth`, `power.source`, `time.hour`, `time.day` |
| Peer | `peer.has_file`, `peer.online`, `peer.count` |

## Cache manager

### States

| State | On disk | Offline | On first open |
|-------|---------|---------|---------------|
| `Online` | Metadata only | No | Downloads then opens |
| `Cached` | Full file | Yes | Opens immediately |
| `Pinned` | Full file, never evicted | Yes | Opens immediately |

### Background worker

Runs on a configurable interval (default: 5 minutes). Each tick:

1. **Scan pinned paths** — ensure everything under a pinned directory is fully cached. Queue downloads for any that aren't.
2. **Check max size** — if total cache exceeds `cache.max_size`, evict the least-recently-accessed non-pinned files until under the limit.
3. **Check max age** — evict any non-pinned file where `last_access + max_age < now`, subject to matching lifecycle policy conditions.
4. **Upload dirty files** — push any locally-modified files back to the backend.
5. **Sync remote changes** — poll backend's `changes()` API and reconcile.

Eviction is always LRU among non-pinned files. Pinned files are only removed by explicit `unpin`.

### Lifecycle policy evaluation

```rust
impl CacheManager {
    fn eviction_candidates(&self, ctx: &EvalContext) -> Vec<FileEntry> {
        let policies = self.policies_sorted_by_priority();  // child-first
        let mut candidates = vec![];

        for file in self.cached_files() {
            if file.pinned { continue; }

            let file_ctx = EvalContext::for_file(&file, ctx);

            // Find the first matching policy (child-first evaluation)
            let policy = policies.iter().find(|p| {
                p.path.matches(&file.path)
                    && p.conditions.iter().all(|c| c.evaluate(&file_ctx))
            });

            if let Some(p) = policy {
                if self.should_evict(&file, p) {
                    candidates.push(file);
                }
            }
        }

        candidates.sort_by_key(|f| f.last_access);  // LRU first
        candidates
    }
}
```

## P2P engine

### Block Exchange Protocol (BEP)

Based on [Syncthing's BEP v1](https://docs.syncthing.net/specs/bep-v1.html). Messages:

| Message | Purpose |
|---------|---------|
| `ClusterConfig` | Exchange folder list and configuration on connect |
| `Index` | Announce which files and blocks you have |
| `IndexUpdate` | Incremental update when files change |
| `Request` | Ask a peer for a specific block |
| `Response` | Send the block data |
| `Ping` / `Close` | Keepalive and teardown |

All messages are XDR-encoded (re-use the XDR codec from the NFS presenter).

### Block store

```rust
struct FileBlocks {
    file_id: ItemId,
    size: u64,
    block_size: u32,        // typically 128KB, adaptive for large files
    blocks: Vec<BlockHash>,
}

struct BlockHash([u8; 32]);  // SHA-256

impl BlockStore {
    /// Split a file into blocks, hash each, store the index.
    fn index_file(&mut self, path: &Path) -> Result<FileBlocks>;

    /// Reassemble a file from blocks.
    fn reassemble(&self, blocks: &FileBlocks, output: &Path) -> Result<()>;

    /// Return the list of block hashes for a file.
    fn get_blocks(&self, file_id: &ItemId) -> Option<&FileBlocks>;

    /// Return the data for a single block.
    fn get_block(&self, hash: &BlockHash) -> Option<&[u8]>;
}
```

Block size is adaptive unless a scope policy sets `block_size`:
- Files under 250MB: 128KB blocks
- Files 250MB–1GB: 512KB blocks
- Files over 1GB: 1MB blocks

A row written with a policy block size records it (the adaptive size is recorded as none) and sends it in `FileInfo.block_size`; block fetches and range reads use the row's size.

### P2P as layer, not backend

P2P sits between the VFS and the cache. The sync router decides:

- **Read a file**: check local cache → if miss, check P2P peers (LAN) → if miss, download from cloud backend.
- **Write a file**: write to local cache → upload to cloud backend → announce new blocks to P2P peers.
- **P2P-only folder** (no cloud backend): same flow, minus the cloud backend. All devices are equal.

Cloud remains the authority for cloud-backed folders. P2P is an optimisation for block transfer.

### Peer discovery

Discovery turns a peer's device ID into a set of reachable [candidates](#nat-traversal). Each mechanism implements the `Discovery` trait and is composed behind `DiscoveryService`, which fans every source out concurrently, deduplicates the union by `(address, kind)`, and orders the survivors by descending RFC 8445 priority. The engine depends only on the trait, never on a concrete source. The sources live under `crates/backend-p2p/src/discovery/`:

| Source | Module | How | Needs an operated server? |
|--------|--------|-----|---------------------------|
| LAN multicast | `lan.rs` | UDP multicast group on port 21027 | No — serverless, zero config |
| Introducer gossip | `gossip.rs` | Reads the `PeerBook` that introducer gossip fills, so peers learned transitively through trusted devices surface without any directory | No — serverless |
| Announce server | `announce.rs` | A rendezvous directory: a device registers its signed candidate set keyed by device ID (`POST <base>/announce/<id>`), any other device looks it up (`GET <base>/announce/<id>`) | Yes — an operated announce endpoint |
| DHT | `dht.rs` | Stores the same signed candidate set in the BitTorrent Mainline DHT as a BEP44 mutable item, keyed by an ed25519 keypair derived deterministically from the device ID | No — serverless, but uses the public DHT |

LAN multicast and gossip cover peers that share a network segment or a trust path; neither reaches two devices that have never met and sit on different networks. The announce server closes that gap. It stores and serves only candidate sets — it never carries payload traffic — so a looker-up connects directly (or via a relay) using the connectivity stack once it holds the candidates.

The DHT fills the same "find an unknown peer" role serverlessly, after Syncthing's global-discovery model. Rather than holding the candidate set on an operated directory, a device publishes it into the BitTorrent Mainline DHT as a BEP44 mutable item. BEP44 addresses a mutable item by `SHA-1(public_key || salt)`, so the rendezvous only works if both ends derive the same writer keypair: `DhtKey::from_device_id` seeds an ed25519 keypair from a domain-separated hash of the device ID, so the announcer and the looker-up independently compute the identical BEP44 target with no shared secret and no per-node persisted key. `DhtDiscovery` is generic over a `DhtNode` put/get contract — exercised against an in-memory node in tests — and `MainlineDht` is the live node, over the `mainline` crate, which pulls in the ed25519 BEP44 signing stack.

The live node is productionised. Out of the box it bootstraps against `DEFAULT_DHT_BOOTSTRAP_NODES` — the public Mainline-DHT routers the wider BitTorrent ecosystem joins against (the `mainline` crate's own default set) — so the DHT is usable without configuring anything. An operator who wants to pin their own swarm sets `dht_bootstrap_nodes` in the backend config; an explicit empty list falls back to the public default rather than starting isolated, and any other value is handed verbatim to the node's bootstrap as already-resolved addresses. `MainlineDht::open` is a blocking constructor — it resolves the bootstrap host:port set with synchronous `getaddrinfo` and binds the DHT UDP socket on the calling thread — so the backend opens it off the tokio runtime via `spawn_blocking`, keeping a slow or unreachable resolver from stalling a worker. Published candidate sets are soft state — a BEP44 mutable item is dropped if a storing node has not seen it refreshed within roughly the BEP44 expiry window (the de-facto two-hour figure BEP5 also uses) — so a device republishes on a cadence derived from that estimate rather than a hand-picked number: `DHT_REPUBLISH_INTERVAL` is half the expiry window, refreshing twice per window so one missed tick still leaves the previous value live. A lookup that overruns `DHT_RESOLVE_TIMEOUT` is reported as a clean absence (a typed `DhtGetOutcome::TimedOut` distinct from `NotFound`) — the same not-found every discovery source can return — so a slow DHT never wedges the management-plane dial waiting on it, and the timeout is logged distinctly from a real not-found. CI exercises the live path against an ephemeral in-process `mainline::Testnet` — a small swarm of DHT nodes on local UDP sockets — covering put/get round-trips and republish supersession without touching the public network; the same job re-lints the feature-gated live test code so a regression there fails before any swarm is bootstrapped.

#### Self-certifying candidate sets

The announce server and the DHT are both blind, untrusted directories — neither is asked to vouch for what it stores. An announced candidate set is signed by the announcing device and carries its own proof, so the carrier is a dumb pipe and the looking-up client does the verifying. A `SignedCandidates` envelope binds the candidate set, the claimed device ID, and an expiry, signed over a canonical field-by-field byte encoding rather than JSON, so the signature does not depend on serialiser whitespace or key ordering. The signing module (`discovery/signing.rs`) is the single signing-and-verification home shared by both sources, and the key is the same device-ID-derived ed25519 keypair the DHT BEP44 path already signs with — one seed-to-keypair site feeds both the announce path and the DHT live node's `MutableItem` signing, so the two transports cannot drift onto different keys. No new crypto, no second key.

Verification derives the verifying key from the device ID being resolved — the envelope carries no public key — so a set signed by device A only verifies when resolved as A. The claimed ID must match the resolved ID, the signature must verify against the canonical bytes, and the expiry must be unexpired; any failure is a hard, logged rejection, never a panic and never a silent acceptance. `AnnounceDiscovery` and `DhtDiscovery` both verify on read through that shared path. The DHT stores the same envelope and re-signs the set after the byte-budget trim so the signature always covers exactly the stored bytes; the relay-server announce directory stores and serves the opaque blob verbatim and never inspects it.

The guarantee is deliberately bounded. Because the verifying key is derivable from the public device ID (itself a hash of the TLS certificate exchanged on every handshake), so is the signing key — anyone who knows the ID can re-derive the keypair and mint a valid envelope. The construction therefore resists substitution, relabelling, single-ID tampering, and replay, but it is not forgery- or MITM-resistant against a party that already knows the ID. The authenticated TLS handshake is the connect-time backstop: a forged candidate set at most points at the wrong address, and the connection is given up for any peer whose certificate does not hash to the expected ID. Binding the signature to the TLS private key instead would break the ID-derivable-verifying-key property the rendezvous depends on, so the weaker guarantee is the documented limitation.

#### Deployment

The relay server (`crates/relay-server/`) and the announce directory share the same announce wire contract but have different operational shapes. The relay carries live tunnelled traffic and must be an always-on host. The announce directory only stores and serves short-lived signed blobs and holds nothing between requests, so it can run as a stateless Cloudflare Worker (`workers/announce/`, workers-rs). Soft state lives in a Workers KV namespace with an `expiration_ttl` matching the republish cadence; announcers republish, so KV losing an entry costs nothing. The Worker authenticates writers with the shared HMAC bound to the device ID and the exact request body, and bounds request size and candidate count, rejecting oversized or malformed input loudly — storing a blob does not require trusting it, since the signature makes the envelope self-certifying for the looking-up client. The routing, HMAC auth, size-bound, and blob round-trip logic live in `cascade-announce-wire` and are unit-tested on the native target against an in-memory store; the Worker crate is thin wasm-only glue mapping `worker::Request` onto the handler and a KV namespace onto the blob-store contract.

### Exposure posture

How far a device reaches out for peers is governed by a single `DiscoveryReach`
posture rather than a scatter of independent `enable_*` flags. The posture names
an *intent* — the furthest exposure level the operator is comfortable with — and
each discovery and traversal source self-activates when the posture permits its
level **and** the source has what it needs to run. The server lists
(`stun_servers`, `announce_servers`, `relay_endpoints`) and the DHT
configuration say *where to point* a source; the posture decides *whether* it
runs.

| Posture | Reaches | LAN multicast | Gossip · hole punch · peer relay | Global directory (DHT, announce) |
|---------|---------|:---:|:---:|:---:|
| `lan-only` | Local segment only | yes | no | no |
| `private` (default) | Trusted private mesh | yes | yes | no |
| `public` | Open to the wider internet | yes | yes | yes |

The levels nest — `LanOnly` ⊂ `Private` ⊂ `Public` — so each permits everything
the level below does plus its own additions. `Private` is the default: a trusted
mesh with LAN discovery, introducer gossip, NAT hole punching, and peer relaying,
but no publication to any global directory. A device at `Private` is discoverable
only by peers it already shares a segment, an introducer, or a relay with.

Global publication is opt-in: only `Public` lets a device publish to and query
the Mainline DHT and any configured announce servers, so never-met peers can
resolve it by device id for zero-config WAN discovery. The default never opts a
node into that — moving to `Public` is a deliberate choice.

Self-activation means a permitted source still stays idle until it can actually
work. LAN multicast is permitted at every posture (LAN is the floor) but only
runs once a `listen_addr` is bound — without an inbound port a discovered peer
would have nothing to dial. The DHT carries its bootstrap set always (an empty
set falls back to the `mainline` crate's built-in public bootstrap nodes), so an
empty bootstrap list means "use the public set", never "DHT disabled" —
disabling the DHT is the `lan-only`/`private` posture, not the absence of
config. Announce servers and peer relay endpoints are likewise contacted only
when the posture permits and a server is configured.

### Device identity

Each device generates a TLS certificate on first run. The device ID is the SHA-256 of the certificate, encoded as a base32 string (same as Syncthing). Every P2P session is encrypted between its two ends and has proved the peer's device ID before it starts, whichever way it goes, so grants, restrictions, group membership and management authority mean the same on each:

- **Direct** — mutual TLS 1.3 over TCP (`connection.rs`). Each end hashes the certificate the handshake proved the other to hold, and closes the connection to an unapproved device before a byte of the session is exchanged.
- **Relayed** (operated relay or volunteering peer) — a [wire-mesh](https://github.com/ExaDev/wire-mesh) secure channel through the relay, carrying the session as one flow-controlled stream (`crates/backend-p2p/src/sealed.rs`). Each end sends its certificate, which has to hash to the expected device ID, and the channel is mutual TLS 1.3 between those two certificates' keys. The relay sees the two certificates, sizes and timing, and neither content nor file names. An unsealed frame is dropped, so a relay cannot strip the protection. When the two ends find a direct path, the session's traffic moves to it: QUIC between the same two keys, carrying the same sealed frames.

The TLS and QUIC transports are wire-mesh's (`wire-mesh-tokio`), whose only key exchange is X25519MLKEM768.

A relayed session gives way to a direct one and never takes one's place.

### NAT traversal

Once discovery yields candidates, the connectivity ladder climbs from the cheapest, fully serverless path to the most operationally heavy, stopping at the first rung that works:

1. **LAN multicast** — devices on the same segment find and dial each other directly. Serverless.
2. **Static / gossip candidates** — addresses configured statically or learned through introducer gossip, dialled directly. Serverless.
3. **Observed (server-reflexive) direct** — a STUN binding request (`nat.rs`, RFC 5389; full NAT-type classification via the RFC 5780 two-server probe) reveals the device's externally observed mapping, advertised as a server-reflexive candidate so a peer can dial the mapping directly. STUN is a query-only echo, not a relay — but it is an operated endpoint.
4. **Hole punch** — a session that starts through a relay, of either kind below, at once looks for a direct path past both NATs and moves to the one it finds ([`nat-hole-punching.md`](nat-hole-punching.md)). The two ends coordinate through the session itself. Serverless with a volunteering peer, which carries the session's start and answers STUN beside its listener.
5. **Peer relay** — an `Open`- or `FullCone`-typed device whose volunteer policy permits it advertises itself as a relay (`BepMessage::RelayOffer`); a stuck pair bridges through it (`BepMessage::RelayConnect`, `RelayRoute::Peer`). Serverless — the relay is just another participating device.
6. **Operated relay** — last resort. Traffic tunnels through a configured relay server (`relay.rs`, `RelayRoute::Operated`) as a blind byte-pipe: the two ends seal the session *through* the tunnel, so the operator sees only opaque ciphertext. They meet in a relay session named by a hash of both device IDs and the folder, so both must use the same relay. This is the one rung that requires a dedicated operated server (`crates/relay-server/`).

`decide_connectivity` (`traversal.rs`) picks between dialling and a relay from the local and remote NAT types and the remote's advertised candidates, preferring a volunteering peer relay over an operated one. So the only rungs that depend on an operated server are the optional announce-server discovery source, the STUN endpoint used to classify a device's own NAT, and the operated-relay fallback; everything else — LAN multicast, static/gossip candidates, hole punching, and peer relays — is fully serverless.

The daemon keeps a session to each configured peer by dialling it directly and, while that fails, meeting it at the first configured operated relay that answers. It goes on trying the direct dial, which replaces the relayed session once it works.

The [`stun-rs`](https://crates.io/crates/stun-rs) crate handles STUN binding requests.

The connectivity ladder is exercised end to end on Linux network namespaces. The `nat-integration` CI job (`.github/workflows/ci.yml`, behind the `nat-integration` cargo feature) builds the test binaries without privilege, then runs them under `sudo` for `CAP_NET_ADMIN`. The `nat_integration` test drives the operated-relay rung; the `serverless_rungs` test proves the fully serverless rungs with no operated servers of any kind — two pairs that meet through a third, open peer: behind cone NATs the session moves to a punched path, and behind symmetric NATs it stays on the relay. A block crosses each.

## State database

A file's id is `<backend>:<native id>`. Where the native id is a path (local, S3, P2P and composite), an entry called `root` at the top would take the id the root container is known by (`<backend>:root`), so it takes `/root`, which no relative path is. Upgrading a database that recorded one under the root's id drops that backend's rows and sync cursor, keeping edits not yet uploaded, and the next sync rebuilds them.

SQLite, stored at `~/.config/cascade/state.db`:

```sql
CREATE TABLE files (
    id            TEXT PRIMARY KEY,        -- ItemId: "{backend_id}:{native_id}"
    backend_id    TEXT NOT NULL,
    path          TEXT UNIQUE NOT NULL,     -- full, mount-prefixed VFS path from the neutral root
    parent_id     TEXT,
    name          TEXT NOT NULL,
    is_dir        BOOLEAN NOT NULL,
    size          INTEGER,
    mime_type     TEXT,
    mod_time      INTEGER,                 -- Unix timestamp (epoch seconds)
    remote_hash   TEXT,                     -- backend-provided hash (MD5, ETag, etc.)
    local_hash    TEXT,                     -- computed SHA-256 after local changes

    cache_state   TEXT NOT NULL DEFAULT 'online',
    provenance    TEXT NOT NULL DEFAULT 'cloud',
    disk_path     TEXT,                     -- for local/synced provenance
    local_path    TEXT,                     -- path in cache directory
    cached_at     INTEGER,
    last_access   INTEGER,
    dirty         BOOLEAN NOT NULL DEFAULT FALSE,
    synced_at     INTEGER,

    FOREIGN KEY (backend_id) REFERENCES backends(id)
);

CREATE INDEX idx_files_path ON files(path);
CREATE INDEX idx_files_backend ON files(backend_id);
CREATE INDEX idx_files_cache_state ON files(cache_state);
CREATE INDEX idx_files_last_access ON files(last_access);
CREATE INDEX idx_files_parent ON files(parent_id, name);
CREATE INDEX idx_files_dirty ON files(dirty) WHERE dirty = TRUE;

CREATE TABLE backends (
    id            TEXT PRIMARY KEY,
    backend_type  TEXT NOT NULL,            -- "gdrive", "s3", "webdav", etc.
    display_name  TEXT NOT NULL,
    mount_path    TEXT,                     -- relative path prefix in VFS
    config        TEXT                      -- JSON blob of backend-specific config
);

CREATE TABLE pin_rules (
    id            INTEGER PRIMARY KEY,
    path_glob     TEXT NOT NULL,
    recursive     BOOLEAN NOT NULL DEFAULT TRUE,
    conditions    TEXT                      -- serialised expression list
);

CREATE UNIQUE INDEX idx_pin_rules_path ON pin_rules(path_glob);

CREATE TABLE lifecycle_policies (
    id            INTEGER PRIMARY KEY,
    path_glob     TEXT NOT NULL,
    max_age       INTEGER,                 -- seconds, NULL = no limit
    max_file_size INTEGER,                 -- bytes, NULL = no limit
    priority      INTEGER NOT NULL DEFAULT 0,
    conditions    TEXT                      -- serialised expression list
);

CREATE INDEX idx_lifecycle_priority ON lifecycle_policies(priority DESC);

CREATE TABLE config_cache (
    dir_path      TEXT PRIMARY KEY,         -- directory containing the .cascade
    modified_at   INTEGER,                  -- mtime of the .cascade file
    config        TEXT NOT NULL             -- serialised CascadeConfig
);

CREATE TABLE sync_cursors (
    backend_id    TEXT PRIMARY KEY,
    cursor        TEXT NOT NULL
);

CREATE TABLE p2p_peers (
    device_id     TEXT PRIMARY KEY,
    name          TEXT,
    addresses     TEXT,                     -- JSON array of "tcp://host:port"
    last_seen     INTEGER,
    online        BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE p2p_block_index (
    file_id       TEXT NOT NULL,
    block_index   INTEGER NOT NULL,
    block_hash    BLOB NOT NULL,            -- SHA-256 (32 bytes)
    PRIMARY KEY (file_id, block_index)
);

CREATE INDEX idx_block_hash ON p2p_block_index(block_hash);

-- Receive-only conflict quarantine. A write-denied peer's proposed file rows
-- (a peer we will not accept writes from under a directional data:read-only or
-- no-share posture) are kept here as flagged local additions rather than merged
-- into the authoritative index or silently discarded. Surfaced to the operator
-- as "N rejected local additions from <peer>"; a newer proposal for a path
-- replaces the older one, keeping the table bounded.
CREATE TABLE data_receive_quarantine (
    folder_id     TEXT NOT NULL,
    peer_device   TEXT NOT NULL,
    path          TEXT NOT NULL,
    file_json     TEXT NOT NULL,            -- serialised proposed FileInfo
    observed_at   INTEGER NOT NULL,         -- Unix seconds when observed
    PRIMARY KEY (folder_id, peer_device, path)
);

-- Peers whose data access is closed by default: one named here has only what a live data grant or token gives it.
CREATE TABLE restricted_peers (
    peer_device   TEXT PRIMARY KEY,
    restricted_at INTEGER NOT NULL          -- Unix seconds
);

-- Peers linked to a wire-mesh group: one named here has what it was granted only while it is a member. Both ids are derived from the peer's certificate.
CREATE TABLE peer_links (
    peer_device        TEXT PRIMARY KEY,
    group_id           TEXT NOT NULL,       -- hexadecimal
    key_id             TEXT NOT NULL,       -- the wire-mesh id of the peer's key, hexadecimal
    device_certificate BLOB                 -- encoded wire-mesh device certificate, if one was given
);
```

The two data-plane capabilities `data:read` and `data:write` are ordinary
folder-scoped (never dangerous) capabilities in the same `grants` table and the
same signed/delegatable/revocable token machinery as the management-plane verbs;
they gate the BEP sync serve and accept directions per (peer, folder). See
[`docs/directional-data-sharing.md`](directional-data-sharing.md) for the
default-open ACL decision, the enforcement points in the sync path, and the
receive-only / write-only conflict semantics.

## CLI interface

The command line is documented in [`cli-reference.md`](cli-reference.md), which is generated from the command tree and checked against it in CI, so it lists exactly the commands and options the binary has. Run `cascade --help` or `cascade <command> --help` for the same text.

Commands that read or change the node's state (`status`, `backend-list`, `pin-list`, `adopt plan`, and as they move over, the rest) are not defined by hand: each is derived from a capability in the registry that the MCP server and the other surfaces share, under the name the command line has always used. The MCP server runs over standard input and output as `cascade mcp` (the local owner), and, in a build with the `mcp` feature, at `/mcp` on the HTTP API when the node serves `--web`: there a caller is verified by the same token as the HTTP routes and sees only the tools its grants reach. A test fails when a command is added by hand without being a workflow (such as `start` or `service`) or an entry waiting for its capability.

## Adopting existing directories

Three modes:

### 1. Local backend — serve from disk

```toml
[[child]]
name = "local-projects"
path = "Projects"
backend = "local"
root = "~/Projects"
writable = true
```

Files stay at `~/Projects/`. Cascade reads them directly. `.cascade` rules still apply.

### 2. Adopt into a shared tree: merge without replacing

```bash
cascade adopt plan ~/Projects
cascade adopt run ~/Projects --url http://localhost:8080/shared/ --origin laptop
```

`adopt plan` walks the directory reading entries and sizes only and reports what would be indexed and what the exclusions leave out. `adopt run` offers each file to the shared tree with a create-only write (`PUT` with `If-None-Match: *`): a path holding the same bytes is skipped, and a path holding other bytes keeps them while the new file is stored under `.hosts/<origin>/<path>`. When that holds an earlier content of the file, as for a file that changed between two runs, the new one is stored beside it as `<name>.adopt-<digest>.<ext>`, named after its content. So every host's bytes stay readable and an adoption never replaces anything. A run waits up to an hour for a shared tree it cannot reach before it stops. Running it again changes nothing. The directory itself is only read.

The walk leaves out credential files always and, unless `--keep-regenerable` is given, directories a build or a package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, virtual environments, caches) and desktop litter (`.DS_Store`, `._*`, `Thumbs.db`). Symbolic links are never followed or stored. The local backend takes the same exclusions as `exclude = ["secrets", "regenerable"]` in its config, in addition to the `.cascade` ignore rules, which are applied during the walk so an ignored directory is never entered.

The local backend's `exclude` list selects named presets, each a tested set of exclusions applied during the walk, to every listing and to the change scan:

| Preset | Leaves out |
|--------|-----------|
| `secrets` | Credential files: `.env` and `.env.*`, `*.env`, private keys and keystores (`*.pem`, `*.key`, `*.p12`, `*.pfx`, `*.p8`, `*.jks`, `*.keystore`, `*.ppk`, `id_rsa*` and the other SSH key names except `*.pub`), registry and tool auth files (`.npmrc`, `.yarnrc`, `.yarnrc.yml`, `.pypirc`, `.netrc`, `.pgpass`, `.htpasswd`, `.git-credentials`, `.dev.vars`, `credentials`, `.mcp.json`), Terraform state and variables, and any name containing `secret` or `kubeconfig` |
| `regenerable` | Directories a build or package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, a virtual environment with a `pyvenv.cfg`, Python and Gradle caches, `DerivedData`) and desktop litter (`.DS_Store`, `._*`, `Thumbs.db`) |
| `vcs` | Version control metadata: `.git` as a directory or as the file a linked worktree or submodule holds, and `.hg` and `.svn` directories |
| `agent-state` | Coding agents' session directories: `.claude`, `.pi`, `.playwright-mcp` |
| `trash` | Obsidian's `.trash` directory |
| `obsidian-device-state` | Per-device Obsidian state directly inside `.obsidian`: the window layout (`workspace.json`, `workspace-<device>.json`) and `cache`; the Workspaces plugin's saved layouts (`workspaces.json`) are kept |

A replicated vault takes every preset: `exclude = ["secrets", "regenerable", "vcs", "agent-state", "trash", "obsidian-device-state"]`. Names are matched exactly as stored (`.Git` is not `.git`), except credential names, which are matched without regard to ASCII case. A file named like a credential is never walked under any preset combination that includes `secrets`, wherever it sits in the tree.

### 3. Replace an existing cloud client

There is no command that adopts a directory in place. On macOS the File Provider domain is registered by the Swift host app, not by the command line, and `cascade start --file-provider` serves the engine side of it (see [`fileprovider-smoke-test.md`](fileprovider-smoke-test.md)). Elsewhere, serve the existing directory with the local backend (mode 1) or copy it into a shared tree with `adopt run` (mode 2). An in-place adoption that moves or reflinks the files would be a new command, and this section says so when one exists.

### File provenance

| Provenance | READ | WRITE | DELETE |
|------------|------|-------|--------|
| `CloudOnly` | Download, cache, serve | Write to cache, upload | Delete from backend |
| `Cached` | Serve from cache | Write to cache, upload | Delete from cache and backend |
| `Local` | Read from disk | Write to disk | Delete from disk |
| `Synced` | Read from disk | Write to disk, upload | Delete from disk and backend |

## Nested mounts

Multiple backends compose into a single VFS tree via the config file:

```toml
# ~/.config/cascade/config.toml

[global]
mount_point = "~/Cloud"
volname = "Cloud"

[root]
backend = "gdrive"
credentials_file = "~/.config/cascade/gdrive-personal.json"

[[child]]
name = "work"
path = "Work"
backend = "gdrive"
credentials_file = "~/.config/cascade/gdrive-work.json"
shared_drive = true
team_drive_id = "0AEd3EhGff9SaUk9PVA"

[[child]]
name = "company-assets"
path = "Work/Assets"           # nested inside the work child
backend = "s3"
bucket = "company-assets"
region = "eu-west-1"

[[child]]
name = "nas"
path = "NAS"
backend = "webdav"
url = "https://nas.example.com/dav"

[[child]]
name = "family-photos"
path = "Family Photos"
backend = "none"               # P2P only

[device]
name = "work-laptop"
tags = ["dev", "video-edit"]
```

The VFS resolves by longest-prefix match. Children can nest arbitrarily deep. Moving files between backends triggers a download + upload + delete.

## macOS File Provider extension

A Swift app extension (~1,000 lines) that bridges `NSFileProviderExtension` to the Rust engine over a Unix domain socket.

### Architecture

```
Finder ←→ NSFileProviderExtension (Swift) ←→ Unix socket ←→ Cascade Engine (Rust)
```

The extension lives in `swift/CascadeFileProvider/`. It contains:

- `CascadeFileProviderExtension.swift` — the `NSFileProviderExtension` subclass. Each method sends a request to the Rust engine and returns the result.
- `CascadeEngineClient.swift` — Unix domain socket client. Serialises requests as JSON, reads JSON responses.
- `CascadeFileProviderItem.swift` — bridges between the engine's `VfsItem` type and `NSFileProviderItem`.

### Wire protocol

The same protocol is used by the CLI, the File Provider extension, and any future GUI. JSON over Unix domain socket, length-prefixed:

```rust
// Each message: 4-byte big-endian length + JSON body
struct Request {
    id: u32,
    method: String,
    params: serde_json::Value,
}

struct Response {
    id: u32,
    result: Option<serde_json::Value>,
    error: Option<String>,
}
```

Methods:

| Method | Params | Returns |
|--------|--------|---------|
| `getItem` | `{ id }` | `VfsItem` |
| `fetchContents` | `{ id }` | `{ path }` |
| `enumerateItems` | `{ parent_id, page }` | `[VfsItem]` |
| `createDirectory` | `{ name, parent_id }` | `VfsItem` |
| `importDocument` | `{ source_url, parent_id }` | `VfsItem` |
| `moveItem` | `{ id, new_parent_id, new_name }` | `VfsItem` |
| `deleteItem` | `{ id }` | `{}` |
| `pinItem` | `{ id }` | `{}` |
| `evictItem` | `{ id }` | `{}` |
| `getThumbnail` | `{ id, size }` | `{ data }` |
| `getStatus` | `{}` | `StatusInfo` |

### What File Provider gives you

| Capability | NFS | File Provider |
|-----------|-----|---------------|
| File state badges | ✗ | ✓ |
| Placeholder files | Faked | Native |
| Right-click pin/evict | CLI only | Native context menus |
| Spotlight indexing | ✗ | ✓ |
| Quick Look previews | Triggers download | Extension provides thumbnails |
| Graceful offline | Mount dies | Cached files visible |
| Adopt existing dirs | ✗ | ✓ (domain registration) |
| Quarantine attrs | Bypassed | Applied automatically |

## Google Drive backend

### Authentication

OAuth2 device code flow (no browser redirect needed for headless/CLI usage):

1. `cascade backend-add gdrive` — initiates device code flow
2. Prints a URL and code: "Visit https://google.com/device and enter ABC-DEF-GHI"
3. User authorises in browser
4. Backend polls for token, stores refresh token in keychain (`security` on macOS, `libsecret` on Linux, Credential Manager on Windows)

Refresh tokens are used automatically. The `google-drive3` crate from [google-apis-rs](https://github.com/Byron/google-apis-rs) handles the API surface.

### Shared Drives (Team Drives)

Configured during setup or in config.toml:

```toml
[root]
backend = "gdrive"
credentials_file = "~/.config/cascade/gdrive-work.json"
shared_drive = true
team_drive_id = "0AEd3EhGff9SaUk9PVA"
```

Multiple Google Drive remotes (personal + shared drives) each get their own backend instance.

### Change detection

Uses the [Drive API Changes stream](https://developers.google.com/drive/api/v3/reference/changes):

1. On startup, call `changes.list` with the stored cursor (or `changes.getStartPageToken` for initial sync).
2. Each `changes.list` call returns a page of changes and a page token.
3. Continue until no more pages. Store the final cursor.
4. Poll periodically (default: 1 minute) using the stored cursor.

### Rate limiting

Google Drive allows ~10,000 requests per 100 seconds per user. The backend implements a token-bucket rate limiter. Batch operations use batch requests where possible.

### Google Drive HTTP client (resolved TLS deadlock)

Every Drive API call and `OAuth2` refresh routes through a single injected `Arc<dyn HttpClient>`. The daemon builds one long-lived, pooled `reqwest::Client` on its stable main runtime, wraps it in `cascade_engine::portable::native::ReqwestClient`, and injects it through `create_backend_with_store_and_http` into the `DriveClient` — the same injected-client contract the `portable` feature uses, so native and portable share one code path. The WebDAV PUT handler awaits the backend write directly on the axum runtime. There is no per-request client, no connection-pooling toggle, and no isolated runtime: the pooled connection driver lives and is polled on one runtime for the daemon's lifetime, which is what keeps it from being stranded.

This replaced an earlier workaround, kept here because it explains why the architecture is shaped this way. The original hang was only ever observed through the WebDAV presenter, where an axum/hyper-1.x server and a reqwest/hyper-1.x client share one tokio runtime. The presenter used to run each backend write inside `run_isolated_blocking` — a transient current-thread runtime on a separate OS thread — and the backend built a fresh, unpooled, HTTP/1.1-only `reqwest::Client` per request (`pool_max_idle_per_host(0)`). The upstream report [hyper#3611](https://github.com/hyperium/hyper/issues/3611) ("server hangs handling a request from a client on the same host"), closed *not planned*, pins the class of bug: the hyper client connection driver must be spawned and polled concurrently, never stranded. A connection whose driver was spawned on a runtime that later stops polling it — exactly what `run_isolated_blocking`'s transient runtime did — wedges on its next reuse. `pool_max_idle_per_host(0)` mitigated it by forcing a freshly-polled driver every request, at the cost of a TLS handshake per request; the long-lived shared client on the stable runtime is the proper fix, reclaiming that cost without ever stranding a driver. No dependency bump was available to retire it: the workspace is already on the latest hyper (1.10.1) and hyper-util (0.1.20), reqwest 0.13's changes are HTTP/3-only, and the build is past reqwest 0.12.8's pooled-connection-expiry fix.

The shared-client architecture was validated against a real authenticated Drive account before the per-request/isolation machinery was removed (capture procedure and results in [`docs/tls-deadlock-capture.md`](tls-deadlock-capture.md)): sequential WebDAV uploads — back-to-back bursts and idle gaps spanning the remote idle-close window — completed with the `before-send`/`after-headers` ledger balanced and no wedge. The synthetic and real-frontend reproductions in `crates/presenter-webdav/tests/tls_topology_repro.rs` and `tls_repro_harness.rs` never reproduced the hang in any configuration; they are retained, `#[ignore]`d, as regression tooling.

The one backend-internal hazard worth recording: the refresh slow path of `GdriveBackend::access_token` locks the token `Mutex`, clones the refresh token, drops the guard, awaits the refresh, then re-locks to store the result — it must never hold the guard across the refresh await. The integration test `concurrent_refresh_through_shared_client_does_not_deadlock` fires many concurrent callers at a deliberately delayed mock OAuth2 endpoint to prove the re-acquisition never deadlocks.

One residual caveat: the original hang was never reproduced in any harness, so the captures prove the shared client works in those runs but not that a harness would catch a regression. `Connection: close` is still forced on every WebDAV response — that addresses a separate axum keep-alive flush issue, not the Drive client, and was active throughout the passing captures.

## Replicas: a real directory kept in sync with a shared folder

A replica is an ordinary directory on this device, such as an Obsidian vault, that the daemon keeps in sync both ways with one folder of the shared tree. Unlike every presenter, it is not a mount: the editor opens real files on a local filesystem, nothing in the kernel waits on the network, and only the daemon talks to the backend. That makes it the shape for a directory an editor and the operating system's protected-folder rules both touch, where a mount that stalls can wedge the process that opened it.

### Configuration

```toml
[[replica]]
name = "vault"                 # unique; names the state directory and the CLI's argument
path = "/path/to/vault"        # absolute; the directory to keep in sync
folder = "shared/notes/vault"  # VFS path of the shared folder, under a configured backend's mount
exclude = ["secrets", "regenerable", "vcs", "agent-state", "trash", "obsidian-device-state"]
conflicts = "fork"             # or "reject"
```

`cascade replica add <path> --folder <vfs path>` writes the entry (every preset by default), `cascade replica list` prints the entries, `cascade replica status [name]` prints what the daemon last reported for each, and `cascade replica remove <name>` deletes the entry and the replica's state, never the directory or the shared folder. The daemon starts each replica with `cascade start` and stops it on shutdown.

The folder is resolved like any VFS path: the backend whose mount prefix is its longest prefix holds it, and the rest is the backend-relative folder. The replica talks to that backend through the same `ScopedBackend` wrapper a presenter uses, so the folder's `.cascade` policy (`writers`, `class`, `durability`) applies to its commits.

`secrets` is always applied, whatever `exclude` says: a credential is never read from the directory or written into it under any combination of presets. The other presets are chosen per replica.

### State

Each replica keeps a SQLite database in `<config dir>/replicas/<name>/state.db`, outside the directory, so the editor and the vault's own sync see nothing of it. It holds one row per tree path:

- **synced**: the backend's `ContentVersion` last agreed by both sides, the SHA-256 of those bytes, the file's size and modification time when they were read or written, and the backend listing's fingerprint of that version (size, modification time and hash as listed);
- **tombstone**: the version this replica deleted, so a listing that still shows it does not bring the file back.

A pass compares three things per path: the directory, the tree and that row (the base). A side has changed when it differs from the base; a file whose size and modification time match the base is unchanged without being read, and a tree entry whose listing fingerprint matches the base is unchanged without asking for its version. A steady-state pass over a directory of `n` files therefore costs `n + 1` `lstat` calls, one listing of the folder and no reads, hashes or version requests; the pass after a file is pushed asks for its version once to learn the listing's fingerprint of it. Each pass writes its rows in one transaction: every row records something already done on a side, so a pass cut short by a crash leaves rows the next pass rebuilds by finding both sides equal.

A file whose content changes without its size or modification time changing (a rewrite of the same length within one tick of the filesystem's clock) is not seen until either moves; the read itself refuses a file whose stamp moves while it is read.

### Local changes

The directory is watched (FSEvents, inotify, `ReadDirectoryChangesW`) through a debounced source that names the paths to look at, bounded by paths and events rather than time; when it overflows, fails, or cannot start, the replica falls back to a full rescan, and to polling when no watcher can start. A file is read only when it is quiet: the read is refused, and retried on a later pass, when its size or modification time moved during the read or the bytes read disagree with its size.

A changed file is committed with `Backend::commit`: `ReplaceIfVersion` with the base version, or `CreateIfAbsent` for a file the tree does not hold. A commit whose precondition fails means the tree moved on concurrently, and is handled as a conflict.

### Remote changes

The tree is listed on each remote pass (every `poll_secs`, default 30) and on every full rescan, by walking the folder's directories with `list_children`; a watcher's batch asks only for the versions of its own paths. A changed version is read (version, content, version again: a version that moved during the read is retried later) and written into the directory atomically: a temporary file named `.cascade-replica-<pid>-<n>` in the same directory, `sync_all`, the permissions of the file it replaces when that is a regular file, and a rename over the target. Just before the rename the target is checked again: if it was edited since the pass read it, or created since it was found absent, the write is abandoned and the next pass sees both changes as a conflict. A crash before the rename leaves only the temporary file, which no walk reports and the next full rescan removes.

The replica never writes through a symbolic link: a remote path whose target, or any directory above it, is a symbolic link or not a directory in the replica is skipped and reported. Symbolic links in the directory are never followed, read or replicated.

### Deletes

A delete propagates only when the deleted version is the one last synced. A file missing from the directory whose base is synced is deleted from the tree only if the tree still holds the base version, and its row becomes a tombstone of that version. A file missing from the tree whose local copy still has the base's size and modification time (or, when they moved, its SHA-256) is removed from the directory and tombstoned. In every other case the edit wins: an edited file whose other side was deleted is committed again with `CreateIfAbsent`, and an edited tree version whose local copy was deleted is written back. A tree listing that still shows the tombstoned version is not downloaded; the delete is retried.

The tree-side delete is `Backend::delete_if_version` (see Commits and preconditions), so a version committed elsewhere after the pass looked is never deleted. On a backend that cannot delete conditionally (S3, Google Drive) the delete stays pending and is reported on every pass, the path tombstoned so its old version is not written back, rather than being made unchecked.

### Conflicts

Concurrent edits of one file, both changed since the base and with different bytes, fork under `conflicts = fork`: the tree's version stays at the path and the local version moves beside it as `<stem>.sync-conflict-<YYYYMMDD-HHMMSS>-<device>.<ext>` (UTC time of the fork, the first seven characters of this device's P2P device ID, the original extension; `-2`, `-3` and so on before the extension when the name is taken), committed with `CreateIfAbsent` and kept as an ordinary file on both sides. Neither version is ever overwritten, and conflict copies are never deleted automatically. This name is the replica's own: conflict copies made by a presenter's write keep the `report (device date).conflict.ext` form, since the two coexist only in different directories and the replica's name sorts beside its original in a vault's file list.

Under `conflicts = reject` nothing is written on either side: the local file stays as it is, the tree keeps its version, and the path is reported as a held conflict in `cascade replica status` until one side is changed to match the other or removed.

Identical bytes on both sides are never a conflict: the base is recorded and nothing is written.

### First sync

The first pass of a replica with no state against a folder that already holds files is a non-destructive merge: nothing is deleted on either side, identical bytes are recorded as synced without a write, and a path that holds different bytes on each side keeps both. The local file stays at its path and the tree's version becomes a conflict copy beside it: the copy is committed to the tree with `CreateIfAbsent` and written into the directory, then the local bytes are committed at the path against the tree's version. After the first sync both sides hold the same paths with the same bytes, and every byte either side held before is at some path in both.

### Names

A tree path is the `/`-joined NFC form of the on-disk path, so a name created in decomposed form on macOS and in composed form on Linux is one file. Two names that a case-insensitive or normalisation-insensitive filesystem would hold as one (the same NFC form lower-cased) cannot both be replicated: the first in byte order is, and the other is reported as a name collision and left where it is. The rule is applied the same way on every platform, so a tree never holds names a peer could not.

### Status and shutdown

After each pass the daemon writes `<config dir>/replicas/<name>/status.json`: files tracked, paths pending (a file still being written, a failed operation, a held conflict), conflict copies in the directory, held conflicts, entries the exclusions left out (so a note named like a credential, which `secrets` always leaves out, is visible as excluded rather than silently missing), name collisions, symbolic links and the last error. On shutdown each replica takes whatever its watcher holds without waiting for the quiet period and runs one more pass, so a commit pending at stop is flushed; a pass cut short loses nothing, since the next start begins with a full rescan.

### Out of scope

Garbage collection of tombstones and sharing them between devices (#235), replicating empty directories (#236), following the folder through `Backend::changes` rather than a listing per remote pass (#234), and conditional deletes on S3 (#233) are not part of this mode yet.

## Conflict resolution

When the same file is modified in two places simultaneously:

1. **Detect** — compare local hash vs remote hash on sync. If both changed, conflict.
2. **Resolve** — keep both versions. The losing version gets renamed: `report (work-laptop 2026-05-27).conflict`.
3. **Store** — the conflict copy is upserted into the state database and surfaced in the presenter at the same VFS path as the original, with the conflict filename replacing the basename. The full mount-prefixed VFS path is preserved: a file at `personal/Documents/report.pdf` produces a conflict copy at `personal/Documents/report (cascade 2026-06-11).conflict.pdf`.

Conflict copies are never deleted automatically — the user resolves them manually or via the CLI.

A commit under a scope with `conflicts = reject` makes no conflict copy: a commit whose precondition fails is refused instead (see Scope policy).

For P2P-only folders (no cloud authority), each file carries a version vector. When two versions are concurrent, every peer picks the same winner: the newer modification time (as in Syncthing); on equal times a live version beats a deletion, then the greater content wins (block hashes compared in order, then size), so the rule depends only on what travels with a version. The other version is kept as `<name>.conflict-<content id>-<unix time>.<ext>`, where the content id is a short hash of the losing version's blocks and the time is its modification time, so every peer that preserves the same loser names it identically and different losers never share a name; that copy syncs to every peer as an ordinary file. The holder of the losing version writes the winner under the union of both vectors, which then supersedes both versions everywhere.

## Background service

`cascade service` manages the daemon as an OS background service. Each platform uses the standard per-user mechanism — no administrator rights required.

| Platform | Mechanism | Definition written to |
|----------|-----------|----------------------|
| macOS | launchd `LaunchAgent` | `~/Library/LaunchAgents/io.cascade.daemon.plist` |
| Linux | systemd `--user` unit | `~/.config/systemd/user/io.cascade.daemon.service` |
| Windows | logon Scheduled Task | registered under the current user via `schtasks` |

### Mount supervisor

`cascade service` can also manage a supervisor for a WebDAV mount of a loopback endpoint, with `--mount-watch-url` and `--mount-watch-dir` on any service action. It runs `cascade mount-watch`, which keeps that mount in place on macOS: it detects a missing mount from the mount table and mounts the endpoint again, without holding a privacy permission, unmounting anything or signalling the agent behind the mount, and it refuses a directory inside one a coding agent's server scans for sessions (`~/.claude/projects` and the like), since a scan that opens the mount can block every worker of that server. Each watched directory gets its own registration, labelled `io.cascade.mount-watch.` plus a short digest of the directory path. The README section "Keeping a mounted endpoint in place (macOS)" has the usage.

### Architecture

Each platform module is split into two halves:

- **Pure generator** — a `generate` free function that turns a `ServiceSpec` into the platform's service-definition text (plist / unit / task XML). No OS calls, no `cfg(target_os)` gate — compiled and unit-tested on every host.
- **Platform adapter** — the `ServiceManager` trait implementation that writes the generated file and drives the OS register command (`launchctl bootstrap gui/<uid>` / `systemctl --user` / `schtasks /Create /XML`). Only this half is `cfg(target_os)`-gated.

### Scope selection

The install scope is resolved in this order:

1. An explicit `--user` or `--system` flag always wins.
2. Otherwise the session is inspected: an interactive GUI desktop session (X11/Wayland on Linux, a non-SSH login on macOS, any logon on Windows) picks the user scope; a headless host (SSH, no display, system boot) picks the system scope.
3. At the boundary where a person is at a real desktop terminal without a flag, the resolver shows a prompt that defaults to the user scope. A non-interactive invocation never blocks — it uses the deterministic inference.

The chosen scope and the reason for the choice are always printed before any action is taken, so the operator is never surprised by a silent escalation.

The `System` scope is part of the `ServiceScope` enum and the `ServiceManager` contract. On Linux, `--system` writes a systemd system unit to `/etc/systemd/system/` and manages it with `systemctl` (without `--user`), which requires root. On macOS and Windows the `System` scope errors clearly: File Provider, ProjFS, and WebDAV all require a user session, so a session-0 system service cannot drive the native filesystem mount. This is a documented platform limitation, not a missing feature.

### Homebrew integration

The Homebrew formula ships a `service do` block so `brew services start cascade` works without any manual configuration: it delegates to `cascade start`, sets `keep_alive true`, and routes logs to `$(brew --prefix)/var/log/cascade.log`. This path is independent of `cascade service install`; both result in the daemon running as a launchd agent, but `brew services` manages the plist inside the Homebrew prefix while `cascade service install` writes to `~/Library/LaunchAgents`.

### Stopping

On `SIGTERM` or `SIGINT` the daemon unmounts, then stops the WebDAV server, which accepts no more connections and answers every request in flight, and only then closes the backends, so an upload that was acknowledged is stored. The drain ends as soon as the last request does; its upper bound is the largest body the server accepts (`CASCADE_WEBDAV_MAX_PUT_BYTES`) arriving at 1 MiB a second plus the two minutes the backend call may take. Whatever supervises the daemon has to wait at least that long before killing it. The daemon records its figure beside its PID file, where `cascade stop` reads it, and `cascade service install` writes it to the unit (`TimeoutStopSec`) or agent (`ExitTimeOut`) from the environment it is run in, so reinstall the service after changing the limit, and set the same in a hand-written unit. The Windows `cascade stop` does not drain: it ends the process after a few seconds.

### Starting after a killed daemon

A daemon killed while serving a mount cannot unmount it. On Linux a FUSE mount left that way answers every request with "transport endpoint is not connected", so the next start takes down a disconnected FUSE mount of Cascade's own at the mount point (`fusermount3 -u -z`) before mounting again; a mount that answers, or one that is not Cascade's, is left alone. On macOS the next start likewise evicts stale WebDAV and NFS mounts of a loopback endpoint.

The `cascade.pid` it leaves behind does not count either. A running daemon holds an exclusive lock on `cascade.lock` beside that file for as long as it lives, which the system releases however it ends, so `start`, `stop` and the status views take the number for the daemon's only while the lock is held: a process given the number since, after a reboot for instance, is neither mistaken for the daemon nor signalled by `stop`. A daemon of an earlier version takes no lock, so stop it before starting a newer one: `stop` and the status views still go by its PID while no lock file exists, but a newer `start` does not see it.

### Graceful empty start

The daemon exits cleanly with a log message and exit code 0 when no backends are configured. This means a freshly-installed service does not crash-loop before `cascade backend-add` has been run.

## Build and run

### Prerequisites

- The Rust toolchain pinned in `rust-toolchain.toml` (edition 2024)
- On macOS: Xcode Command Line Tools (for Swift compilation of File Provider extension)
- On Linux: `fuse3` (provides `fusermount3`, which the FUSE presenter mounts through)
- On Windows: the built-in `WebClient` service (the ProjFS presenter needs the Client-ProjFS optional feature)

### Build

```bash
# Build the engine + CLI
cargo build --release

# Build with specific presenter
cargo build --release --features presenter-nfs
cargo build --release --features presenter-fileprovider  # macOS only

# Build everything including Swift extension (macOS)
cargo build --release
xcodebuild -project swift/CascadeFileProvider.xcodeproj -scheme CascadeFileProviderHost -configuration Release -destination "platform=macOS" build
```

### Run

```bash
# Configure a backend
cascade backend-add gdrive --name personal

# Start the daemon
cascade start

# Check status
cascade status

# Pin a directory
cascade pin personal/Documents/Accounts/

# Stop
cascade stop
```

### Test

```bash
# Unit tests
cargo test --workspace

# Integration tests (require mock backend)
cargo test --test integration

# Test a specific backend
cargo test -p backend-gdrive
```

## Node management plane

Data-plane trust is flat: `trusted_device_ids` gates whether a peer may sync the folders you share with it, and nothing more, while every administrative command (`pin`, `cache evict`, `stop`) is run by the CLI in its own process against the node's `state.db` and the daemon's pid file; the Unix socket in `crates/engine/src/protocol.rs` is the wire between the engine and the Swift File Provider extension, not an administrative channel. The management plane adds a second, authenticated front-end onto the *same* command handlers the local CLI drives, so a trusted device can administer another. The constraint that keeps it honest: a manager can never do anything to a node that the node could not already do to itself, and no command logic is duplicated.

The principal is the existing [device identity](#device-identity) (the TLS-certificate SHA-256), carried as a `DeviceId` newtype in `crates/engine/src/manage/`. Authority is modelled as **capabilities, not roles** — each a verb over a scope — held as grants *on the managed node*, mirroring the consent direction of the introducer relationship: you grant authority to a manager; a manager cannot assert it.

| Capability | Grants |
|------------|--------|
| `status:read` | read mount status, cache usage, backend health, peer list |
| `pin:write` | pin / unpin paths |
| `cache:manage` | evict / warm |
| `config:push` | merge `.cascade` / device config |
| `policy:set` | lifecycle and pin policies |
| `backend:manage` | add / remove backends (dangerous) |
| `lifecycle:control` | start / stop / restart the daemon (dangerous) |
| `grant:admin` | delegate a subset of held grants (dangerous) |
| `data:read` | serve our index and blocks to a peer for a folder (directional, not dangerous) |
| `data:write` | accept and merge a peer's index and blocks for a folder (directional, not dangerous) |
| `store:use` | store content with this node and read it (never granted: it follows from an offer or a share, see [`docs/peer-store.md`](peer-store.md)) |

The two `data:*` capabilities are the data plane's directional sharing controls, carried by the same grant rows and token machinery as the management verbs but enforced in the BEP sync serve/accept path rather than the management command surface. Unlike the management verbs, they are evaluated *default-open*: a trusted peer with no data grant keeps full bidirectional sharing, and configuring a `data:read` or `data:write` grant only ever narrows that peer to one direction. A restricted peer (`cascade share restrict`) is evaluated *default-closed* instead: it has only what a live grant or token gives. A peer linked to a wire-mesh group (`cascade membership link`) is restricted too, and has nothing at all, on the management plane either, unless it is a member by records known to be current. The full model — the default-open ACL decision, the sync-path enforcement points, and the receive-only / write-only conflict semantics — is documented in [`docs/directional-data-sharing.md`](directional-data-sharing.md).

`Scope` is either node-wide (`Scope::Node`, written `*`) or a folder subtree identified by a path prefix. Coverage matches on normalised path *components*, never raw substrings, so `/work` covers `/work/reports` but not `/workspace`, and a crafted `/work/../personal` target fails to normalise into the granted subtree rather than slipping through. A `Grant` is `{ grantee, capability, scope, granted_by, expires }`. The three dangerous capabilities (`backend:manage`, `lifecycle:control`, `grant:admin`) are never satisfied implicitly by a node-wide grant — including a folder scope that normalises to the root, which is node-wide in everything but name — so each must be granted explicitly for the exact folder it is exercised over. Grants are persisted in two `state.db` tables: `grants` (decomposed into `scope_kind` / `scope_path` columns) and an append-only `manage_audit` log of every command the node processed. The audit table has no `UPDATE` or `DELETE` path in the typed API, so a compromised manager cannot erase its tracks. Grants are optionally declared in the root device config (root-only merge, matching the existing device-config rule), so a fleet provisions declaratively rather than imperatively.

On the wire it is two variants on the existing `BepMessage` enum — `ManageRequest` and `ManageResponse` — carried over the already-TLS-authenticated peer connection, so the caller's device ID is established before a command is read. `ManageRequest` carries a `request_id`, a `ManageCommand`, and the `ManageScope` it targets; `ManageResponse` echoes the `request_id` and a `ManageResult` (`Ok { summary }` or a typed `Err` with `ManageErrorKind::Unauthorised` or `Failed`). The wire command surface is now complete. `ManageCommand` carries every administrative verb, each mapped to exactly one required capability by `required_capability`:

| Command | Required capability |
|---------|--------------------|
| `StatusRead` | `status:read` |
| `Pin` / `Unpin` | `pin:write` |
| `CacheEvict` / `CacheWarm` | `cache:manage` |
| `ConfigPush` | `config:push` |
| `PolicySet` | `policy:set` |
| `BackendAdd` / `BackendRemove` | `backend:manage` |
| `Restart` / `Stop` | `lifecycle:control` |
| `GrantAdd` / `GrantRevoke` | `grant:admin` |

Because the dangerous capabilities are never satisfied by a node-wide or root-normalising grant, the commands that need them carry the scope they are authorised over explicitly: `BackendAdd` / `BackendRemove` carry the backend's `mount_path`, and `Restart` / `Stop` take a folder scope rather than a wildcard. A `ConfigPush` body is one of the four `.cascade` formats, wire-typed as `ManageConfigFormat` so the protocol crate stays free of the config crate's parser, and applies under the folder it targets.

`GrantAdd` carries a second, stricter gate on top of the `grant:admin` capability check: the grant being delegated must be a subset of authority the caller can *itself exercise*. `caller_can_delegate` collects the caller's own grants of the same capability whose scope covers the delegated scope and which `authorises` would permit the caller to exercise directly — reusing `authorises` folds in the dangerous + node-wide bar, so a node-wide dangerous grant the caller can never use cannot be laundered into a narrow folder-scoped delegation. Holding `grant:admin` alone is not enough; a manager can delegate only what it could already do. The delegated expiry is clamped to the latest expiry among the backing grants, so a delegate never outlives the authority it derived from, and `granted_by` is stamped with the authenticated caller rather than trusted off the wire.

The managed side enforces through a shared dispatch core (`manage::dispatch::run_dispatch`). It resolves the caller's grants, derives both the scope the command's payload actually mutates (the fixed directory prefix of a pin glob) and the wire scope the caller advertised, and authorises the required capability over *both* — closing the scope-escape where a caller pins `/personal` while advertising a `/work` scope it does hold. The audit row is written **before** any side effect, so a change always leaves a trace even if the write that follows fails; a denial is audited too. Only then does it dispatch into the same internal handlers the local CLI uses, via the `ManageCommandExecutor` contract that the engine implements over its existing `pin` / `unpin` / `status` / cache-evict methods — the very ones the CLI calls. The `Backend` trait carries a manage-dispatch seam wired from the engine; the daemon injects the dispatcher into its P2P backend at startup. The caller it is given is the device ID the session proved before it started, on a relayed or punched session as on a direct one.

The CLI exists on both sides. On the managed node, `cascade grant add|list|revoke|audit` administers the capabilities this node confers and reads its audit log. On the manager, `cascade remote <device-id>` sends the full command set to a target addressed by device ID — `status`, `pin` / `unpin`, `cache evict` / `cache warm`, `config push`, `policy set`, `backend add` / `backend remove`, `restart` / `stop`, and `grant add` / `grant revoke`. The file-bearing variants (`config push`, `backend add`) read their body from disk and carry it as a literal TOML or `.cascade` document, never an interpolated path. The target is reached over the same `DiscoveryService` and [connectivity ladder](#nat-traversal) as any other connection, so management works across NAT through the existing rungs. "One or more nodes managing one or more others" is just a many-to-many grant relationship; each node owns its own grant list, so the model stays decentralised with no fleet registry.

Grants are kept as a local list with the connection's authenticated device ID as the principal. This on-node grant list is the base authority model. On top of it sits the signed capability-token model:

**Capability tokens** are portable, offline-issuable grants. A token is a JSON structure the issuing node signs with its real device-identity private key (the key behind its TLS certificate). It carries the issuer device id, the bearer device id, the capability, the scope, and an expiry — there is no never-expiring token. The token also carries the issuer's DER certificate, because a SHA-256 hash is not invertible and the public key cannot be recovered from the device id alone. The bearer presents the token alongside a `cascade remote` command using `--token <file>`; the receiving node verifies the signature by re-deriving the device id from the carried DER certificate (binding check: the derived id must equal the issuer id in the token), then extracting the public key from that certificate to verify the signature — checks that the bearer matches the authenticated connection, checks the expiry against its clock, checks the token id against its revocation list, and then feeds the token's grant through the same `authorises` path an on-node grant takes.

**CLI.** `cascade token issue <bearer> --cap <capability> --scope <path|*> --expires <RFC 3339>` mints and signs a token, records it in the node's state database, and prints the JSON. `cascade token revoke <token-id>` adds the id to the append-only revocation list. `cascade token list` shows all tokens this node has issued with their status.

**Bounded delegation.** The bearer of a capability token may mint a delegated sub-token — a child token that carries its parent inline. No `grant:admin` capability is required to delegate a token; the only guards are that the delegating device is the token's bearer and that the child's capability, scope, and expiry are each contained within the parent's. `verify` walks the chain to a root issued by the verifying node and enforces subset-containment at every hop: the child's capability must equal the parent's, its scope must be covered by the parent's, and its expiry must not exceed the parent's. A chain can only narrow authority, never widen it. The maximum delegation depth is eight hops.

**Revocation.** `cascade token revoke` writes to an append-only table (`token_revocations`) in the state database; every `verify` call checks every id in the presented chain against this list. Revoking a parent invalidates the whole chain below it.

## Roadmap

| Phase | Scope | Time | Lines |
|-------|-------|------|-------|
| v1 | NFS mount + `.cascade` (ignore only) + single backend (read-only, Google Drive) | 8-10 weeks | ~6,000 |
| v2 | Pinning + lifecycle + cache manager | +8-12 weeks | +5,000 |
| v3 | Write-back + multi-backend + nested mounts + conflict resolution | +6-8 weeks | +3,000 |
| v4 | Conditional rules (expressions + context providers) | +7-10 weeks | +3,700 |
| v5 | macOS File Provider presenter (Swift extension), implemented | +4-6 weeks | +1,500 |
| v6 | Adopt existing directories (local backend, adopt-and-sync, adopt-in-place) | +4-6 weeks | +2,000 |
| v7 | P2P block sharing (LAN) | +10-14 weeks | +6,000 |
| v8 | Linux FUSE presenter + Windows native ProjFS presenter (implemented) | +4-6 weeks | +2,000 |
| v9 | Full P2P (WAN discovery, NAT traversal), implemented | +8-12 weeks | +4,000 |
| v10 | Node management plane (capability grants, remote administration over BEP), implemented — includes signed capability tokens, delegation chains, and revocation | +6-10 weeks | +3,000 |
| v11 | OS background service (`cascade service install|start|stop|status|uninstall`): per-user LaunchAgent on macOS, systemd `--user` unit on Linux, logon Scheduled Task on Windows, implemented | +1-2 weeks | +500 |

## Dependencies

| Crate | Purpose | Phase |
|-------|---------|-------|
| `tokio` | Async runtime | v1 |
| `rusqlite` | SQLite state database | v1 |
| `serde` + `toml` + `serde_yaml` + `serde_json` | Config parsing | v1 |
| `ignore` | `.gitignore`-style glob matching (from ripgrep) | v1 |
| `pest` | PEG grammar for expression language | v4 |
| `notify` | Filesystem event watching (FSEvents / inotify) | v6 |
| `google-drive3` | Google Drive API client | v1 |
| `reqwest` | HTTP client (backends) | v1 |
| `rustls` | TLS (P2P connections, HTTPS backends) | v1 |
| `wire-mesh-kernel`, `wire-mesh-tokio` | Peer TLS, secure channel and stream of relayed sessions, hole punching | v9 |
| `fuser` | FUSE presenter (Linux) | v8 |
| `windows` (Win32_Storage_ProjectedFileSystem) | Native ProjFS presenter (Windows) | v8 |
| `stun-rs` | STUN NAT traversal | v9 |
| `base32` | Device ID encoding | v7 |
| `sha2` | SHA-256 block hashing | v7 |
| `tracing` | Structured logging | v1 |
| `clap` | CLI argument parsing | v1 |
| `anyhow` + `thiserror` | Error handling | v1 |

## Deployment

The announce Worker and relay server that enable WAN peer discovery and NAT traversal across the internet are documented separately: [`docs/deployment.md`](deployment.md).

## Reference implementations

- **rclone** — NFS server, VFS caching, Google Drive backend, mount management. Go. [GitHub](https://github.com/rclone/rclone)
- **Syncthing** — BEP protocol, peer discovery, NAT traversal, block-level delta sync, conflict resolution. Go. [GitHub](https://github.com/syncthing/syncthing)
- **go-nfs** — NFSv3 server in Go. Reference for XDR codec and procedure handlers. [GitHub](https://github.com/willscott/go-nfs)
- **Projected File System (ProjFS)** — Windows native virtualisation API, used directly through the `windows` crate's `Win32_Storage_ProjectedFileSystem` module. [Win32 docs](https://learn.microsoft.com/en-us/windows/win32/projfs/projected-file-system)
