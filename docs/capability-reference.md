# Capability reference

Generated from the capability registry by `crates/cascade-capabilities/tests/reference.rs`: do not edit it by hand. Run `UPDATE_CAPABILITY_REFERENCE=1 cargo test -p cascade-capabilities --test reference` after changing a capability.

Each capability is a versioned contract. The command line, the HTTP API (`/v1/capabilities`, with the machine-readable form at `/v1/openapi.json`) and MCP are all derived from the same contract, so they accept and return the same fields. A caller needs the Cascade capability named under *Needs* over the folder or scope the call names; a capability marked *confirmation* is first answered with a challenge that the caller resubmits.

## `adopt.plan`

Plan an adoption. What adopting a directory would index, without reading content or writing anything: the files and bytes, what the exclusions leave out, and the largest files.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `dir` | string | yes | The directory to adopt. |
| `keep_regenerable` | boolean | no | Index the directories a build or a package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, virtual environments, caches) instead of leaving them out. Credential files are always left out. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bytes` | integer | yes | Their total size in bytes. |
| `files` | integer | yes | Regular files that would be indexed. |
| `largest` | array | yes | The largest files, biggest first. |
| `root` | string | yes | The directory, resolved. |
| `skipped_dirs` | integer | yes | Directories left out by an exclusion, each counted once and never entered. |
| `skipped_files` | integer | yes | Files left out by an exclusion, inside directories the walk entered. |
| `symlinks` | integer | yes | Symbolic links met. The walk never follows them and indexes none. |
| `top_level` | object | yes | Files and bytes per top-level entry of the root. |
| `unreadable` | array | yes | Entries the walk could not read, with the reason. |

## `adopt.run`

Adopt a directory. Copy a directory's files into a shared tree over WebDAV without replacing anything already there. A file whose path holds the same bytes is skipped; one whose path holds other bytes is stored under .hosts/<origin>/<path>, or beside an earlier content there under <name>.adopt-<digest>.<extension>. Running it again changes nothing, so a stopped run is finished by running it again. A path that is taken is compared by the content digest the server sends, so no stored content is downloaded; only a server that sends no digest has the content read back. Progress (files and bytes done, each outcome, the rate) is reported every 1000 files or 10 seconds.

version 1; kind operation; needs `data:write`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `concurrency` | integer | no | Files stored at once. |
| `dir` | string | yes | The directory to adopt. It is only read. |
| `dry_run` | boolean | no | Compare against the shared tree and report what would be stored, without writing anything. |
| `keep_regenerable` | boolean | no | Index the directories a build or a package manager recreates instead of leaving them out. Credential files are always left out. |
| `origin` | string | yes | Name of this host, used in the variant path `.hosts/<origin>/` (letters, digits, `.`, `_`, `-`). |
| `url` | string | yes | Base URL of the shared tree's `WebDAV` endpoint, with a trailing slash. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `added` | integer | yes | Files stored at their own path. |
| `bytes_stored` | integer | yes | Bytes of the files stored, at either path. |
| `cancelled` | boolean | yes | The run was stopped before every file was offered. |
| `dry_run` | boolean | yes | Nothing was written. |
| `failed` | array | yes | Files that could not be adopted and entries that could not be read. |
| `identical` | integer | yes | Files already stored with the same bytes. |
| `root` | string | yes | The directory, resolved. |
| `skipped_dirs` | integer | yes | Directories the exclusions left out, never entered. |
| `skipped_files` | integer | yes | Files the exclusions left out. |
| `symlinks` | integer | yes | Symbolic links met and not followed. |
| `unreachable` | string or null | no | Why the run stopped early because the shared tree stayed unreachable. Run it again once the server is back. |
| `variants` | integer | yes | Files stored under `.hosts/<origin>/` because their path holds other bytes. |

## `audit.list`

Management audit log. Every refusal and every change made through the management plane, oldest first. A row names the capability and never its input.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `entries` | array | yes |  |

## `backend.add`

Mount a backend. Register a backend and mount it into the running daemon's tree. Its configuration can hold credentials and is never kept in an operation record.

version 1; kind operation; needs `backend:manage`; scoped by `/mount_path`; offered on the HTTP API and network MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `backend_type` | string | yes | The kind of backend, such as `gdrive`, `s3` or `local`. |
| `config_toml` | string | yes | The backend's configuration as TOML. It can hold credentials, so it is never kept in an operation record. Secret: never kept in an operation record. |
| `mount_path` | string | yes | Where it is mounted in the tree. |
| `name` | string | yes | The name the backend is registered under. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `mount_path` | string | yes |  |
| `name` | string | yes |  |
| `summary` | string | yes | What the daemon reports having done. |

## `backend.list`

List backends. The backends registered on this node. Their configuration, which can hold credentials, is not shown.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `backends` | array | yes |  |

## `backend.remove`

Unmount a backend. Unmount a backend from the running daemon's tree and deregister it. It asks for confirmation first.

version 1; kind operation; needs `backend:manage`; scoped by `/mount_path`; confirmation; destructive; idempotent; offered on the HTTP API and network MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `mount_path` | string | yes | Where it is mounted in the tree. |
| `name` | string | yes | The name the backend is registered under. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `mount_path` | string | yes |  |
| `name` | string | yes |  |
| `summary` | string | yes | What the daemon reports having done. |

## `cache.clear`

Clear a path from the cache. Unpin a path and revert its cached files to online-only. They stay on their backend.

version 1; kind operation; needs `cache:manage`; destructive; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path` | string | yes | The path whose cached files revert to online-only. A file is matched when its name is the path or is beneath it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cleared` | integer | yes | How many files reverted to online-only. |
| `path` | string | yes | The path that was cleared. |

## `cache.evict`

Evict from the cache. Give back cached files that lifecycle policy or the size limit selects, or with `all`, every file that is not pinned. Evicted files stay on their backend and download again when needed.

version 1; kind operation; needs `cache:manage`; destructive; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `all` | boolean | no | Give back every file that is not pinned, instead of only what lifecycle policy and the size limit select. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bytes_freed` | integer | yes | Bytes the size limit freed. |
| `evicted` | integer | yes | Files evicted in all. |
| `lifecycle_evicted` | integer | yes | Of those, the ones lifecycle policy selected. |
| `size_evicted` | integer | yes | Of those, the ones the size limit selected. |

## `cache.stats`

Cache usage. How many files are online-only, cached and pinned, and how many bytes are held locally.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cached` | integer | yes | Files cached locally and not pinned. |
| `max_bytes` | integer or null | no | The size limit, when there is one. |
| `online` | integer | yes | Files that exist only on their backend. |
| `pinned` | integer | yes | Files pinned to stay offline. |
| `total_bytes` | integer | yes | Bytes held locally. |

## `cache.warm`

Warm a path. Pin a path so its files download on the next sync.

version 1; kind operation; needs `cache:manage`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path_glob` | string | yes | The path or glob to download on the next sync. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path_glob` | string | yes | The path that is now pinned so its files download. |

## `config.push`

Merge a configuration fragment into a folder. Merge a fragment of `.cascade` rules into a folder: the pins and lifecycle policies it declares are applied, and a fragment with a rule outside the folder is refused whole.

version 1; kind operation; needs `config:push`; scoped by `/folder`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `body` | string | yes | The fragment itself. |
| `folder` | string | yes | The folder the fragment is rooted at. |
| `format` | any | yes | How the fragment is written. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `summary` | string | yes | The engine's account of the merge. |

## `config.show`

Show a directory's resolved configuration. What the `.cascade` files that apply to a directory resolve to: its ignore rules, pins and cache limits.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path` | string | yes | The directory. Its own files and those of the directories above it apply. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cache` | object or null | no | The cache limits a directory's configuration sets. |
| `ignores` | array | yes |  |
| `path` | string | yes |  |
| `pins` | array | yes | The paths the configuration pins. |

## `config.validate`

Validate the `.cascade` files in a tree. Check every `.cascade` file under a directory in each format the daemon reads. It fails on the first file the daemon would refuse.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path` | string or null | no | The directory the tree starts at, the current directory when left out. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `directories` | array | yes |  |

## `daemon.restart`

Restart the daemon's cache manager. Restart the daemon's cache-manager worker. It asks for confirmation first.

version 1; kind operation; needs `lifecycle:control`; scoped by `/scope`; confirmation; destructive; offered on the HTTP API and network MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `scope` | string | yes | A folder scope the caller holds `lifecycle:control` over. A node-wide scope never satisfies it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `summary` | string | yes | What the daemon reports having done. |

## `daemon.stop`

Stop the daemon's workers. Signal the daemon's cache eviction and backend sync to stop. It asks for confirmation first.

version 1; kind operation; needs `lifecycle:control`; scoped by `/scope`; confirmation; destructive; idempotent; offered on the HTTP API and network MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `scope` | string | yes | A folder scope the caller holds `lifecycle:control` over. A node-wide scope never satisfies it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `summary` | string | yes | What the daemon reports having done. |

## `file.archive`

Archive a directory. Every file under a directory of a folder, as a gzipped tar built and sent one file at a time.

version 1; kind content; needs `data:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names. |
| `length` | integer or null | no | The length in bytes, when known. |
| `location` | string or null | no | Where a write landed when that is not the path it named, because it was kept as a conflict copy. |
| `media_type` | string | yes | The type of the bytes. |

## `file.mkdir`

Make a directory. Create a directory in a folder. Its parent must exist.

version 1; kind operation; needs `data:write`; scoped by `/folder`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names, when known. |
| `id` | string or null | no | The id the node addresses the entry by, where it has one: the browser node lists a directory by passing its id as the folder. Absent on a node that addresses entries by folder and path. |
| `kind` | string | yes | Whether an entry is a file or a directory. |
| `mtime` | string or null | no | When it was last modified, as RFC 3339, when known. |
| `name` | string | yes | The entry's own name. |
| `path` | string | yes | Its path within the folder. |
| `size` | integer or null | no | The size in bytes. A directory has none, and neither has a file its backend records no size for. |

## `file.move`

Move or rename an entry. Move a file or directory to another path of the same backend, or rename it. A move does not cross backends.

version 1; kind operation; needs `data:write`; scoped by `/folder`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `from` | string | yes | The entry's path within the folder. |
| `to` | string | yes | The path it takes within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names, when known. |
| `id` | string or null | no | The id the node addresses the entry by, where it has one: the browser node lists a directory by passing its id as the folder. Absent on a node that addresses entries by folder and path. |
| `kind` | string | yes | Whether an entry is a file or a directory. |
| `mtime` | string or null | no | When it was last modified, as RFC 3339, when known. |
| `name` | string | yes | The entry's own name. |
| `path` | string | yes | Its path within the folder. |
| `size` | integer or null | no | The size in bytes. A directory has none, and neither has a file its backend records no size for. |

## `file.read`

Read a file. A file's bytes with its type and version. A request that names the version it holds is answered without the bytes when it is current.

version 1; kind content; needs `data:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names. |
| `length` | integer or null | no | The length in bytes, when known. |
| `location` | string or null | no | Where a write landed when that is not the path it named, because it was kept as a conflict copy. |
| `media_type` | string | yes | The type of the bytes. |

## `file.remove`

Remove a file or directory. Delete a file or a directory from a folder, in the backend itself. It asks for confirmation first.

version 1; kind operation; needs `data:write`; scoped by `/folder`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes |  |
| `path` | string | yes | The path that held the entry. |

## `file.write`

Write a file. Replace a file's bytes or create the file. A write that names the version it replaces lands only over that version. One that names none is an edit of the version the caller last read, and a version another device wrote since is kept as a conflict copy, which the result names.

version 1; kind content; needs `data:write`; scoped by `/folder`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names. |
| `length` | integer or null | no | The length in bytes, when known. |
| `location` | string or null | no | Where a write landed when that is not the path it named, because it was kept as a conflict copy. |
| `media_type` | string | yes | The type of the bytes. |

## `folder.changes`

Watch a directory for changes. What the node applies to a directory's children as it syncs, with a cursor to resume from. When it has fallen behind what the node keeps it says to list the directory again.

version 1; kind subscription; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cursor` | integer or null | no | Report what happened after this cursor, as an earlier event gave it. Left out, only what happens from now on is reported. |
| `folder` | string | yes | The folder's id. |
| `path` | string | no | The directory in the folder, the folder's root when left out. |

**Output**

None.

## `folder.children`

List a folder's directory. The entries of one directory of a folder, a page at a time, sorted by name.

version 1; kind query; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cursor` | string or null | no | The `next_cursor` of the previous page. |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `limit` | integer or null | no | How many entries to return, at most 200 and 50 when left out. |
| `path` | string | no | The directory within the folder. The folder's root when left out. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `entries` | array | yes |  |
| `folder` | string | yes |  |
| `next_cursor` | string or null | no | The cursor of the next page, or nothing when this was the last. |
| `path` | string | yes |  |

## `folder.entry`

A folder entry's metadata. One file's or directory's metadata, with the version a conditional write names.

version 1; kind query; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `etag` | string or null | no | The version a conditional write names, when known. |
| `id` | string or null | no | The id the node addresses the entry by, where it has one: the browser node lists a directory by passing its id as the folder. Absent on a node that addresses entries by folder and path. |
| `kind` | string | yes | Whether an entry is a file or a directory. |
| `mtime` | string or null | no | When it was last modified, as RFC 3339, when known. |
| `name` | string | yes | The entry's own name. |
| `path` | string | yes | Its path within the folder. |
| `size` | integer or null | no | The size in bytes. A directory has none, and neither has a file its backend records no size for. |

## `folder.holdings`

Where a file's blocks are held. Which holders have which blocks of a file and whether that meets the folder's replication policy, answered from indexes without reading the file.

version 1; kind query; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `path` | string | yes | The path within the folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `complete_holders` | integer | yes | How many holders that are not caches have every block. |
| `degraded` | boolean | yes | Some block has fewer copies than the policy requires. |
| `fewest_copies` | integer | yes | The fewest copies any block has on holders that are not caches. It is more than `complete_holders` when the file is spread over several holders by block range. |
| `holders` | array | yes | One entry per holder the node can see. |
| `path` | string | yes |  |
| `required_copies` | integer or null | no | The copies of every block the replication policy requires, when one applies. |

## `folder.replication`

A folder's verified replication. The verified copy counts of the folder's last placement pass: files meeting the minimum, how many are placed by block range because too few targets have room for them whole, how many are under-replicated, the first of those by path with their verified and pending holders, and the targets placement passed over. It fails when the folder's backend places no copies or has not yet run a pass.

version 1; kind query; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `budgets` | object | no | The weight in bytes placement shared copies by this pass, per store target; a target missing here reported nothing and, while any is missing, copies are shared evenly. |
| `files` | integer | yes | Live files the pass placed. |
| `met_min_copies` | integer | yes | Files with at least `min_copies` verified copies of every block. |
| `pass` | integer | yes | Placement passes run since the backend started. |
| `promoted_files` | integer | yes | Files placed on a lower-ranked target because a named one stalled. |
| `split_files` | integer | no | Files placed by block range, because too few targets have room for the whole file. |
| `stalled_targets` | array | yes | Targets placement moved files away from because they stopped confirming copies. |
| `under_replicated` | array | yes | The first of those files by path, at most [`MAX_LISTED_UNDER_REPLICATED`] of them. |
| `under_replicated_files` | integer | yes | How many files are below `min_copies` verified copies, span fewer than `min_zones` zones, or are missing a copy on a `must_hold` target. |
| `zones` | object | no | The zone placement gave each store or cache target this pass, declared or inferred from the local link; a target missing here has none. |

## `folder.replication.watch`

Watch a folder's replication. The folder's verified replication after each placement pass, starting with the latest one: how many files meet their minimum copies and which fall short.

version 1; kind subscription; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder's id. |

**Output**

None.

## `folder.search`

Search a folder by name. The entries of a folder's root whose name contains the query, without regard to case.

version 1; kind query; needs `status:read`; scoped by `/folder`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string | yes | The folder id `backend.list` shows. |
| `limit` | integer or null | no | How many entries to return, at most 200 and 50 when left out. |
| `query` | string | yes | A substring of the entry's name, matched without regard to case. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `entries` | array | yes |  |
| `folder` | string | yes |  |
| `query` | string | yes |  |

## `grant.add`

Confer authority on a device. Give a device capabilities over a folder or the whole node, for a time or until revoked. A caller can confer only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

version 1; kind operation; needs `grant:admin`; scoped by `/scope`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `capabilities` | array | yes | The capabilities to confer, as their wire names such as `status:read`. One grant is made for each. |
| `expires` | string or null | no | When the grants lapse, as an RFC 3339 timestamp. They never lapse when this is left out, unless the conferrer's own authority does. |
| `grantee` | string | yes | The device to confer authority on. |
| `scope` | string | yes | The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never conferred node-wide. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `grants` | array | yes |  |

## `grant.list`

List grants. The capability grants held on this node: who may do what, over which scope, until when.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `grants` | array | yes |  |

## `grant.revoke`

Withdraw a grant. Withdraw a grant by the id `grant.list` shows. Tokens issued under it stop working at once.

version 1; kind operation; needs `grant:admin`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | integer | yes | The row id `grant.list` shows. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `revoked` | boolean | yes | The grant was there and is gone. |

## `membership.import`

Take over a group's records. Take over the records of a wire-mesh group, from wherever they were obtained: each proves itself. A removal among them counts from the next frame on. Import a new statement of the group's freshness signers before the last one ends, or the group's members are refused until one arrives.

version 1; kind operation; needs `grant:admin`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `group` | string | yes | The group's id: 64 lowercase hexadecimal digits. |
| `records` | array | no | Its `group-record`s, each in base64: the admin chain and the admins' logs. The founding record has to be among them the first time. |
| `revocations` | array | no | `revocation-entry`s, each in base64, which end device certificates. |
| `signer_records` | array | no | Its `group-signer-record`s, each in base64: the statements that its records are the last, and what else its freshness signers sign. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `group` | object | yes | The group afterwards. |
| `new` | integer | yes | How many records were new here. |
| `not_taken` | array | yes | The records that were not taken over, which stopped none of the others. |

## `membership.link`

Link a peer to a group. Make what a peer is granted here depend on its membership of a wire-mesh group. It is restricted (`share.restrict`), so it has only what it is granted, and it can use that only while it is a member by records known to be current. Once it is removed from the group it reads, writes and calls nothing on this node.

version 1; kind operation; needs `grant:admin`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `certificate` | string | yes | The peer's TLS certificate in PEM, which `cascade p2p-identity --certificate` prints on its node for the folder's identity. Its device id and its wire-mesh id are both derived from it. |
| `device_certificate` | string or null | no | The wire-mesh device certificate, in base64, that says which member's device the peer is. Leave it out when the peer's own key is the member's. Link the peer again with a renewed one before it lapses. |
| `group` | string | yes | The group's id: 64 lowercase hexadecimal digits. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `admitted` | boolean | yes | Whether it may use what it is granted now. |
| `group` | string | yes | The group it is linked to. |
| `has_device_certificate` | boolean | yes | Whether a device certificate says whose device it is. |
| `key_id` | string | yes | The wire-mesh id of its key, which the group's admins admit when the peer's own key is the member's. |
| `peer` | string | yes | The peer's device id. |
| `refusal` | string or null | no | Why it may not. |

## `membership.list`

List linked peers. The peers linked to a wire-mesh group, whether each is admitted now and why not, and what this node holds of their groups.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `groups` | array | yes | The groups they are linked to whose records this node holds. |
| `links` | array | yes |  |

## `membership.unlink`

End a peer's link to its group. Stop asking for a peer's membership. It stays restricted and can use what it is still granted, also when it was removed from the group, so withdraw its grants first if it should have nothing.

version 1; kind operation; needs `grant:admin`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `peer` | string | yes | The device id of the peer. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `unlinked` | boolean | yes | Whether the peer had a link. |

## `node.identity`

Show this node's identity. The device id peers know this node by, and the certificate it is derived from. It needs a P2P backend, and the identity is created the first time anything uses it.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `certificate` | string | yes | The TLS certificate in PEM that the device id is derived from. It is public: give it to a node whose owner links this one to a group (`membership.link`). |
| `device_id` | string | yes | The id peers know this node by in its first peer-to-peer folder. Each folder has its own. |

## `node.status`

Node status. Whether the Cascade daemon is running, and the backends it serves.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `backends` | array | yes | The registered backends, when it is running. |
| `pid` | integer or null | no | Its process id, when it is running. |
| `running` | boolean | yes | The daemon is running. |

## `peer.list`

List known peers. Every peer this node knows, whether it is online, and what each may read and write in each folder.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `peers` | array | yes |  |

## `pin.add`

Pin a path. Keep a path available offline: its files are downloaded and kept until it is unpinned.

version 1; kind operation; needs `pin:write`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path_glob` | string | yes | The path or glob to keep offline. |
| `recursive` | boolean | no | Pin everything beneath it too. On unless turned off. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | The rule now differs from what it was: it was added, or it was removed. |
| `path_glob` | string | yes | The path or glob the change was about. |

## `pin.list`

List pinned paths. The paths this node keeps downloaded.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `pins` | array | yes |  |

## `pin.remove`

Unpin a path. Stop keeping a path offline. Its cached files stay until the cache gives them back.

version 1; kind operation; needs `pin:write`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path_glob` | string | yes | The path or glob that was pinned. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | The rule now differs from what it was: it was added, or it was removed. |
| `path_glob` | string | yes | The path or glob the change was about. |

## `policy.list`

List lifecycle policies. The policies that decide when the cache gives files back on its own, highest priority first.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `policies` | array | yes |  |

## `policy.remove`

Remove a lifecycle policy. Remove a lifecycle policy by the id `policy.list` shows.

version 1; kind operation; needs `policy:set`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | integer | yes | The row id `policy.list` shows. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `removed` | boolean | yes | The policy was there and is gone. |

## `policy.set`

Set a lifecycle policy. Add a policy for a path glob: the longest a file may sit in the cache and the largest file it keeps. It takes effect the next time the cache evicts.

version 1; kind operation; needs `policy:set`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `max_age_secs` | integer or null | no | The most seconds a file may sit in the cache before it is evicted. |
| `max_file_size` | integer or null | no | The largest file, in bytes, the cache keeps. |
| `path_glob` | string | yes | The path glob the policy applies to. |
| `priority` | integer | no | Which policy wins when two match: the higher. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | integer | yes | The row id a removal names. |
| `max_age_secs` | integer or null | no | The most seconds a file may sit in the cache before it is evicted. |
| `max_file_size` | integer or null | no | The largest file, in bytes, the cache keeps. |
| `path_glob` | string | yes | The path glob the policy applies to. |
| `priority` | integer | yes | Which policy wins when two match: the higher. |

## `process.open`

Run a process. A headless process on this node, in a folder, for as long as the stream lasts. Binary frames from the node are its output, each led by a byte that is 0 for standard output and 1 for standard error. Text frames carry JSON: signal from the caller, ready, exited and error from the node. Closing the stream ends the process.

version 1; kind stream; needs `exec:proc`; scoped by `/folder`; destructive; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `argv` | array | yes | The command and its arguments. The first is the program. |
| `env` | object | no | Variables set in addition to the node's own environment. |
| `folder` | string | yes | The folder the process runs in, which is its working directory and the scope the caller must hold `exec:proc` over. The root is refused. |

**Output**

None.

## `replica.add`

Keep a directory in sync with a shared folder. Add a replica: an ordinary directory kept in sync, both ways, with a folder of the shared tree. It takes effect at the next start of the daemon.

version 1; kind operation; needs `backend:manage`; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `conflicts` | string | no | What a file changed on both sides does: `fork` keeps the shared version at the path and the local one beside it as a conflict copy, `reject` changes neither side and reports the conflict. |
| `exclude` | array | no | Exclusion presets by name. Every preset applies when none is named, and `secrets` applies whether named or not. |
| `folder` | string | yes | The shared folder, as a path in the mounted tree (`<backend mount>/<folder>`). |
| `name` | string or null | no | The replica's name. It is the directory's name when left out. |
| `path` | string | yes | The directory to keep in sync. It must exist. |
| `poll_secs` | integer or null | no | Seconds between listings of the shared folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `conflicts` | string | yes | What a file changed on both sides does. |
| `exclude` | array | yes |  |
| `folder` | string | yes |  |
| `name` | string | yes |  |
| `path` | string | yes |  |
| `poll_secs` | integer or null | no |  |

## `replica.list`

List replicas. The directories this node keeps in sync with a shared folder, and how each is configured.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `replicas` | array | yes |  |

## `replica.remove`

Stop keeping a directory in sync. Remove a replica's entry and its state. The directory and the shared folder are left as they are.

version 1; kind operation; needs `backend:manage`; confirmation; destructive; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | string | yes | The replica's name. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | string | yes | The replica that was removed. |

## `replica.status`

Replica status. What the running daemon last reported for each replica, or for one. A replica the daemon has not reported on shows no progress.

version 1; kind query; needs `status:read`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | string or null | no | Only this replica. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `replicas` | array | yes |  |

## `session.describe`

Describe the calling session. Who is calling, the token it presented, and what it may do, as a hint for what to offer. It decides nothing: each capability checks the caller again.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `abilities` | object | yes | What the caller may do. |
| `session` | object | yes | How the caller came to be here. |
| `token` | object or null | no | The authority of the token it presented, when it presented one. |

## `share.add`

Share a folder with a peer. Let a peer read from, write into, or both read and write a peer-to-peer folder, for a time or until revoked. A caller can share only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

version 1; kind operation; needs `grant:admin`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `direction` | string | yes | Which way data may move: `read-only` lets the peer read from the folder, `write-only` lets it push into the folder, `read-write` allows both. |
| `expires` | string or null | no | When the share lapses, as an RFC 3339 timestamp. It never lapses when this is left out, unless the sharer's own authority does. |
| `folder` | string | yes | The name of a peer-to-peer folder this node has, as `backend.list` shows it. |
| `peer` | string | yes | The device id of the peer to share with. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `direction` | string | yes | Which way data may move between this node and the peer. |
| `folder` | string | yes |  |
| `folder_id` | string | yes | The id the folder goes by between peers. |
| `grants` | array | yes | The grants it is made of. |
| `peer` | string | yes |  |

## `share.list`

List shares. What each peer may do with the folders this node shares with it: read only, write only or both.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `folder` | string or null | no | Show only shares that cover this peer-to-peer folder. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `restricted_peers` | array | yes | The device ids of the restricted peers, which have no access beyond these shares and the data tokens they present. |
| `shares` | array | yes |  |

## `share.restrict`

Restrict a peer to its shares. Close a peer's data access by default: from the next frame on it reads and writes only the folders it holds a live share or data token for, and nothing once the last one is withdrawn or lapses. Restrict a guest before trusting its device, so that no folder is open to it in between.

version 1; kind operation; needs `grant:admin`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `peer` | string | yes | The device id of the peer. The node need not have met it, so a peer can be restricted before it is trusted. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | Whether that is a change. |
| `peer` | string | yes |  |
| `restricted` | boolean | yes | Whether it is restricted now. |

## `share.revoke`

Withdraw a share. Withdraw what a peer was shared over a peer-to-peer folder, in one direction or all. A peer left with no data grant over the folder returns to full sharing of it, the default for a trusted peer, unless it is restricted (`share.restrict`): then it has no access.

version 1; kind operation; needs `grant:admin`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `direction` | string or null | no | Withdraw only this direction. Every data grant the peer holds over the folder is withdrawn when this is left out. |
| `folder` | string | yes | The name of the peer-to-peer folder. |
| `peer` | string | yes | The device id of the peer. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `restricted` | boolean | yes | Whether the peer is restricted, so that it has no access where it holds no live grant. A peer that is not returns to full sharing of the folder once no data grant for it is left. |
| `revoked` | integer | yes | How many grants were withdrawn. |

## `share.unrestrict`

Stop restricting a peer. Give a peer the default for a trusted peer again: full sharing of every folder it holds no share of and has never presented a data token for.

version 1; kind operation; needs `grant:admin`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `peer` | string | yes | The device id of the peer. The node need not have met it, so a peer can be restricted before it is trusted. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | Whether that is a change. |
| `peer` | string | yes |  |
| `restricted` | boolean | yes | Whether it is restricted now. |

## `store.begin`

Begin storing a content. Set aside the space for a sealed content, or resume one, and learn which parts to send. Call it again once they are sent, until none is missing.

version 1; kind query; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | The content's root in base64, whose hash is the content's name. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `missing` | array | yes | The numbers of the parts that are missing, or of the first of them. All of the content is here when there are none. |

## `store.evict`

Evict a peer's content. Remove one content that a peer stored here, to have the space back. Its owner is not asked, and may have no other copy.

version 1; kind operation; needs `store:use`; confirmation; destructive; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes | The content's name. |
| `frozen` | boolean | no | Remove it although it is frozen. Its owner may be admitted again, and then finds it gone. |
| `owner` | string | yes | The device id of the peer that stored it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `removed` | boolean | yes | Whether there was one to remove. |

## `store.held`

List what you store here. What you may store on this machine, how much of that you use, and the contents.

version 1; kind query; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cap` | integer or null | no | The most bytes it may store, or nothing when it has no offer. |
| `contents` | array | yes |  |
| `used` | integer | yes | How many it does. |

## `store.offer`

Offer a peer space. Let a peer store content on this machine, up to a cap. It stores ciphertext and keeps the key, so this machine cannot read it, and sees only its size and when it is used. A peer has nothing until it is offered some.

version 1; kind operation; needs `store:use`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cap` | string | yes | The most its content may take here, such as `200GB` or `512MiB`. A plain number is bytes. It replaces what the peer was offered before, and removes nothing when that is less than it uses. |
| `peer` | string | yes | The device id of the peer. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cap` | integer | yes | The most bytes its content may take here. |
| `peer` | string | yes |  |
| `used` | integer | yes | How many it takes. |

## `store.publish`

Publish a file. Let every peer this machine trusts read a file, by the name this answers with, which is a hash that fixes every byte of it. It is not encrypted: publish what may be public, such as model weights. A restricted peer reads it too, and one that its group does not admit does not.

version 1; kind operation; needs `store:use`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `path` | string | yes | The file on this machine. A copy of it is kept, so it may change or go afterwards. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes | The content's name. |

## `store.put`

Store one part. Store one part of a content that was begun. Its hash has to be the one that names it, so the pages go before the chunks they name.

version 1; kind query; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bytes` | string | yes | Its bytes in base64. |
| `content` | string | yes |  |
| `part` | integer | yes | The part's number. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `part` | integer | yes |  |

## `store.read`

Read one part. Read one part of a content that you stored here, that its owner shared with you, or that this machine publishes.

version 1; kind query; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes |  |
| `part` | integer | yes | The part's number. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bytes` | string | yes | Its bytes in base64. Compare their hash with the one that names the part. |

## `store.remove`

Remove a content. Remove a content that you stored here. That it was removed cannot be proven to you: a copy that is left is unreadable once you destroy the key.

version 1; kind operation; needs `store:use`; destructive; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes | The content's name. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `removed` | boolean | yes | Whether there was one to remove. |

## `store.share`

Share a content. Let another device read a content that you stored here. It needs the key as well, which you give it yourself, and this machine has to trust it.

version 1; kind operation; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes |  |
| `reader` | string | yes | The device id of the peer that reads it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | That is a change. |
| `shared` | boolean | yes | It can read it now. |

## `store.status`

Show the store. What this machine offers its peers, what each stores and whether that is frozen, and what this machine publishes.

version 1; kind query; needs `store:use`; idempotent; offered on the command line and over local MCP only.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `offers` | array | yes |  |
| `published` | array | yes | What this node publishes itself. |
| `stored` | array | yes |  |

## `store.unpublish`

Stop publishing a file. Stop publishing a content and remove this machine's copy of it. Peers that read it keep theirs.

version 1; kind operation; needs `store:use`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes | The content's name. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `removed` | boolean | yes | Whether there was one to remove. |

## `store.unshare`

Stop sharing a content. Stop a device reading a content that you stored here. It keeps the key and whatever it read.

version 1; kind operation; needs `store:use`; idempotent; offered to peers over the node protocol only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `content` | string | yes |  |
| `reader` | string | yes | The device id of the peer that reads it. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `changed` | boolean | yes | That is a change. |
| `shared` | boolean | yes | It can read it now. |

## `store.withdraw`

Withdraw an offer of space. Let a peer store nothing more here. What it stored stays, and it can still read and remove it, until you evict it.

version 1; kind operation; needs `store:use`; idempotent; offered on the command line and over local MCP only.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `peer` | string | yes | The device id of the peer. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `withdrawn` | boolean | yes | Whether the peer had an offer. |

## `sync.progress`

Watch the sync. How far each backend's sync has got, counted in cycles and changes applied, and why the latest cycle failed when it did.

version 1; kind subscription; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

None.

## `terminal.open`

Open a terminal. An interactive terminal on this node, in a folder, for as long as the stream lasts. Binary frames from the caller are keystrokes, and binary frames from the node are output, each led by a byte naming its stream. Text frames carry JSON: resize and signal from the caller, ready, exited and error from the node. Closing the stream ends the session.

version 1; kind stream; needs `exec:pty`; scoped by `/folder`; destructive; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `cols` | integer or null | no | The width in columns, 80 when left out. |
| `folder` | string | yes | The folder the terminal opens in, which is its working directory and the scope the caller must hold `exec:pty` over. The root is refused. |
| `rows` | integer or null | no | The height in rows, 24 when left out. |
| `shell` | string or null | no | The shell to run. The node's default when left out. |

**Output**

None.

## `token.issue`

Issue a capability token. Mint a signed token that lets a device present one capability over a folder or the whole node until it lapses. A caller can issue only what it holds itself, over no wider a scope and for no longer than its own authority lasts. The token is a credential and is shown once.

version 1; kind operation; needs `grant:admin`; scoped by `/scope`; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bearer` | string | yes | The device that may present it. |
| `capability` | string | yes | The capability it confers, as its wire name such as `status:read`. |
| `expires` | string | yes | When it lapses, as an RFC 3339 timestamp. A token always lapses, and never later than the issuer's own authority. |
| `scope` | string | yes | The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never issued node-wide. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `bearer` | string | yes |  |
| `capability` | string | yes |  |
| `expires` | string | yes |  |
| `scope` | string | yes |  |
| `token` | string | yes | The signed token as JSON, for the bearer to carry. It is a credential: anyone who holds it and is the bearer can use it. Secret: never kept in an operation record. |
| `token_id` | string | yes | The handle a revoke names. |

## `token.list`

List issued tokens. The capability tokens this node issued, and whether each was revoked. A token's signature is never shown.

version 1; kind query; needs `status:read`; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

None.

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `tokens` | array | yes |  |

## `token.revoke`

Revoke a token. Revoke a token by the id `token.list` shows, with every session and token it approved or minted. It stops authorising at once.

version 1; kind operation; needs `grant:admin`; confirmation; destructive; idempotent; offered on the command line, MCP and the HTTP API.

**Input**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `token_id` | string | yes | The id `token.list` shows. |

**Output**

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `descendants_revoked` | integer | yes | How many sessions and tokens it approved or minted were revoked with it. |
| `revoked` | boolean | yes | The token was valid until now. |

