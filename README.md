# Cascade

[![CI](https://img.shields.io/github/actions/workflow/status/ExaDev/cascade/ci.yml?branch=main&label=CI)](https://github.com/ExaDev/cascade/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ExaDev/cascade?sort=semver)](https://github.com/ExaDev/cascade/releases/latest)
[![License](https://img.shields.io/github/license/ExaDev/cascade)](LICENSE)
[![GitHub](https://img.shields.io/badge/GitHub-181717?logo=github&logoColor=white)](https://github.com/ExaDev/cascade)
[![Homebrew](https://img.shields.io/badge/Homebrew-FBB040?logo=homebrew&logoColor=white)](https://github.com/Mearman/homebrew-cascade)
[![Scoop](https://img.shields.io/badge/Scoop-205081?logo=data:image/svg%2Bxml%3Bbase64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI+PHBhdGggZD0iTTExIDJoMnY5aC0yek0xMiAyMmE3IDcgMCAwIDAgNy03SDVhNyA3IDAgMCAwIDcgN3oiIGZpbGw9IiNmZmYiLz48L3N2Zz4K&logoColor=white)](https://github.com/Mearman/scoop-cascade)

> Cross-platform cloud storage filesystem client built in Rust. On-demand file access, nested `.cascade` config with directory-walk precedence, offline pinning, policy-driven lifecycle management, P2P block sync, and multi-backend support. Uses native platform APIs (File Provider on macOS, ProjFS on Windows, FUSE on Linux) with NFS fallback — no kernel extensions required.

Rust (edition 2024) · Swift (macOS File Provider extension) · SQLite state · Tokio async runtime

## Why

Every cloud provider ships their own desktop client. They all share the same shape — pick a folder, sync it, hope your disk is bigger than the data. Google Drive for Desktop has a stream mode that loads files on demand, but it's macOS- and Windows-only, leaves you guessing what's actually local, and behaves badly offline. Dropbox, OneDrive, iCloud — same story, each with their own client, their own quirks, their own opinions about your filesystem layout.

[rclone](https://github.com/rclone/rclone) solves the cross-cloud unification well, but its mount story is per-OS fiddly: each platform needs its own filesystem driver, sometimes root, sometimes a separate install. The config is global; if you want different rules for `Work/` than `Personal/` you reach for a wrapper script.

Cascade is what happens when you want a single tool, with a single config language, that:

- Presents every backend — Google Drive, S3, the local filesystem — as one virtual tree under one mount point, mounted with the same shape on macOS, Linux, and Windows.
- Streams file content on demand. Directory listings work without downloading anything; only `open()` triggers a fetch.
- Uses the OS's native filesystem APIs — FSKit on macOS (15.4+), FUSE on Linux, WebDAV via the built-in `WebClient` on Windows — with no kernel extension, no admin escalation, no third-party driver.
- Takes its rules from `.cascade` files scattered through the tree (gitignore-style precedence), so behaviour can vary per directory without restarting anything.
- Mirrors the actual Drive web UI — `My Drive`, `Shared drives`, `Shared with me`, `Bin` — instead of pretending every account is one flat folder.

The bet is that one filesystem client that works the same on every laptop is more useful than five vendor clients plus a folder full of rclone scripts.

## Getting started

### Prerequisites

- Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (currently 1.96.0, edition 2024). `rustup` installs it automatically on first build.
    - **rustup (recommended)** — the project pins its Rust toolchain in `rust-toolchain.toml`. Install rustup from <https://rustup.rs/> so local builds, the pre-push hook, and CI all use the same compiler.
- macOS: Xcode Command Line Tools (for Swift File Provider and FSKit extensions). FSKit requires macOS 15.4+ (Sequoia).
- Linux: `fusermount3` for the FUSE presenter (`apt install fuse3` on Debian/Ubuntu, `dnf install fuse3` on RHEL/Fedora). The binary links no libfuse library. NFS fallback additionally needs `mount.nfs4` (`nfs-common` or `nfs-utils`) and root to mount.
- Windows: the built-in `WebClient` service for the WebDAV mount. It ships with Windows but is often set to manual start — `sc config WebClient start= auto` (in an elevated shell) makes it come up automatically. A native ProjFS presenter (`presenter-projfs`) is implemented and tried first by `cascade start` — it serves directory browsing and on-demand file reads through an engine-backed content provider — with WebDAV as the fallback if ProjFS cannot start (for example when the Client-ProjFS optional feature is disabled).

### Install

Pre-built binaries are published on each release from [GitHub Releases](https://github.com/ExaDev/cascade/releases).

- **macOS and Linux (Homebrew)**:

  ```bash
  brew install Mearman/cascade/cascade
  ```

  The formula, which CI publishes to the [tap repository](https://github.com/Mearman/homebrew-cascade), covers both `aarch64` and `x86_64` on macOS and Linux.

- **Linux (direct download)**: grab `cascade-aarch64-linux.tar.gz` or `cascade-x86_64-linux.tar.gz` from the release, extract, and place `cascade` on your `PATH`:

  ```bash
  curl -L https://github.com/ExaDev/cascade/releases/latest/download/cascade-x86_64-linux.tar.gz | tar -xz
  install -m 0755 cascade ~/.local/bin/
  ```

- **Windows (Scoop)**:

  ```powershell
  scoop bucket add cascade https://github.com/Mearman/scoop-cascade
  scoop install cascade
  ```

- **Windows (direct download)**: grab `cascade-x86_64-windows.zip` from the release, extract, and place `cascade.exe` on your `PATH`.

- **From source (any platform)**: see [Build](#build) below.

### Build

```bash
cargo build --release

# Specific presenter
cargo build --release --features presenter-nfs
cargo build --release --features presenter-fileprovider  # macOS only

# Including Swift extensions (macOS)
cargo build --release
xcodebuild -project swift/CascadeFileProvider.xcodeproj -scheme CascadeFileProviderHost -configuration Release -destination "platform=macOS" build
cd swift/CascadeFSKit && xcodebuild
```

The `Makefile` wraps the common workflows:

```bash
make release   # cargo build --release
make build     # cargo build (debug)
make start     # build then run the daemon
make stop      # stop a running daemon
make dev       # cargo watch with debug logging
make debug     # run the release binary with RUST_LOG=debug
```

### Run

```bash
cascade backend-add gdrive --name personal
cascade start
cascade status
cascade pin personal/Documents/Accounts/   # paths start with the backend's mount name
cascade stop
```

### Keeping a real directory in sync (replicas)

A replica keeps an ordinary directory, such as an Obsidian vault, in sync both ways with a folder of the shared tree, without a mount: the editor opens real files, and only the daemon talks to the network.

```bash
mkdir -p ~/Notes                                    # the directory must exist
cascade replica add ~/Notes --folder personal/notes   # the folder starts with a backend's mount name; every exclusion preset by default
cascade start                                       # replicas run with the daemon
cascade replica status                              # tracked, pending, conflicts, last error
cascade replica remove Notes                        # asks first (--yes skips); stops syncing, the directory is untouched
```

A file changed on both sides is kept twice: the shared version at its path and the local one beside it as `<name>.sync-conflict-<time>-<device>.<ext>` (`--conflicts reject` leaves both sides as they are and reports the conflict instead). Credential files are never synced, and the other presets leave out version control metadata, coding agents' session state, Obsidian's trash and its per-device layout and cache. `docs/design.md` ("Replicas") has the details.

### Running as a background service

`cascade service` manages the daemon as an OS background service. The default scope is per-user and requires no administrator rights: a launchd `LaunchAgent` on macOS, a systemd `--user` unit on Linux, and a logon Scheduled Task on Windows.

```bash
cascade service install    # write the service definition and register it
cascade service start      # start the registered service
cascade service status     # show whether the service is registered and running
cascade service stop       # stop the service
cascade service uninstall  # deregister the service and remove its definition
```

The scope is selected in this order: an explicit `--user` or `--system` flag, then inference from the session (an interactive GUI desktop session picks the user scope; a headless host picks the system scope), then — only when there is both a GUI desktop and a terminal — a prompt that defaults to the user scope. The chosen scope and the reason for it are always printed. The `--system` scope installs a machine-wide service: on Linux it writes a systemd system unit (requires root); on macOS and Windows it errors clearly — a system-scoped service in session 0 cannot drive File Provider, FSKit, ProjFS, or WebDAV, which all require a user session, and this is a documented platform limitation rather than a missing feature.

If you installed via Homebrew, `brew services start cascade` works out of the box — the formula ships a `service` block that delegates to `cascade start`.

The daemon exits cleanly with a log message when no backends are configured, so a freshly-installed service does not crash-loop before `cascade backend-add` has been run.

### Keeping a mounted endpoint in place (macOS)

Use this when an app reads and writes a directory that is a WebDAV mount of a Cascade endpoint you reach on a loopback port, for example the WebDAV endpoint of a daemon on another machine forwarded with `ssh -L 8080:127.0.0.1:<remote port> host`. You do not need it for the mount `cascade start` makes itself.

The problem it solves: on macOS a WebDAV mount is served by a helper process, `webdavfs_agent`. When that process exits, the mount disappears, the directory silently turns back into an empty local one and the app sees no data. `cascade mount-watch` watches the system mount table and mounts the endpoint again. It also makes the first mount when the directory exists, is empty and the endpoint answers. It runs on macOS only, because it drives the system `mount_webdav`. It refuses a directory under a coding agent's session directory (`~/.claude/projects`, `~/.codex/sessions` and the like): those are scanned by the agents and their servers, and a scan that opens the mount can block every worker thread of a server.

Before you start, have two things: the endpoint URL on `localhost` or `127.0.0.1` with a trailing slash (`http://localhost:8080/shared/`, where `/shared/` is the path the endpoint serves), and an absolute path to a directory that exists and is empty whenever nothing is mounted there.

```bash
# Supervise in the foreground: check every 30 seconds (--interval-secs changes it) and remount when the mount is missing.
# It prints nothing while the mount is healthy, logs a warning when it remounts and an error when it cannot. Stop it with Ctrl-C.
cascade mount-watch http://localhost:8080/shared/ /Users/me/project

# Check once: prints "ok: <dir> is mounted" and exits 0, or prints an error and exits 1 without mounting
cascade mount-watch --check http://localhost:8080/shared/ /Users/me/project
```

To keep it running in the background, register it as a service. This is a separate registration from the daemon's, one per directory:

```bash
cascade service install --mount-watch-url http://localhost:8080/shared/ --mount-watch-dir /Users/me/project
```

`install` registers the LaunchAgent and, because it is set to run at load, starts it. Run it from a Terminal in the logged-in desktop session (a login over SSH has no launchd GUI domain). The same `--mount-watch-url` and `--mount-watch-dir` flags go on `cascade service status`, `stop`, `start` and `uninstall` to address it. Its label is `io.cascade.mount-watch.` followed by the first sixteen hex digits of the SHA-256 of the normalised directory path, and its output goes to `mount-watch-<those digits>.out.log` and `.err.log` in the config directory (`~/.config/cascade` unless you pass `--config`). `cascade service status` prints launchd's report for the service, which names the label.

What it does and does not do:

- It reads the mount table, makes one HTTP liveness request to the endpoint and runs `mount_webdav`. It never opens a file through the mount, so it needs no privacy permission. macOS gates opening files on a network volume (the Network Volumes and Full Disk Access permissions) by the process that opens them, which is the app using the directory.
- It never unmounts and never signals `webdavfs_agent`. Killing the helper while its mount is being unmounted wedges the kernel mount. To unmount by hand, stop the supervisor first (Ctrl-C, or `cascade service stop` with `--mount-watch-url` and `--mount-watch-dir`), otherwise it mounts the endpoint again within one interval, then run a plain `umount <dir>` once nothing has the directory open.
- It does not keep an `ssh -L` tunnel alive; if the endpoint is reached through one, the supervisor only retries until the tunnel is back.
- It never mounts over a directory that holds files, since that would hide data written while the mount was gone, and never where something else is already mounted. If it stops with "holds files", move the files out of the directory and start it again; if it stops because another mount is there, unmount that yourself first.
- Write the URL with `localhost`. A numeric loopback address such as `127.0.0.1` is accepted but rewritten to `localhost`, because `webdavfs_agent` looks up a keychain internet password for the exact host string and an unrelated item for the numeric address makes the mount block on a prompt nobody can answer.
- When the endpoint is unreachable, or `mount_webdav` fails or stalls, it logs an error and tries again at the next interval. When the directory holds files, is not a directory or does not exist, retrying cannot help, so it exits with an error. Run as a service it is then restarted by launchd after its throttle interval, so the same error repeats in the log until you fix the cause.

## Build, test, and lint

```bash
cargo test --workspace              # all unit tests
cargo test --test integration       # integration tests (require mock backend)
cargo test -p backend-gdrive        # single crate
cargo clippy --workspace            # lint
cargo fmt --check                   # format check
```

## Architecture

The design is documented in full at [`docs/design.md`](docs/design.md). This section covers the high-level structure.

```
┌──────────────────────────────────────────────────────────┐
│  Platform Layer (per-OS)                                 │
│  macOS:   File Provider · FSKit (15.4+) · WebDAV · NFS   │
│  Linux:   FUSE · NFS (root)                              │
│  Windows: ProjFS · WebDAV via WebClient                  │
│  Universal fallback: NFS server · WebDAV server          │
└────────────────────┬─────────────────────────────────────┘
                     │ VfsPresenter trait
┌────────────────────▼─────────────────────────────────────┐
│  Cascade Engine (Rust)                                   │
│  VFS Tree · .cascade config walk · Cache Manager         │
│  Backend trait · Expression Evaluator · P2P Engine (BEP) │
└──────────────────────────────────────────────────────────┘
```

`cascade start` tries the platform-preferred presenters in order and falls back as each one fails: on macOS that's FSKit → WebDAV → NFS; on Linux it's FUSE → NFS; on Windows it's ProjFS → WebDAV (mounted via `net use *` against the built-in `WebClient` service). The Windows ProjFS presenter implements the full callback table — directory enumeration, placeholder info, file-name queries, on-demand reads, notifications, and cancellation — and serves file contents through an engine-backed content provider. WebDAV remains the fallback for when ProjFS cannot start (for example when the Client-ProjFS optional feature is disabled on the machine).

Communication between the platform layer and the engine uses a Unix domain socket with a length-prefixed JSON protocol, shared by the CLI, the macOS File Provider and FSKit extensions, and any future GUI.

### Workspace structure

```
crates/
  engine/                 VFS tree, backend trait, cache manager, sync, state DB
  cascade-config/         .cascade parsing (4 formats), merge, directory walk
  expr/                   Conditional expression parser (PEG via pest) and evaluator
  membership/             Which linked peers are members of a wire-mesh group by current records, so a removal there ends their access here
  peer-store/             Encrypted content stored with peers: named by hash, in several copies, within the space each machine offers
  p2p/                    BEP protocol, peer discovery (LAN, gossip, announce, Mainline DHT), block store
  cascade-announce-wire/  Announce-server wire contract: signed-candidate types, HMAC write auth, wasm-safe handler
  backend-gdrive/         Google Drive (Drive API v3, OAuth2 device code)
  backend-s3/             S3-compatible
  backend-local/          Local filesystem (adopt-and-sync)
  backend-p2p/            P2P-only content-addressed store (no cloud authority; blocks local, metadata in SQLite)
  backend-composite/      One tree over several children (a P2P member plus whole-object stores), placed by replication policy
  replica/                Replica mode: an ordinary directory kept in sync both ways with a shared folder (watcher, three-way sync, conflicts, state)
  presenter-nfs/          NFSv4.0 server (leases, locks, commits), and NFSv3
  presenter-fuse/         Linux FUSE presenter
  presenter-webdav/       WebDAV server presenter (cross-platform)
  presenter-fileprovider/ macOS File Provider bridge (Rust side)
  presenter-fskit/        macOS FSKit bridge (Rust side, macOS 15.4+)
  presenter-projfs/       Windows ProjFS presenter
  cascade/                Binary crate (CLI entry point and daemon)
  relay-server/           Opaque byte-pipe relay (binary): pairs two WebSocket clients by session ID for WAN NAT traversal, HMAC-gated, never inspects payload
swift/
  CascadeFileProvider/    macOS File Provider extension
  CascadeFSKit/           macOS FSKit extension (15.4+)
workers/
  announce/               Stateless announce-server Cloudflare Worker (workers-rs, KV soft state)
```

Integration tests live inside each crate's `tests/` directory rather than at workspace root.

### Key abstractions

- **`Backend` trait** — every cloud provider and the local filesystem implement this. The engine never sees provider-specific APIs. Each backend crate exposes `create_backend(config) -> Result<Box<dyn Backend>>`.
- **`VfsTree`** — composes multiple backends into a single tree, routed by longest-prefix match. Cross-backend moves trigger download + upload + delete.
- **`VfsPresenter` trait** — platform-agnostic interface for presenting the VFS to the OS. Compile-time selection: FSKit on macOS (with WebDAV and NFS fallbacks), FUSE on Linux (with NFS fallback), ProjFS on Windows with WebDAV via WebClient as fallback, NFS as universal fallback.
- **`.cascade` config walk** — like `.gitignore`: files in each directory layer with child-overrides-parent precedence. Four formats (gitignore-style, TOML, YAML, JSON) all deserialise to `CascadeConfig`.
- **Expression language** — PEG grammar evaluated against `EvalContext` (file, device, disk, network, power, time, peer). Used for conditional rules in `.cascade` files.
- **P2P engine** — based on Syncthing's BEP v1. Sits between VFS and cache as an optimisation layer, not as a backend. Cloud remains the authority for cloud-backed folders.
- **Node management plane** — a trusted device administers another over the authenticated peer connection. Authority is modelled as capability grants (a verb over a scope) held on the managed node; the `ManageRequest` / `ManageResponse` BEP frames carry the full command set — status read, pin/unpin, cache evict/warm, config push, policy set, backend add/remove, daemon restart/stop, and grant delegation/revocation — and dispatch into the same handlers the local CLI drives, gated by per-command authorisation and an append-only audit log. The dangerous verbs (backend, lifecycle, grant administration) are never satisfied by a node-wide grant and must be granted explicitly for a folder scope, and a delegated grant must be a subset of authority the caller can itself exercise. `cascade grant add|list|revoke|audit` administers the capabilities a node confers; `cascade remote <device-id>` drives a target reached over the discovery and connectivity stack. On top of the on-node grant list sits the signed capability-token model: `cascade token issue|revoke|list` mints and revokes tokens signed by the issuing node's real device key, which the bearer carries and presents with `--token <file>` on `cascade remote`. The node verifies the signature, expiry, and revocation list, then authorises the carried grant through the same path an on-node grant takes. Delegated tokens form bounded chains — each hop can only narrow authority, never widen it — and a token's expiry is clamped to its parent's, so a delegate never outlives the authority it derived from.

### State database

SQLite at `~/.config/cascade/state.db`. Tables: `files`, `backends`, `pin_rules`, `lifecycle_policies`, `config_cache`, `sync_cursors`, `p2p_peers`, `p2p_block_index`, `grants`, `manage_audit`. Full schema in [`docs/design.md`](docs/design.md).

## Conventions

- **Rust edition 2024** with `async_trait` for the Backend and VfsPresenter traits.
- **Error handling** with `anyhow` for applications and `thiserror` for library crate error types.
- **Serde** for all serialisation (JSON wire protocol, TOML/YAML/JSON config, SQLite bridge types).
- **Platform context** is injected via traits (`PlatformContext`), not pulled from global APIs. Each OS provides its own implementation behind the same contract.
- **Backend crates** are self-contained: each exposes exactly one `create_backend` function and implements the `Backend` trait.
- **Config merge semantics** differ by concern: ignore rules and pins accumulate, lifecycle policies are child-first first-match-wins, cache settings are nearest-wins, scope policy keys (replication keys included, a list such as `must_hold` replaced whole) are nearest-wins per key, device config and `[[target]]` replication targets are root-only.
- **Conditional writes** go through `Backend::commit` (create-if-absent or replace-if-version, optionally fenced by a lease token). A backend that cannot check atomically returns `CommitError::Unsupported`; the S3 backend offers commits only with `conditional_writes = true`, since some S3-compatible stores ignore `If-Match`. `commit_with_policy` applies the scope's `writers`, `conflicts` and `block_size`. The daemon wraps every mounted backend in `ScopedBackend`, which reads each path's policy from the `.cascade` files the backend stores (a composite's from the tree at its `config_root`, with its children left unwrapped), so mount writes into a `writers = lease` scope are refused unless the node holds a covering lease, and `reads = latest` reads are version-checked and bypass the WebDAV cache. A write whose client states no precondition (a WebDAV `PUT` without `If-Match`, an HTTP API `PUT` without `If-Match`, an FFI upload, a File Provider import) is committed through `Backend::commit_edit` against the version that presenter last served or wrote for the path (`ServedVersions`; per bearer in the HTTP API, shared by all clients of one WebDAV server), or create-if-absent when the client's listing lacked the path, so a version another node wrote after the client's read is forked or rejected by the scope's `conflicts` policy rather than replaced; with no recorded version the write replaces the current one, and a backend without committed versions is written unconditionally. NFS writes are positional and patch the current content instead.
- **Strict workspace lints** in `Cargo.toml`: pedantic, nursery, and cargo Clippy groups are denied, plus `unwrap_used`, `expect_used`, `indexing_slicing`, `string_slice`, and `unsafe_code`. New code must satisfy these without `#[allow]` escapes.

## Gotchas and quirks

- **Linux FUSE runs without root.** The FUSE presenter mounts as the calling user via `fusermount3`. It serves requests over `io_uring` where the kernel offers that (`echo Y | sudo tee /sys/module/fuse/parameters/enable_uring` on a kernel built with `CONFIG_FUSE_IO_URING`), and through `/dev/fuse` otherwise. NFS fallback is different: mounting NFS needs `sudo`, so if FUSE is unavailable (missing `fusermount3`, no `/dev/fuse`) and you don't want to escalate, the daemon will fail rather than silently downgrade.
- **Windows mounts go via WebDAV and the WebClient service.** `cascade start` runs `net use * http://localhost:<port>/` which lets the OS pick the next free drive letter. If `WebClient` isn't running the mount fails immediately; start it once with `sc start WebClient` or set it to auto-start (see Prerequisites).
- **Google Drive auth tokens are stored per platform.** macOS and Linux: `$XDG_CONFIG_HOME/cascade/gdrive-tokens/<account>.json`, falling back to `~/.config/cascade/...`. Windows: `%APPDATA%\cascade\gdrive-tokens\<account>.json`, with the default NTFS ACLs restricting access to the current user.
- **NFS mounts are NFSv4.0 only.** A client or server that cannot do it makes the mount fail; there is no fallback to NFSv3, which has no locks. `fcntl` and `flock` locks hold between all the mounts of one server, and `fsync(2)` returns after the volume has committed the file. A volume whose programs need more than close-to-open consistency across hosts is refused rather than mounted.
- **NFS cache mode** controls write support, typed as the `NfsCacheMode` enum (`off`/`minimal`/`full`). `off` is read-only — writes are refused with `NFS3ERR_ROFS`/`NFS4ERR_ROFS`. `minimal` (default) is write-capable with minimal disk usage; `full` caches everything eagerly. Write-capable modes implement the full NFSv3 and NFSv4 write procedure set: `WRITE`, `CREATE`, `SETATTR` (size/mtime), `MKDIR`, `REMOVE`, `RMDIR`, `RENAME`, and `COMMIT`. All write procedures route through the same backend operations (`upload`, `update`, `create_dir`, `delete`, `rename`) as the WebDAV presenter.
- **P2P exposure is one posture, not a pile of flags.** A single `DiscoveryReach` (`lan-only`/`private`/`public`) governs how far a device reaches for peers, defaulting to `private` — LAN discovery, gossip, hole punch, and peer relay across a trusted mesh, with nothing published to any global directory. Each discovery source self-activates only when the posture permits its level *and* it has what it needs (a bound listener, a configured server). Global publication to the Mainline DHT and announce servers is opt-in via the `public` posture; the DHT's bootstrap set is always present (empty falls back to the built-in public nodes), so disabling the DHT is a posture choice, not missing config. **Rendezvous-by-presence** is a complementary live-pairing path: two peers register under the same rendezvous key at the same instant, and the `RendezvousBroker` — a distinct in-memory component hosted alongside the relay server's `SessionRegistry`, not the same registry — exchanges their candidate sets and hole-punch agreements so they can connect directly; no durable state remains once either side disconnects. It activates under the `public` posture only and requires a configured rendezvous endpoint.
- **Google Drive rate limits** — ~10,000 requests per 100 seconds per user. The backend uses a token-bucket rate limiter and batch requests where possible.
- **Cross-backend moves** are not atomic — they download from source, upload to destination, then delete the original. A failure partway through can leave duplicates.
- **P2P block sizes are adaptive**: 128KB for files under 250MB, 512KB for 250MB–1GB, 1MB for files over 1GB, unless a `.cascade` scope policy sets `block_size` for the subtree (at most 8 MiB). The row records the size it was written with, so peers read it correctly.
- **Conflict copies are never auto-deleted** (and a commit in a `conflicts = reject` scope makes none: it is refused instead). The losing version is renamed with the device name and date (e.g. `report (work-laptop 2026-05-27).conflict`). In P2P-only folders, concurrent edits of one file resolve the same way on every peer: the newer modification time wins (ties broken on the content itself, so the outcome never depends on which edits a peer met first), and the other version is kept, once the peer holds its blocks, as a `<name>.conflict-<content id>-<unix time>.<ext>` copy (named after the losing version's content and modification time, so every peer names it the same way) that syncs to every peer like any other file.
- **Shadowing in nested mounts**: if a child mount point exists in the parent backend with files, the child takes over and the parent's files are hidden (not deleted). Removing the child reveals them.
- **Nested-mount listing and shadowing** work across all three on-demand presenters — NFS, WebDAV, and FUSE. A backend mounted inside another's subtree (`work/projects`) appears as a directory when you list the parent (`/work`), shadowing a same-named entry, and a multi-segment mount prefix is shown nested at the right level rather than flat. Reads and writes route into the nested mount by longest-prefix match.
- **Pre-1.0 path-shape change (uniform-backend-mounts refactor).** Each configured backend now mounts at a named prefix under a neutral VFS root rather than at the bare root. A single backend named `gdrive` appears at `gdrive/Documents/…` instead of `Documents/…`. To keep the old layout, add `mount = "/"` to that backend's config — an at-root mount is a first-class configuration, not a special case. Pin rules, lifecycle policies, and any stored `files.path` values written before this change need updating to include the mount prefix (e.g. `Documents/**` → `gdrive/Documents/**`). The state database schema is unchanged; only the semantics of `files.path` changed from a backend-relative path to a full VFS-absolute path.
- **Multiple `.cascade` formats in one directory** is allowed — they merge in deterministic order: gitignore-style → TOML → YAML → JSON, with last-writer-wins for scalar settings.
- **Device identity** is derived from a self-generated TLS certificate (SHA-256 of cert, base32-encoded). All P2P connections are TLS-encrypted and authenticated by device ID.

## Roadmap

| Phase | Scope |
|-------|-------|
| v1 | NFS mount + `.cascade` (ignore only) + single backend (read-only, Google Drive) |
| v2 | Pinning + lifecycle + cache manager |
| v3 | Write-back + multi-backend + nested mounts + conflict resolution |
| v4 | Conditional rules (expressions + context providers) |
| v5 | macOS File Provider presenter (Swift extension), implemented |
| v6 | Adopt existing directories (local backend, adopt-and-sync, adopt-in-place) |
| v7 | P2P block sharing (LAN) |
| v8 | Windows native ProjFS presenter, implemented (Linux FUSE delivered earlier) |
| v9 | Full P2P (WAN discovery, NAT traversal), implemented |
| v10 | Node management plane (capability grants, remote administration over BEP), implemented |
| v11 | OS background service (`cascade service install|start|stop|status|uninstall`): per-user LaunchAgent on macOS, systemd `--user` unit on Linux, logon Scheduled Task on Windows, implemented |

Full timeline estimates, dependency list, and reference implementations in [`docs/design.md`](docs/design.md).

## References

- **Design specification** — [`docs/design.md`](docs/design.md): core types, Backend trait definition, VFS tree implementation, `.cascade` parser details, expression grammar, NFS/FUSE/File Provider presenter internals, state database schema, wire protocol, Google Drive backend details.
- **Deployment guide** — [`docs/deployment.md`](docs/deployment.md): deploying the announce Worker and relay server for WAN peer discovery and NAT traversal.
- **Reference implementations** — [rclone](https://github.com/rclone/rclone) (NFS, VFS caching, Google Drive), [Syncthing](https://github.com/syncthing/syncthing) (BEP, peer discovery, NAT traversal), [go-nfs](https://github.com/willscott/go-nfs) (NFSv3/XDR), [WinFSP](https://github.com/winfsp/winfsp) (Windows virtual filesystem).
