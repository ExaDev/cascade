//! The commands of the management plane and their outcomes, as one node sends them to another.
//!
//! They carry text where the rest of the plane has types of its own, so that a peer's request decodes before any of it is believed; [`super::dispatch`] maps it to those types. `cascade-backend-p2p` has the codec.

/// The extent a [`ManageCommand`] targets, as carried on the wire.
///
/// Mirrors the management-plane scope model in `cascade_engine::manage`: a
/// command is either node-wide or confined to a folder subtree identified by a
/// path prefix. The path is plain text, which [`super::scope_from_wire`]
/// turns into a [`super::Scope`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManageScope {
    /// The whole node — every path.
    Node,
    /// A folder subtree identified by its path prefix.
    Folder {
        /// The folder path prefix this scope covers.
        path: String,
    },
}

/// A management command a manager asks a managed node to run, as carried on the
/// wire inside a management request.
///
/// Each variant names a verb plus its arguments. The set is deliberately
/// closed and explicit rather than a free-form `(name, args)` pair: an
/// unrecognised verb fails to decode rather than reaching the dispatcher as an
/// untyped string, and the managed node's authorisation logic can map each
/// variant to the exact capability it requires. New capabilities slot in as new
/// variants with their own message-type-independent encoding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManageCommand {
    /// Read node status — mount state, cache usage, backend health, peer list.
    /// Requires the `status:read` capability.
    StatusRead,
    /// Pin a path glob, keeping matching files offline. Requires the
    /// `pin:write` capability.
    Pin {
        /// The path glob to pin.
        path_glob: String,
        /// Whether the pin recurses into subdirectories.
        recursive: bool,
    },
    /// Remove a pin rule. Requires the `pin:write` capability.
    Unpin {
        /// The path glob whose pin rule to remove.
        path_glob: String,
    },
    /// Run one cache eviction sweep. Requires the `cache:manage` capability.
    CacheEvict,
    /// Pre-warm a path glob so matching files are fetched on the next sync.
    /// Requires the `cache:manage` capability.
    CacheWarm {
        /// The path glob to warm.
        path_glob: String,
    },
    /// Push a `.cascade` config fragment to merge into the node's rule set.
    /// Requires the `config:push` capability over the fragment's target folder.
    ConfigPush {
        /// The serialisation format of `body`.
        format: ManageConfigFormat,
        /// The folder the fragment applies to — the scope the push targets and
        /// is authorised over. The fragment's pin and lifecycle rules are
        /// rooted here.
        folder: String,
        /// The raw config fragment in `format`.
        body: String,
    },
    /// Set a lifecycle policy on the node. Requires the `policy:set` capability
    /// over the policy's path.
    PolicySet {
        /// The path glob the policy applies to — also the scope it is
        /// authorised over.
        path_glob: String,
        /// Maximum file age before eviction, in seconds. Absent leaves the
        /// dimension unbounded.
        max_age_secs: Option<i64>,
        /// Maximum file size before eviction, in bytes. Absent leaves the
        /// dimension unbounded.
        max_file_size: Option<i64>,
        /// Priority — higher wins when policies overlap.
        priority: i32,
    },
    /// Register a backend on the node. Requires the dangerous `backend:manage`
    /// capability, granted explicitly for the backend's mount path (never by a
    /// node-wide wildcard).
    BackendAdd {
        /// The backend name (its identifier and config file stem).
        name: String,
        /// The backend type (`gdrive`, `s3`, `p2p`, …).
        backend_type: String,
        /// The VFS mount path the backend is mounted at — the scope this
        /// command is authorised over.
        mount_path: String,
        /// The backend's TOML config fragment, as a literal TOML document. The
        /// node parses and registers it exactly as the local wizard would.
        config_toml: String,
    },
    /// Remove a registered backend by name. Requires the dangerous
    /// `backend:manage` capability over the backend's mount path.
    BackendRemove {
        /// The backend name to remove.
        name: String,
        /// The VFS mount path the backend occupied — the scope this command is
        /// authorised over.
        mount_path: String,
    },
    /// Restart the daemon's background workers. Requires the dangerous
    /// `lifecycle:control` capability, granted explicitly for a folder scope.
    Restart,
    /// Stop the daemon's background workers. Requires the dangerous
    /// `lifecycle:control` capability, granted explicitly for a folder scope.
    Stop,
    /// Delegate a grant to another device. Requires the dangerous
    /// `grant:admin` capability over the grant's scope, AND the caller must
    /// itself hold a grant that is a superset of the one being delegated.
    GrantAdd {
        /// The grant being delegated.
        grant: ManageGrant,
    },
    /// Revoke a grant by its row id. Requires the dangerous `grant:admin`
    /// capability over the revoked grant's scope.
    GrantRevoke {
        /// The row id of the grant to revoke.
        grant_id: i64,
        /// The scope of the grant being revoked — the extent this command is
        /// authorised over.
        scope: ManageScope,
    },
    /// Spawn an interactive PTY session and return its session id. Requires the
    /// dangerous `exec:pty` capability over the session's `cwd`, granted
    /// explicitly for a folder scope (never node-wide).
    PtySpawn {
        /// The shell to launch. Absent uses the node's default shell.
        shell: Option<String>,
        /// Additional arguments passed to the shell.
        argv: Vec<String>,
        /// The working directory the PTY is rooted in — the scope this command
        /// is authorised over.
        cwd: Option<String>,
        /// Environment variables to set for the session.
        env: Vec<(String, String)>,
        /// Initial terminal column count.
        cols: u16,
        /// Initial terminal row count.
        rows: u16,
    },
    /// Write bytes to a PTY session's stdin. Requires the dangerous `exec:pty`
    /// capability over the scope the session was spawned under (resolved from
    /// node state, never the wire scope).
    PtyWrite {
        /// The target session id.
        session: u64,
        /// The bytes to write.
        bytes: Vec<u8>,
    },
    /// Resize a PTY session. Requires the dangerous `exec:pty` capability over
    /// the scope the session was spawned under.
    PtyResize {
        /// The target session id.
        session: u64,
        /// The new column count.
        cols: u16,
        /// The new row count.
        rows: u16,
    },
    /// Send a signal to a PTY session's child process. Requires the dangerous
    /// `exec:pty` capability over the scope the session was spawned under.
    PtyKill {
        /// The target session id.
        session: u64,
        /// The POSIX signal number to send.
        signal: i32,
    },
    /// Spawn a headless process session and return its session id. Requires the
    /// dangerous `exec:proc` capability over the session's `cwd`, granted
    /// explicitly for a folder scope (never node-wide).
    ProcSpawn {
        /// The program and its arguments.
        argv: Vec<String>,
        /// The working directory the process is rooted in — the scope this
        /// command is authorised over.
        cwd: Option<String>,
        /// Environment variables to set for the process.
        env: Vec<(String, String)>,
    },
    /// Send a signal to a headless process session. Requires the dangerous
    /// `exec:proc` capability over the scope the session was spawned under.
    ProcSignal {
        /// The target session id.
        session: u64,
        /// The POSIX signal number to send.
        signal: i32,
    },
    /// Kill a headless process session. Requires the dangerous `exec:proc`
    /// capability over the scope the session was spawned under.
    ProcKill {
        /// The target session id.
        session: u64,
    },
}

/// The serialisation format of a [`ManageCommand::ConfigPush`] body.
///
/// Mirrors the four `.cascade` formats the parser accepts. The engine maps each
/// variant to the matching parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManageConfigFormat {
    /// Gitignore-style `.cascade`.
    Gitignore,
    /// `.cascade.toml`.
    Toml,
    /// `.cascade.yaml`.
    Yaml,
    /// `.cascade.json`.
    Json,
}

/// A capability grant as carried on the wire inside a
/// [`ManageCommand::GrantAdd`].
///
/// Mirrors `cascade_engine::manage::Grant` minus the `granted_by` field: a
/// delegated grant is always issued by the calling manager, so the managed node
/// stamps `granted_by` with the authenticated caller rather than trusting a
/// value off the wire. The capability and the expiry are
/// text until the managed node has parsed them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageGrant {
    /// The device the grant authorises, by device ID.
    pub grantee: String,
    /// The capability conferred, in its colon-delimited wire form.
    pub capability: String,
    /// The scope the capability applies over.
    pub scope: ManageScope,
    /// When the grant expires, as an RFC 3339 timestamp. Absent means never.
    pub expires: Option<String>,
}

/// The outcome of a [`ManageCommand`], carried on the wire inside a
/// management response.
///
/// `Ok` carries a short human-readable summary of what the command did (for
/// example a status snapshot or an eviction count); `Err` carries a typed
/// error code plus a message. The `Unauthorised` code is reserved for an
/// authorisation failure — the managed node refusing a command the caller's
/// grants do not cover — so a manager can distinguish "you may not" from a
/// command that ran and failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManageResult {
    /// The command ran successfully. Carries a short result summary.
    Ok {
        /// Human-readable summary of the command's effect.
        summary: String,
    },
    /// The command did not run, or ran and failed.
    Err {
        /// The typed error kind.
        kind: ManageErrorKind,
        /// A human-readable message describing the failure.
        message: String,
    },
    /// A `pty.spawn` / `proc.spawn` command ran successfully and minted a new
    /// exec session. Carries the session id the caller drives subsequent
    /// write/resize/signal/kill verbs against.
    ExecSpawned {
        /// The newly assigned exec session id.
        session: u64,
    },
}

/// The kind of failure carried by [`ManageResult::Err`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManageErrorKind {
    /// The caller's grants do not authorise the requested command over the
    /// requested scope. The command was not run; the attempt is still audited.
    Unauthorised,
    /// The command was authorised but failed while running.
    Failed,
}
