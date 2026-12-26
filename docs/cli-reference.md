<!-- Generated from the command tree by `cargo test -p cascade cli::reference`. Do not edit: change a command, then run the test with UPDATE_CLI_REFERENCE=1. -->

# Command line reference

Cross-platform cloud storage filesystem client

## Global options

| Argument | Required | Description |
| --- | --- | --- |
| `--config <CONFIG>` | no | Config directory path (or path to config.toml) Default: `~/.config/cascade`. |
| `-v, --verbose` | no | Increase verbosity (-v = debug, -vv = trace) |
| `-q, --quiet` | no | Suppress non-error output |

## Commands

### `cascade init`

Guided initial setup

```
cascade init [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--backend-type <BACKEND_TYPE>` | no | Backend type (gdrive, s3, local, p2p) |
| `--name <NAME>` | no | Name for this backend instance |
| `--mount-point <MOUNT_POINT>` | no | Mount point path |
| `--endpoint <ENDPOINT>` | no | S3 endpoint URL (for --backend-type s3) |
| `--bucket <BUCKET>` | no | S3 bucket name (for --backend-type s3) |
| `--region <REGION>` | no | S3 region (for --backend-type s3) |
| `--access-key-id <ACCESS_KEY_ID>` | no | S3 access key ID (for --backend-type s3) |
| `--secret-access-key <SECRET_ACCESS_KEY>` | no | S3 secret access key (for --backend-type s3) |
| `--client-id <CLIENT_ID>` | no | Google Drive `OAuth2` client ID (for --backend-type gdrive) |
| `--client-secret <CLIENT_SECRET>` | no | Google Drive `OAuth2` client secret (for --backend-type gdrive) |
| `--local-root <LOCAL_ROOT>` | no | Root directory for the local backend (for --backend-type local) |
| `--p2p-data-dir <P2P_DATA_DIR>` | no | P2P block-store data directory (for --backend-type p2p) |
| `--p2p-exposure <P2P_EXPOSURE>` | no | P2P discovery posture: lan-only, private, or public (for --backend-type p2p) |
| `--p2p-listen-addr <P2P_LISTEN_ADDR>` | no | P2P BEP listener address, e.g. 0.0.0.0:22000 (for --backend-type p2p) |
| `--p2p-relay-endpoint <P2P_RELAY_ENDPOINT>` | no | P2P relay endpoint host:port for WAN NAT traversal (for --backend-type p2p) |
| `--p2p-relay-secret <P2P_RELAY_SECRET>` | no | 64-char hex HMAC secret for the relay server (for --backend-type p2p) |

### `cascade start`

Start the daemon and mount all configured backends

```
cascade start [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--mount-point <MOUNT_POINT>` | no | Mount point override |
| `--no-mount` | no | Start the server without mounting the filesystem — useful for e2e testing against localhost |
| `--api-only` | no | Serve the HTTP API and no filesystem: nothing is mounted and no `WebDAV` or NFS server listens. Needs `--web` or `[web].enabled` |
| `--p2p` | no | Enable the P2P optimisation layer (overrides config.toml `[p2p].enabled`). When set, the daemon checks LAN peers for file blocks before falling back to the cloud backend |
| `--no-p2p` | no | Disable the P2P optimisation layer even if config.toml enables it |
| `--file-provider` | no | Serve the macOS File Provider RPC bridge instead of mounting over `WebDAV` or NFS. Stands up the File Provider Unix-socket server that the Swift extension connects to (`~/.config/cascade/fileprovider.sock`) and drives the sync runner to populate the state DB and change feed. The Swift host app must be built, codesigned, and have registered its File Provider domain separately — see `docs/fileprovider-smoke-test.md`. No effect on Linux or Windows. |
| `--web` | no | Serve the typed HTTP JSON API for the PWA alongside the mount. Overrides `[web].enabled` in config.toml |
| `--web-bind <WEB_BIND>` | no | Bind address for the HTTP API (default 127.0.0.1:7842, loopback only) |
| `--web-bundle-url <WEB_BUNDLE_URL>` | no | PWA bundle URL the daemon advertises in /v1/bundle |
| `--web-cors-origin <WEB_CORS_ORIGIN>` | no | Additional CORS origin to allow for the HTTP API (repeatable). The bundle's origin and the API's own loopback origins are always allowed; a wildcard `*` is refused |
| `--web-allowed-host <WEB_ALLOWED_HOST>` | no | Additional host name the HTTP API answers to (repeatable), such as the name a reverse proxy forwards. IP addresses and `localhost` are always accepted; requests naming any other host are refused |

### `cascade stop`

Stop the daemon and unmount

```
cascade stop
```

### `cascade restart`

Restart the daemon

```
cascade restart
```

### `cascade tui`

Open an interactive terminal UI (status + file browser + pin)

```
cascade tui
```

### `cascade backend-add`

Add a backend

```
cascade backend-add [OPTIONS] <BACKEND_TYPE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<BACKEND_TYPE>` | yes | Backend type (gdrive, s3, p2p) |
| `--name <NAME>` | no | Name for this backend instance |
| `--mount-path <MOUNT_PATH>` | no | Mount path (relative path in VFS, e.g. Work/Projects) |
| `--client-id <CLIENT_ID>` | no | OAuth client ID (gdrive only) |
| `--client-secret <CLIENT_SECRET>` | no | OAuth client secret (gdrive only) |

### `cascade backend-remove`

Remove a backend

```
cascade backend-remove <NAME>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | yes | Backend name |

### `cascade p2p-identity`

Print (or generate) the P2P backend's device identity for a data dir.

Used to bootstrap multi-node P2P clusters: read each node's device ID once, then write peer configs that reference them.

```
cascade p2p-identity [OPTIONS] --data-dir <DATA_DIR>
```

| Argument | Required | Description |
| --- | --- | --- |
| `--data-dir <DATA_DIR>` | yes | Directory holding the P2P identity files. Created if missing |
| `--certificate` | no | Print the identity's TLS certificate in PEM instead. It is public: another node's owner links this one to a group by it |

### `cascade backend-auth`

Authenticate a backend (runs `OAuth2` flow)

```
cascade backend-auth [OPTIONS] <NAME>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | yes | Backend name |
| `--client-id <CLIENT_ID>` | no | Override the OAuth client ID (takes priority over config and built-in) |
| `--client-secret <CLIENT_SECRET>` | no | Override the OAuth client secret (takes priority over config and built-in) |
| `--device-code` | no | Use the device code flow instead of the localhost redirect. Device code grants per-file access (drive.file scope) only |

### `cascade service`

Manage the Cascade daemon as an OS background service

```
cascade service [OPTIONS] <COMMAND>
```

| Argument | Required | Description |
| --- | --- | --- |
| `--user` | no | Install into the per-user scope (no administrator rights). This is the default; the flag is accepted for explicitness |
| `--system` | no | Install into the machine-wide scope (requires elevation). Linux only, as a systemd system unit; macOS and Windows refuse it with guidance |
| `--mount-watch-url <MOUNT_WATCH_URL>` | no | Manage the supervisor that keeps this loopback WebDAV endpoint mounted (see cascade mount-watch) instead of the daemon; needs --mount-watch-dir |
| `--mount-watch-dir <MOUNT_WATCH_DIR>` | no | The directory the supervised endpoint is mounted at; needs --mount-watch-url |

#### `cascade service install`

Write the service definition and register it with the OS

```
cascade service install
```

#### `cascade service uninstall`

Deregister the service and remove its definition

```
cascade service uninstall
```

#### `cascade service start`

Start the registered service

```
cascade service start
```

#### `cascade service stop`

Stop the registered service

```
cascade service stop
```

#### `cascade service status`

Show whether the service is registered and running

```
cascade service status
```

### `cascade mount-watch`

Keep a loopback WebDAV mount in place: mount it again when it goes missing

```
cascade mount-watch [OPTIONS] <URL> <DIR>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<URL>` | yes | Loopback endpoint to mount, with an explicit port and a trailing slash (for example http://localhost:8080/shared/) |
| `<DIR>` | yes | Absolute path of the directory the endpoint is mounted at; it must be an empty directory whenever nothing is mounted there |
| `--interval-secs <INTERVAL_SECS>` | no | Seconds between checks Default: `30`. |
| `--check` | no | Check once and fail when the mount is missing, without mounting |

### `cascade auth`

PWA authentication: pairing codes, device codes, and shared secrets

```
cascade auth <COMMAND>
```

#### `cascade auth pair`

Generate a pairing code for the web UI

```
cascade auth pair
```

#### `cascade auth device`

Approve device codes the web UI shows

```
cascade auth device <COMMAND>
```

##### `cascade auth device approve`

Approve a device code shown in the web UI, signing that browser in as this node's owner. Shows when and from where the code was requested and asks for confirmation

```
cascade auth device approve [OPTIONS] <CODE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CODE>` | yes | The device code shown in the web UI |
| `--yes` | no | Approve without asking, after checking the request details yourself (required when stdin is not a terminal) |

#### `cascade auth secret`

Generate the shared secret the web UI signs in with, shown once; only its hash is stored

```
cascade auth secret [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--rotate` | no | Replace the shared secret with a new one and revoke every session signed in with the old one |

### `cascade ls`

List the immediate children of a directory (no mount required)

```
cascade ls <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Directory path |

### `cascade cat`

Print a file's contents to stdout (no mount required)

```
cascade cat <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | File path |

### `cascade mkdir`

Create a directory (no mount required)

```
cascade mkdir <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Directory path |

### `cascade cp`

Copy a file (no mount required)

```
cascade cp <SRC> <DST>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<SRC>` | yes | Source path |
| `<DST>` | yes | Destination path |

### `cascade mv`

Move or rename an entry (no mount required)

```
cascade mv <SRC> <DST>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<SRC>` | yes | Source path |
| `<DST>` | yes | Destination path |

### `cascade rm`

Delete a file or directory (no mount required)

```
cascade rm <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Path to delete |

### `cascade remote`

Administer a remote node by its device ID

```
cascade remote [OPTIONS] <DEVICE_ID> <COMMAND>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<DEVICE_ID>` | yes | Device ID of the node to administer |
| `--token <TOKEN>` | no | Path to a signed capability token (JSON) to present, authorising the command without a live grant row on the node. Issue one with `cascade token issue` |

#### `cascade remote status`

Read the remote node's status

```
cascade remote status
```

#### `cascade remote pin`

Pin a path on the remote node

```
cascade remote pin <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Path to pin |

#### `cascade remote unpin`

Unpin a path on the remote node

```
cascade remote unpin <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Path to unpin |

#### `cascade remote cache`

Cache management on the remote node

```
cascade remote cache <COMMAND>
```

##### `cascade remote cache evict`

Run cache eviction on the remote node

```
cascade remote cache evict
```

##### `cascade remote cache warm`

Warm a path on the remote node (pins it so files download)

```
cascade remote cache warm <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Path to warm |

#### `cascade remote config`

Push a .cascade config fragment to the remote node

```
cascade remote config <COMMAND>
```

##### `cascade remote config push`

Push a .cascade fragment file, merging it into the node's rule set

```
cascade remote config push [OPTIONS] <FILE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FILE>` | yes | Path to the local .cascade fragment file (its extension selects the format: .toml/.yaml/.json, else gitignore-style) |
| `--scope <SCOPE>` | no | Folder the fragment applies to (defaults to the node root) |

#### `cascade remote policy`

Lifecycle policy management on the remote node

```
cascade remote policy <COMMAND>
```

##### `cascade remote policy set`

Set a lifecycle policy over a path glob on the remote node

```
cascade remote policy set [OPTIONS] <PATH>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | yes | Path glob the policy applies to |
| `--max-age-secs <MAX_AGE_SECS>` | no | Maximum file age before eviction, in seconds |
| `--max-file-size <MAX_FILE_SIZE>` | no | Maximum file size before eviction, in bytes |
| `--priority <PRIORITY>` | no | Priority — higher wins when policies overlap Default: `0`. |

#### `cascade remote backend`

Backend management on the remote node

```
cascade remote backend <COMMAND>
```

##### `cascade remote backend add`

Register a backend on the remote node

```
cascade remote backend add --mount-path <MOUNT_PATH> --config-file <CONFIG_FILE> <NAME> <BACKEND_TYPE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | yes | Backend name (its identifier and config file stem) |
| `<BACKEND_TYPE>` | yes | Backend type (gdrive, s3, p2p, …) |
| `--mount-path <MOUNT_PATH>` | yes | VFS mount path the backend is mounted at (the authorised scope) |
| `--config-file <CONFIG_FILE>` | yes | Path to the local TOML config fragment for the backend |

##### `cascade remote backend remove`

Remove a registered backend from the remote node

```
cascade remote backend remove --mount-path <MOUNT_PATH> <NAME>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | yes | Backend name to remove |
| `--mount-path <MOUNT_PATH>` | yes | VFS mount path the backend occupied (the authorised scope) |

#### `cascade remote restart`

Restart the remote node's background workers

```
cascade remote restart --scope <SCOPE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `--scope <SCOPE>` | yes | Folder scope the lifecycle:control grant covers (no wildcard — a dangerous capability needs an explicit folder) |

#### `cascade remote stop`

Stop the remote node's background workers

```
cascade remote stop --scope <SCOPE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `--scope <SCOPE>` | yes | Folder scope the lifecycle:control grant covers (no wildcard — a dangerous capability needs an explicit folder) |

#### `cascade remote grant`

Delegate or revoke grants on the remote node

```
cascade remote grant <COMMAND>
```

##### `cascade remote grant add`

Delegate a grant to another device on the remote node

```
cascade remote grant add [OPTIONS] --cap <CAP> --scope <SCOPE> <GRANTEE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<GRANTEE>` | yes | Device ID of the grantee |
| `--cap <CAP>` | yes | Capability to confer, in its wire form (e.g. status:read) |
| `--scope <SCOPE>` | yes | Scope: a folder path, or `*` for node-wide |
| `--expires <EXPIRES>` | no | Optional RFC 3339 expiry timestamp |

##### `cascade remote grant revoke`

Revoke a grant on the remote node by its row id

```
cascade remote grant revoke --scope <SCOPE> <GRANT_ID>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<GRANT_ID>` | yes | Grant row id (as shown by the node's `grant list`) |
| `--scope <SCOPE>` | yes | Folder scope the caller's grant:admin grant covers |

#### `cascade remote exec`

Run a one-shot command on the remote node (requires exec:pty grant)

```
cascade remote exec [OPTIONS] <ARGV>...
```

| Argument | Required | Description |
| --- | --- | --- |
| `--cwd <CWD>` | no | Working directory — the scope the exec:pty grant covers |
| `<ARGV>` | yes | The command and its arguments (after --) |

#### `cascade remote shell`

Open an interactive shell on the remote node (requires exec:pty grant)

```
cascade remote shell [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--cwd <CWD>` | no | Working directory — the scope the exec:pty grant covers |
| `--shell <SHELL>` | no | Shell to launch (absent uses the node's default) |

#### `cascade remote call`

Call a capability on the remote node, as this device. Takes the capability commands listed at the top level, such as `status` or `grant add`, with the same options.

```
cascade remote call <COMMAND>
```

### `cascade adopt`

Bring an existing directory under Cascade without changing it

```
cascade adopt <COMMAND>
```

#### `cascade adopt manifest`

Print a manifest of a directory's files (path, size, SHA-256, modification time in nanoseconds), one tab-separated line each

The walk and the exclusions are the ones `adopt run` uses, so the manifest lists exactly the files an adoption would offer. Nothing is written but standard output; a file that cannot be read or whose name holds a tab or a newline is reported on standard error and makes the exit status non-zero after every other line has been printed.

```
cascade adopt manifest [OPTIONS] <DIR>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<DIR>` | yes | The directory to list |
| `--keep-regenerable` | no | List the directories a build or a package manager recreates instead of leaving them out; credential files are always left out |

#### `cascade adopt plan`

What adopting a directory would index, without reading content or writing anything: the files and bytes, what the exclusions leave out, and the largest files.

```
cascade adopt plan [OPTIONS] [DIR]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<DIR>` | no | The directory to adopt. |
| `--keep-regenerable <KEEP_REGENERABLE>` | no | Index the directories a build or a package manager recreates (`node_modules`, `target` beside a `Cargo.toml`, virtual environments, caches) instead of leaving them out. Credential files are always left out. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade adopt run`

Copy a directory's files into a shared tree over WebDAV without replacing anything already there. A file whose path holds the same bytes is skipped; one whose path holds other bytes is stored under .hosts/<origin>/<path>, or beside an earlier content there under <name>.adopt-<digest>.<extension>. Running it again changes nothing, so a stopped run is finished by running it again. A path that is taken is compared by the content digest the server sends, so no stored content is downloaded; only a server that sends no digest has the content read back. Progress (files and bytes done, each outcome, the rate) is reported every 1000 files or 10 seconds.

```
cascade adopt run [OPTIONS] [DIR]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--concurrency <CONCURRENCY>` | no | Files stored at once. |
| `<DIR>` | no | The directory to adopt. It is only read. |
| `--dry-run <DRY_RUN>` | no | Compare against the shared tree and report what would be stored, without writing anything. |
| `--keep-regenerable <KEEP_REGENERABLE>` | no | Index the directories a build or a package manager recreates instead of leaving them out. Credential files are always left out. |
| `--origin <ORIGIN>` | no | Name of this host, used in the variant path `.hosts/<origin>/` (letters, digits, `.`, `_`, `-`). |
| `--url <URL>` | no | Base URL of the shared tree's `WebDAV` endpoint, with a trailing slash. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade grant`

```
cascade grant <COMMAND>
```

#### `cascade grant audit`

Every refusal and every change made through the management plane, oldest first. A row names the capability and never its input.

```
cascade grant audit [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade grant add`

Give a device capabilities over a folder or the whole node, for a time or until revoked. A caller can confer only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

```
cascade grant add [OPTIONS] [GRANTEE]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--cap <CAPABILITIES>` | no | The capabilities to confer, as their wire names such as `status:read`. One grant is made for each. |
| `--expires <EXPIRES>` | no | When the grants lapse, as an RFC 3339 timestamp. They never lapse when this is left out, unless the conferrer's own authority does. |
| `<GRANTEE>` | no | The device to confer authority on. |
| `--scope <SCOPE>` | no | The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never conferred node-wide. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade grant list`

The capability grants held on this node: who may do what, over which scope, until when.

```
cascade grant list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade grant revoke`

Withdraw a grant by the id `grant.list` shows. Tokens issued under it stop working at once.

```
cascade grant revoke [OPTIONS] [ID]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<ID>` | no | The row id `grant.list` shows. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade backend-list`

The backends registered on this node. Their configuration, which can hold credentials, is not shown.

```
cascade backend-list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade cache`

Cache management commands

```
cascade cache <COMMAND>
```

#### `cascade cache clear`

Unpin a path and revert its cached files to online-only. They stay on their backend.

```
cascade cache clear [OPTIONS] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | no | The path whose cached files revert to online-only. A file is matched when its name is the path or is beneath it. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade cache evict`

Give back cached files that lifecycle policy or the size limit selects, or with `all`, every file that is not pinned. Evicted files stay on their backend and download again when needed.

```
cascade cache evict [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--all <ALL>` | no | Give back every file that is not pinned, instead of only what lifecycle policy and the size limit select. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade cache status`

How many files are online-only, cached and pinned, and how many bytes are held locally.

```
cascade cache status [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade cache warm`

Pin a path so its files download on the next sync.

```
cascade cache warm [OPTIONS] [PATH-GLOB]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH-GLOB>` | no | The path or glob to download on the next sync. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade config`

Merge configuration into a folder

```
cascade config <COMMAND>
```

#### `cascade config push`

Merge a fragment of `.cascade` rules into a folder: the pins and lifecycle policies it declares are applied, and a fragment with a rule outside the folder is refused whole.

```
cascade config push [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--body <BODY>` | no | The fragment itself. |
| `--folder <FOLDER>` | no | The folder the fragment is rooted at. |
| `--format <FORMAT>` | no | How the fragment is written. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade config-show`

What the `.cascade` files that apply to a directory resolve to: its ignore rules, pins and cache limits.

```
cascade config-show [OPTIONS] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | no | The directory. Its own files and those of the directories above it apply. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade config-validate`

Check every `.cascade` file under a directory in each format the daemon reads. It fails on the first file the daemon would refuse.

```
cascade config-validate [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--path <PATH>` | no | The directory the tree starts at, the current directory when left out. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade folder`

Read and change what a folder holds

```
cascade folder <COMMAND>
```

#### `cascade folder mkdir`

Create a directory in a folder. Its parent must exist.

```
cascade folder mkdir [OPTIONS] [FOLDER] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `<PATH>` | no | The path within the folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade folder move`

Move a file or directory to another path of the same backend, or rename it. A move does not cross backends.

```
cascade folder move [OPTIONS] [FOLDER] [FROM] [TO]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `<FROM>` | no | The entry's path within the folder. |
| `<TO>` | no | The path it takes within the folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade folder remove`

Delete a file or a directory from a folder, in the backend itself. It asks for confirmation first.

```
cascade folder remove [OPTIONS] [FOLDER] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `<PATH>` | no | The path within the folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade folder children`

The entries of one directory of a folder, a page at a time, sorted by name.

```
cascade folder children [OPTIONS] [FOLDER] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--cursor <CURSOR>` | no | The `next_cursor` of the previous page. |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `--limit <LIMIT>` | no | How many entries to return, at most 200 and 50 when left out. |
| `<PATH>` | no | The directory within the folder. The folder's root when left out. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade folder entry`

One file's or directory's metadata, with the version a conditional write names.

```
cascade folder entry [OPTIONS] [FOLDER] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `<PATH>` | no | The path within the folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade folder holdings`

Which holders have which blocks of a file and whether that meets the folder's replication policy, answered from indexes without reading the file.

```
cascade folder holdings [OPTIONS] [FOLDER] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `<PATH>` | no | The path within the folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade folder replication`

The verified copy counts of the folder's last placement pass: files meeting the minimum, how many are placed by block range because too few targets have room for them whole, how many are under-replicated, the first of those by path with their verified and pending holders, and the targets placement passed over. It fails when the folder's backend places no copies or has not yet run a pass.

```
cascade folder replication [OPTIONS] [FOLDER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade folder search`

The entries of a folder's root whose name contains the query, without regard to case.

```
cascade folder search [OPTIONS] [FOLDER] [QUERY]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FOLDER>` | no | The folder id `backend.list` shows. |
| `--limit <LIMIT>` | no | How many entries to return, at most 200 and 50 when left out. |
| `<QUERY>` | no | A substring of the entry's name, matched without regard to case. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade membership`

```
cascade membership <COMMAND>
```

#### `cascade membership import`

Take over the records of a wire-mesh group, from wherever they were obtained: each proves itself. A removal among them counts from the next frame on. Import a new statement of the group's freshness signers before the last one ends, or the group's members are refused until one arrives.

```
cascade membership import [OPTIONS] [GROUP]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<GROUP>` | no | The group's id: 64 lowercase hexadecimal digits. |
| `--records <RECORDS>` | no | Its `group-record`s, each in base64: the admin chain and the admins' logs. The founding record has to be among them the first time. |
| `--revocations <REVOCATIONS>` | no | `revocation-entry`s, each in base64, which end device certificates. |
| `--signer-records <SIGNER_RECORDS>` | no | Its `group-signer-record`s, each in base64: the statements that its records are the last, and what else its freshness signers sign. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade membership link`

Make what a peer is granted here depend on its membership of a wire-mesh group. It is restricted (`share.restrict`), so it has only what it is granted, and it can use that only while it is a member by records known to be current. Once it is removed from the group it reads, writes and calls nothing on this node.

```
cascade membership link [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--certificate <CERTIFICATE>` | no | The peer's TLS certificate in PEM, which `cascade p2p-identity --certificate` prints on its node for the folder's identity. Its device id and its wire-mesh id are both derived from it. |
| `--device-certificate <DEVICE_CERTIFICATE>` | no | The wire-mesh device certificate, in base64, that says which member's device the peer is. Leave it out when the peer's own key is the member's. Link the peer again with a renewed one before it lapses. |
| `--group <GROUP>` | no | The group's id: 64 lowercase hexadecimal digits. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade membership list`

The peers linked to a wire-mesh group, whether each is admitted now and why not, and what this node holds of their groups.

```
cascade membership list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade membership unlink`

Stop asking for a peer's membership. It stays restricted and can use what it is still granted, also when it was removed from the group, so withdraw its grants first if it should have nothing.

```
cascade membership unlink [OPTIONS] [PEER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PEER>` | no | The device id of the peer. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade node-identity`

The device id peers know this node by, and the certificate it is derived from. It needs a P2P backend, and the identity is created the first time anything uses it.

```
cascade node-identity [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade status`

Whether the Cascade daemon is running, and the backends it serves.

```
cascade status [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade peer`

The peers this node knows

```
cascade peer <COMMAND>
```

#### `cascade peer list`

Every peer this node knows, whether it is online, and what each may read and write in each folder.

```
cascade peer list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade pin`

Keep a path available offline: its files are downloaded and kept until it is unpinned.

```
cascade pin [OPTIONS] [PATH-GLOB]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH-GLOB>` | no | The path or glob to keep offline. |
| `--recursive <RECURSIVE>` | no | Pin everything beneath it too. On unless turned off. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade pin-list`

The paths this node keeps downloaded.

```
cascade pin-list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade unpin`

Stop keeping a path offline. Its cached files stay until the cache gives them back.

```
cascade unpin [OPTIONS] [PATH-GLOB]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH-GLOB>` | no | The path or glob that was pinned. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade policy`

Lifecycle policy management

```
cascade policy <COMMAND>
```

#### `cascade policy list`

The policies that decide when the cache gives files back on its own, highest priority first.

```
cascade policy list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade policy remove`

Remove a lifecycle policy by the id `policy.list` shows.

```
cascade policy remove [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--id <ID>` | no | The row id `policy.list` shows. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade policy set`

Add a policy for a path glob: the longest a file may sit in the cache and the largest file it keeps. It takes effect the next time the cache evicts.

```
cascade policy set [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--max-age-secs <MAX_AGE_SECS>` | no | The most seconds a file may sit in the cache before it is evicted. |
| `--max-file-size <MAX_FILE_SIZE>` | no | The largest file, in bytes, the cache keeps. |
| `--path-glob <PATH_GLOB>` | no | The path glob the policy applies to. |
| `--priority <PRIORITY>` | no | Which policy wins when two match: the higher. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade replica`

```
cascade replica <COMMAND>
```

#### `cascade replica add`

Add a replica: an ordinary directory kept in sync, both ways, with a folder of the shared tree. It takes effect at the next start of the daemon.

```
cascade replica add [OPTIONS] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--conflicts <CONFLICTS>` | no | What a file changed on both sides does: `fork` keeps the shared version at the path and the local one beside it as a conflict copy, `reject` changes neither side and reports the conflict. One of `fork`, `reject`. |
| `--exclude <EXCLUDE>` | no | Exclusion presets by name. Every preset applies when none is named, and `secrets` applies whether named or not. |
| `--folder <FOLDER>` | no | The shared folder, as a path in the mounted tree (`<backend mount>/<folder>`). |
| `--name <NAME>` | no | The replica's name. It is the directory's name when left out. |
| `<PATH>` | no | The directory to keep in sync. It must exist. |
| `--poll-secs <POLL_SECS>` | no | Seconds between listings of the shared folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade replica list`

The directories this node keeps in sync with a shared folder, and how each is configured.

```
cascade replica list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade replica remove`

Remove a replica's entry and its state. The directory and the shared folder are left as they are.

```
cascade replica remove [OPTIONS] [NAME]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | no | The replica's name. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade replica status`

What the running daemon last reported for each replica, or for one. A replica the daemon has not reported on shows no progress.

```
cascade replica status [OPTIONS] [NAME]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<NAME>` | no | Only this replica. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade session`

The calling session

```
cascade session <COMMAND>
```

#### `cascade session describe`

Who is calling, the token it presented, and what it may do, as a hint for what to offer. It decides nothing: each capability checks the caller again.

```
cascade session describe [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

### `cascade share`

```
cascade share <COMMAND>
```

#### `cascade share add`

Let a peer read from, write into, or both read and write a peer-to-peer folder, for a time or until revoked. A caller can share only what it holds itself, over no wider a scope and for no longer than its own authority lasts.

```
cascade share add [OPTIONS] [PEER] [FOLDER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--direction <DIRECTION>` | no | Which way data may move: `read-only` lets the peer read from the folder, `write-only` lets it push into the folder, `read-write` allows both. One of `read-only`, `write-only`, `read-write`. |
| `--expires <EXPIRES>` | no | When the share lapses, as an RFC 3339 timestamp. It never lapses when this is left out, unless the sharer's own authority does. |
| `<FOLDER>` | no | The name of a peer-to-peer folder this node has, as `backend.list` shows it. |
| `<PEER>` | no | The device id of the peer to share with. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade share list`

What each peer may do with the folders this node shares with it: read only, write only or both.

```
cascade share list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--folder <FOLDER>` | no | Show only shares that cover this peer-to-peer folder. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade share restrict`

Close a peer's data access by default: from the next frame on it reads and writes only the folders it holds a live share or data token for, and nothing once the last one is withdrawn or lapses. Restrict a guest before trusting its device, so that no folder is open to it in between.

```
cascade share restrict [OPTIONS] [PEER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PEER>` | no | The device id of the peer. The node need not have met it, so a peer can be restricted before it is trusted. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade share revoke`

Withdraw what a peer was shared over a peer-to-peer folder, in one direction or all. A peer left with no data grant over the folder returns to full sharing of it, the default for a trusted peer, unless it is restricted (`share.restrict`): then it has no access.

```
cascade share revoke [OPTIONS] [PEER] [FOLDER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--direction <DIRECTION>` | no | Withdraw only this direction. Every data grant the peer holds over the folder is withdrawn when this is left out. One of `read-only`, `write-only`, `read-write`. |
| `<FOLDER>` | no | The name of the peer-to-peer folder. |
| `<PEER>` | no | The device id of the peer. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade share unrestrict`

Give a peer the default for a trusted peer again: full sharing of every folder it holds no share of and has never presented a data token for.

```
cascade share unrestrict [OPTIONS] [PEER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PEER>` | no | The device id of the peer. The node need not have met it, so a peer can be restricted before it is trusted. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade store`

Store encrypted content with peers, and store and publish content for them

```
cascade store <COMMAND>
```

#### `cascade store keep`

Encrypt a file and store it with peers that offer this machine space. The key stays here: without this machine's record of it the copies cannot be read

```
cascade store keep [OPTIONS] --on <ON> <FILE>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<FILE>` | yes | The file to store |
| `--on <ON>` | yes | Device ids of the peers to use, in order of preference |
| `--copies <COPIES>` | no | How many peers are to have a copy Default: `2`. |
| `--name <NAME>` | no | What to call it in this machine's record, the file's name when left out. Peers are not told |

#### `cascade store kept`

List the content this machine stores with its peers

```
cascade store kept
```

#### `cascade store repair`

Make lost copies of a content again, from a copy that is left

```
cascade store repair [OPTIONS] <CONTENT>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | yes | The content's name, as `store keep` printed it |
| `--on <ON>` | no | Device ids of more peers to use, after those that are to have a copy already |
| `--copies <COPIES>` | no | Change how many peers are to have a copy |

#### `cascade store share`

Let a peer read a content, and write the reference it needs. The reference holds the key: give it to that peer over something private

```
cascade store share --with <WITH> --out <OUT> <CONTENT>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | yes | The content's name |
| `--with <WITH>` | yes | The device id of the peer that is to read it |
| `--out <OUT>` | yes | The file to write the reference to, private to you. It must not exist |

#### `cascade store unshare`

Stop a peer reading a content. It keeps the key and whatever it read

```
cascade store unshare --with <WITH> <CONTENT>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | yes | The content's name |
| `--with <WITH>` | yes | The device id of the peer |

#### `cascade store fetch`

Read a content from whichever peer has it, checking every byte against its name

```
cascade store fetch [OPTIONS] --out <OUT> <CONTENT>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | yes | The content's name, or the file of a reference that was shared with you |
| `--from <FROM>` | no | Device ids of peers to ask, before those the record or the reference names |
| `--out <OUT>` | yes | The file to write. It must not exist |

#### `cascade store forget`

Remove every copy of a content and destroy its key

```
cascade store forget [OPTIONS] <CONTENT>
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | yes | The content's name |
| `--anyway` | no | Destroy the key although a peer could not be asked to remove its copy, which nobody can read from then on |

#### `cascade store evict`

Remove one content that a peer stored here, to have the space back. Its owner is not asked, and may have no other copy.

```
cascade store evict [OPTIONS] [OWNER] [CONTENT]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | no | The content's name. |
| `--frozen <FROZEN>` | no | Remove it although it is frozen. Its owner may be admitted again, and then finds it gone. |
| `<OWNER>` | no | The device id of the peer that stored it. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade store offer`

Let a peer store content on this machine, up to a cap. It stores ciphertext and keeps the key, so this machine cannot read it, and sees only its size and when it is used. A peer has nothing until it is offered some.

```
cascade store offer [OPTIONS] [PEER] [CAP]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CAP>` | no | The most its content may take here, such as `200GB` or `512MiB`. A plain number is bytes. It replaces what the peer was offered before, and removes nothing when that is less than it uses. |
| `<PEER>` | no | The device id of the peer. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade store publish`

Let every peer this machine trusts read a file, by the name this answers with, which is a hash that fixes every byte of it. It is not encrypted: publish what may be public, such as model weights. A restricted peer reads it too, and one that its group does not admit does not.

```
cascade store publish [OPTIONS] [PATH]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PATH>` | no | The file on this machine. A copy of it is kept, so it may change or go afterwards. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade store status`

What this machine offers its peers, what each stores and whether that is frozen, and what this machine publishes.

```
cascade store status [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade store unpublish`

Stop publishing a content and remove this machine's copy of it. Peers that read it keep theirs.

```
cascade store unpublish [OPTIONS] [CONTENT]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<CONTENT>` | no | The content's name. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade store withdraw`

Let a peer store nothing more here. What it stored stays, and it can still read and remove it, until you evict it.

```
cascade store withdraw [OPTIONS] [PEER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<PEER>` | no | The device id of the peer. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

### `cascade token`

```
cascade token <COMMAND>
```

#### `cascade token issue`

Mint a signed token that lets a device present one capability over a folder or the whole node until it lapses. A caller can issue only what it holds itself, over no wider a scope and for no longer than its own authority lasts. The token is a credential and is shown once.

```
cascade token issue [OPTIONS] [BEARER]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<BEARER>` | no | The device that may present it. |
| `--cap <CAPABILITY>` | no | The capability it confers, as its wire name such as `status:read`. |
| `--expires <EXPIRES>` | no | When it lapses, as an RFC 3339 timestamp. A token always lapses, and never later than the issuer's own authority. |
| `--scope <SCOPE>` | no | The scope: a folder path, or `*` for the whole node. Dangerous capabilities and the data verbs are never issued node-wide. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

#### `cascade token list`

The capability tokens this node issued, and whether each was revoked. A token's signature is never shown.

```
cascade token list [OPTIONS]
```

| Argument | Required | Description |
| --- | --- | --- |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |

#### `cascade token revoke`

Revoke a token by the id `token.list` shows, with every session and token it approved or minted. It stops authorising at once.

```
cascade token revoke [OPTIONS] [TOKEN-ID]
```

| Argument | Required | Description |
| --- | --- | --- |
| `<TOKEN-ID>` | no | The id `token.list` shows. |
| `--input-json <JSON>` | no | The whole input as JSON, instead of options |
| `--json` | no | Print the result as JSON |
| `-y, --yes` | no | Confirm without being asked |
| `--key <KEY>` | no | An idempotency key, so a retry does not repeat the operation |

