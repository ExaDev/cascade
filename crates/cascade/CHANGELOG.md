# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-v0.2.6...cascade-v0.2.7) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
- infer replication zones from LAN discovery
- require copies in more than one zone with min_zones
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy
- *(peer-store)* let an application embed the store under its own rules
- store encrypted content with peers and publish files by hash
- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* session.describe, peer.list and config.push
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* daemon.stop, daemon.restart, backend.add and backend.remove
- *(capabilities)* file.mkdir, file.move and file.remove
- *(capabilities)* folder reads as capabilities
- *(capabilities)* config.show and config.validate as capabilities
- *(capabilities)* replicas as capabilities
- *(capabilities)* share and token management as capabilities
- *(capabilities)* confer and withdraw grants as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(capabilities)* a verified owner has the authority of the node
- *(capabilities)* lifecycle policies as capabilities
- *(capabilities)* list grants, tokens and the audit log as capabilities
- *(capabilities)* pin and cache as capabilities, and derive their commands
- *(capabilities)* authorise by the node's grants and audit before the effect
- *(capabilities)* declare the first reads once and derive their commands
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(replica)* sync a directory with a shared folder, forking conflicts
- *(replica)* add a bounded, debounced change source for a directory tree
- *(web-api)* serve the registry to agents at /mcp
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(composite)* bound the list of under-replicated files
- *(backend-composite)* pass the data authority on to the children
- *(cascade)* keep an entry called root apart from the backend's root
- *(backend-composite)* handle a moved entry when collecting the files to place
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(backend-composite)* ask each child for a directory by its own id
- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child
- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links
- *(web-api)* stop declaring the removed error schema module
- *(web-api)* serve the registry under the configured allowed hosts
- *(web-api)* list only a session's own tokens unless it is an owner
- *(engine)* record who approved each owner session and audit the logins
- *(web-api)* refuse requests naming a foreign host and narrow CORS origins
- *(web-api)* rate-limit the logins and take only JSON bodies
- *(web-api)* hold grant and share creation to the delegation subset rule
- *(web-api)* check the exec ticket first and refuse it once its chain is revoked
- *(engine)* store the shared secret only as a hash
- *(web-api)* re-check the token grant when an exec ticket is redeemed
- *(web-api)* issue an owner session only on proof of control of the node
- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- update Cargo.toml dependencies
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
- move the peer transport into cascade-backend-p2p
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(backend-composite)* merge child change feeds in linear time
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- *(backend-composite)* do not let a placement pass stall the requests beside it
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- release v0.1.180 [skip ci]
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- release v0.1.177 [skip ci]
- release v0.1.176 [skip ci]
- release v0.1.175 [skip ci]
- release v0.1.174 [skip ci]
- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- *(placement)* format the budget test holder
- *(placement)* keep a node figure across one unreadable disk pass
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- *(composite)* cover how measured budgets become placement weights
- *(p2p)* cover the budget frames, the weight banding and the exchange
- *(engine)* placement copies follow each target's budget
- release v0.1.162 [skip ci]
- format the volume-class and stale-writer tests
- pin the disabled volume class and same-node stale-writer refusal
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- *(adopt)* store every later variant and name every failure
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
- *(capabilities)* apply rustfmt to the upload body
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(cascade)* keep the source files under the length cap and link the docs
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- depend on Herald's release tag through one workspace entry
- *(exec)* print with cmd's echo on Windows
- release v0.1.153 [skip ci]
- release v0.1.152 [skip ci]
- release v0.1.151 [skip ci]
- release v0.1.150 [skip ci]
- release v0.1.149 [skip ci]
- release v0.1.148 [skip ci]
- release v0.1.147 [skip ci]
- release v0.1.146 [skip ci]
- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- release v0.1.131 [skip ci]
- release v0.1.130 [skip ci]
- release v0.1.129 [skip ci]
- release v0.1.128 [skip ci]
- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* drop the REST management routes the registry replaced
- *(web-api)* read route paths without slicing strings
- *(web-api)* do not link a private item from public documentation
- *(web-api)* classify every route and scan every source for registrations
- *(web-api)* drop an unused closure parameter
- *(web-api)* refuse any route outside the logins that answers without a session
- format the plain-write changes and import the moved commit types in policy tests
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
- *(web-api)* cover route handler error/validation/auth paths
- release v0.1.117 [skip ci]
- release v0.1.116 [skip ci]
- release v0.1.115 [skip ci]
- release v0.1.114 [skip ci]
- release v0.1.113 [skip ci]
- release v0.1.112 [skip ci]
- release v0.1.111 [skip ci]
- release v0.1.110 [skip ci]
- release v0.1.109 [skip ci]
- release v0.1.108 [skip ci]
- release v0.1.107 [skip ci]
- release v0.1.106 [skip ci]
- release v0.1.105 [skip ci]
- release v0.1.104 [skip ci]
- release v0.1.103 [skip ci]
- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- release v0.1.96 [skip ci]
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- release v0.1.90 [skip ci]
- release v0.1.89 [skip ci]
- release v0.1.88 [skip ci]
- release v0.1.87 [skip ci]
- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- *(engine)* port engine/cache/sync to portable traits for WASM
- integrate max-file-length branch into main
- *(presenters)* update all presenters to portable Backend trait signatures
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-v0.2.5...cascade-v0.2.6) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
- infer replication zones from LAN discovery
- require copies in more than one zone with min_zones
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy
- *(peer-store)* let an application embed the store under its own rules
- store encrypted content with peers and publish files by hash
- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* session.describe, peer.list and config.push
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* daemon.stop, daemon.restart, backend.add and backend.remove
- *(capabilities)* file.mkdir, file.move and file.remove
- *(capabilities)* folder reads as capabilities
- *(capabilities)* config.show and config.validate as capabilities
- *(capabilities)* replicas as capabilities
- *(capabilities)* share and token management as capabilities
- *(capabilities)* confer and withdraw grants as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(capabilities)* a verified owner has the authority of the node
- *(capabilities)* lifecycle policies as capabilities
- *(capabilities)* list grants, tokens and the audit log as capabilities
- *(capabilities)* pin and cache as capabilities, and derive their commands
- *(capabilities)* authorise by the node's grants and audit before the effect
- *(capabilities)* declare the first reads once and derive their commands
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(replica)* sync a directory with a shared folder, forking conflicts
- *(replica)* add a bounded, debounced change source for a directory tree
- *(web-api)* serve the registry to agents at /mcp
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(composite)* bound the list of under-replicated files
- *(backend-composite)* pass the data authority on to the children
- *(cascade)* keep an entry called root apart from the backend's root
- *(backend-composite)* handle a moved entry when collecting the files to place
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(backend-composite)* ask each child for a directory by its own id
- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child
- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links
- *(web-api)* stop declaring the removed error schema module
- *(web-api)* serve the registry under the configured allowed hosts
- *(web-api)* list only a session's own tokens unless it is an owner
- *(engine)* record who approved each owner session and audit the logins
- *(web-api)* refuse requests naming a foreign host and narrow CORS origins
- *(web-api)* rate-limit the logins and take only JSON bodies
- *(web-api)* hold grant and share creation to the delegation subset rule
- *(web-api)* check the exec ticket first and refuse it once its chain is revoked
- *(engine)* store the shared secret only as a hash
- *(web-api)* re-check the token grant when an exec ticket is redeemed
- *(web-api)* issue an owner session only on proof of control of the node
- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- update Cargo.toml dependencies
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
- move the peer transport into cascade-backend-p2p
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(backend-composite)* merge child change feeds in linear time
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- *(backend-composite)* do not let a placement pass stall the requests beside it
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- release v0.1.180 [skip ci]
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- release v0.1.177 [skip ci]
- release v0.1.176 [skip ci]
- release v0.1.175 [skip ci]
- release v0.1.174 [skip ci]
- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- *(placement)* format the budget test holder
- *(placement)* keep a node figure across one unreadable disk pass
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- *(composite)* cover how measured budgets become placement weights
- *(p2p)* cover the budget frames, the weight banding and the exchange
- *(engine)* placement copies follow each target's budget
- release v0.1.162 [skip ci]
- format the volume-class and stale-writer tests
- pin the disabled volume class and same-node stale-writer refusal
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- *(adopt)* store every later variant and name every failure
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
- *(capabilities)* apply rustfmt to the upload body
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(cascade)* keep the source files under the length cap and link the docs
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- depend on Herald's release tag through one workspace entry
- *(exec)* print with cmd's echo on Windows
- release v0.1.153 [skip ci]
- release v0.1.152 [skip ci]
- release v0.1.151 [skip ci]
- release v0.1.150 [skip ci]
- release v0.1.149 [skip ci]
- release v0.1.148 [skip ci]
- release v0.1.147 [skip ci]
- release v0.1.146 [skip ci]
- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- release v0.1.131 [skip ci]
- release v0.1.130 [skip ci]
- release v0.1.129 [skip ci]
- release v0.1.128 [skip ci]
- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* drop the REST management routes the registry replaced
- *(web-api)* read route paths without slicing strings
- *(web-api)* do not link a private item from public documentation
- *(web-api)* classify every route and scan every source for registrations
- *(web-api)* drop an unused closure parameter
- *(web-api)* refuse any route outside the logins that answers without a session
- format the plain-write changes and import the moved commit types in policy tests
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
- *(web-api)* cover route handler error/validation/auth paths
- release v0.1.117 [skip ci]
- release v0.1.116 [skip ci]
- release v0.1.115 [skip ci]
- release v0.1.114 [skip ci]
- release v0.1.113 [skip ci]
- release v0.1.112 [skip ci]
- release v0.1.111 [skip ci]
- release v0.1.110 [skip ci]
- release v0.1.109 [skip ci]
- release v0.1.108 [skip ci]
- release v0.1.107 [skip ci]
- release v0.1.106 [skip ci]
- release v0.1.105 [skip ci]
- release v0.1.104 [skip ci]
- release v0.1.103 [skip ci]
- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- release v0.1.96 [skip ci]
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- release v0.1.90 [skip ci]
- release v0.1.89 [skip ci]
- release v0.1.88 [skip ci]
- release v0.1.87 [skip ci]
- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- *(engine)* port engine/cache/sync to portable traits for WASM
- integrate max-file-length branch into main
- *(presenters)* update all presenters to portable Backend trait signatures
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-v0.2.4...cascade-v0.2.5) - 2026-12-27

### Other

- update Cargo.toml dependencies

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-v0.2.3...cascade-v0.2.4) - 2026-12-27

### Other

- update Cargo.toml dependencies

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-v0.2.2...cascade-v0.2.3) - 2026-12-27

### Added

- *(cli)* serve the HTTP API without any filesystem server
- *(release)* serve the web API from every released binary

### Fixed

- *(cli)* sign as the daemon's device on a node with no peer-to-peer backend

### Other

- *(cli)* quote the web options in --api-only
- *(cli)* mount a backend in the owner identity test
- satisfy clippy and rustfmt
- *(cli)* compare the owner's device id

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-v0.2.1...cascade-v0.2.2) - 2026-12-26

### Other

- update Cargo.toml dependencies

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-v0.2.0...cascade-v0.2.1) - 2026-12-26

### Other

- update Cargo.toml dependencies

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-v0.1.199...cascade-v0.2.0) - 2026-12-26

### Added

- *(peer-store)* let an application embed the store under its own rules
- *(presenter-fskit)* [**breaking**] serve FSGenericURLResource volumes from Rust
- store encrypted content with peers and publish files by hash

### Fixed

- *(cli)* let a remote command exit when it is done

### Other

- depend on the crates of this repository by path alone
- fail on a file that names a person's machine

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-v0.1.198...cascade-v0.1.199) - 2026-12-25

### Fixed

- *(cli)* mount over NFSv4 only and fail when that fails
- *(presenter-nfs)* wait until a stopped server has closed its address

### Other

- move the peer transport into cascade-backend-p2p
- check that every crate forbids unsafe code and holds only Rust

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-v0.1.197...cascade-v0.1.198) - 2026-12-25

### Other

- update Cargo.toml dependencies

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-v0.1.196...cascade-v0.1.197) - 2026-12-25

### Other

- update Cargo.toml dependencies

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-v0.1.195...cascade-v0.1.196) - 2026-12-25

### Other

- update Cargo.toml dependencies

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-v0.1.194...cascade-v0.1.195) - 2026-12-25

### Fixed

- free the operation store when a mount attempt fails

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-v0.1.193...cascade-v0.1.194) - 2026-12-24

### Other

- update Cargo.toml dependencies

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-v0.1.192...cascade-v0.1.193) - 2026-12-24

### Added

- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(engine)* close a restricted peer's data access by default

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-v0.1.191...cascade-v0.1.192) - 2026-12-24

### Other

- update Cargo.toml dependencies

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-v0.1.190...cascade-v0.1.191) - 2026-12-24

### Other

- make the quick-start commands run as written

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-v0.1.189...cascade-v0.1.190) - 2026-12-24

### Other

- update Cargo.toml dependencies

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-v0.1.188...cascade-v0.1.189) - 2026-12-23

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node

### Fixed

- *(presenter-fuse)* keep no per-item state in the presenter
- *(cascade)* use mimalloc for the Linux daemon
- *(cli)* read capability results without indexing
- *(capabilities)* drop the helpers the removed callers left unused

### Other

- apply rustfmt

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-v0.1.187...cascade-v0.1.188) - 2026-12-23

### Other

- update Cargo.toml dependencies

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-v0.1.186...cascade-v0.1.187) - 2026-12-23

### Fixed

- *(cascade)* keep an entry called root apart from the backend's root

### Other

- print the listing and the daemon log when the top level is wrong

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-v0.1.185...cascade-v0.1.186) - 2026-12-23

### Other

- update Cargo.toml dependencies

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-v0.1.184...cascade-v0.1.185) - 2026-12-23

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* mount again over the mount a killed FUSE daemon left
- *(cascade)* answer uploads in flight before closing the backends on stop

### Other

- *(cascade)* enable the paused clock in the crate's own test build

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-v0.1.183...cascade-v0.1.184) - 2026-12-23

### Other

- update Cargo.toml dependencies

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-v0.1.182...cascade-v0.1.183) - 2026-12-22

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp

### Fixed

- *(presenter-webdav)* store a PUT body without holding it in memory

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-v0.1.181...cascade-v0.1.182) - 2026-12-22

### Added

- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* remote <device> call runs any capability on a peer
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* session.describe, peer.list and config.push

### Other

- *(cascade)* keep the source files under the length cap and link the docs

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-v0.1.180...cascade-v0.1.181) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* daemon.stop, daemon.restart, backend.add and backend.remove
- *(capabilities)* file.mkdir, file.move and file.remove
- *(capabilities)* folder reads as capabilities
- *(capabilities)* config.show and config.validate as capabilities
- *(capabilities)* replicas as capabilities
- *(capabilities)* share and token management as capabilities

### Other

- *(cascade)* follow the exec crate's released version
- move the node's config.toml into its own crate

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-v0.1.179...cascade-v0.1.180) - 2026-12-22

### Added

- *(cli)* report adopt run progress while it runs
- *(cli)* compare a stored file by its digest instead of reading it
- *(cli)* derive `grant add` and `grant revoke` from their capabilities
- *(cli)* describe the cache and policy groups and pin Herald to its main
- *(web-api)* serve the capability registry beside the hand-written routes
- *(capabilities)* lifecycle policies as capabilities
- *(capabilities)* list grants, tokens and the audit log as capabilities
- *(capabilities)* pin and cache as capabilities, and derive their commands
- *(capabilities)* authorise by the node's grants and audit before the effect
- *(capabilities)* declare the first reads once and derive their commands

### Fixed

- *(cli)* take the directory of `adopt plan` as a positional argument
- *(capabilities)* let the parity test run without the mcp feature
- *(cascade)* show a device code's request and confirm before approving it
- *(engine)* record who approved each owner session and audit the logins
- *(web-api)* refuse requests naming a foreign host and narrow CORS origins
- *(web-api)* rate-limit the logins and take only JSON bodies

### Other

- depend on Herald's release tag through one workspace entry
- compare the reference with line endings normalised
- generate the command line reference and fix the design document
- *(cli)* format the adopt plan test
- *(capabilities)* account for the replica commands in the parity test

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-v0.1.178...cascade-v0.1.179) - 2026-12-22

### Added

- *(cascade)* run replicas with the daemon and add `cascade replica`

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-v0.1.177...cascade-v0.1.178) - 2026-12-22

### Other

- update Cargo.toml dependencies

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-v0.1.176...cascade-v0.1.177) - 2026-12-21

### Fixed

- *(engine)* store the shared secret only as a hash

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-v0.1.175...cascade-v0.1.176) - 2026-12-21

### Fixed

- *(web-api)* issue an owner session only on proof of control of the node

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-v0.1.174...cascade-v0.1.175) - 2026-12-21

### Fixed

- *(cascade)* refuse a mount-watch directory inside an agent's session directory

### Other

- *(cascade)* format the mount-watch guard test

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-v0.1.173...cascade-v0.1.174) - 2026-12-21

### Added

- *(cascade)* add `adopt manifest` to list a directory's files with their SHA-256
- *(cascade)* stop an adoption at once when the shared tree cannot be reached
- *(cascade)* add `adopt run` to copy a directory into a shared tree without replacing anything
- *(cascade)* add `adopt plan` to report what adopting a directory would index
- *(presenter-webdav)* make the largest accepted PUT body a setting

### Fixed

- *(cascade)* act on review of adopt run
- *(cascade)* probe again when a created-only write finds a path the listing does not show

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-v0.1.172...cascade-v0.1.173) - 2026-12-20

### Fixed

- *(init)* write the local backend root under the key the backend reads

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-v0.1.171...cascade-v0.1.172) - 2026-12-20

### Added

- *(cli)* add mount-watch to keep an adopted mount in place

### Fixed

- *(cli)* harden mount-watch against mounts it cannot recognise and wedged volumes
- *(cli)* make mount-watch check mode name the missing mount and run on Windows

### Other

- *(cli)* assert the not-a-directory case below a file on Unix only
- *(cli)* show examples in mount-watch help

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-v0.1.170...cascade-v0.1.171) - 2026-12-19

### Other

- update Cargo.toml dependencies

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-v0.1.169...cascade-v0.1.170) - 2026-12-18

### Other

- update Cargo.toml dependencies

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-v0.1.168...cascade-v0.1.169) - 2026-12-18

### Other

- update Cargo.toml dependencies

## [0.1.168](https://github.com/ExaDev/cascade/compare/cascade-v0.1.167...cascade-v0.1.168) - 2026-12-10

### Other

- update Cargo.toml dependencies

## [0.1.167](https://github.com/ExaDev/cascade/compare/cascade-v0.1.166...cascade-v0.1.167) - 2026-12-10

### Other

- update Cargo.toml dependencies

## [0.1.166](https://github.com/ExaDev/cascade/compare/cascade-v0.1.165...cascade-v0.1.166) - 2026-12-08

### Other

- update Cargo.toml dependencies

## [0.1.165](https://github.com/ExaDev/cascade/compare/cascade-v0.1.164...cascade-v0.1.165) - 2026-12-08

### Other

- update Cargo.toml dependencies

## [0.1.164](https://github.com/ExaDev/cascade/compare/cascade-v0.1.163...cascade-v0.1.164) - 2026-12-08

### Other

- update Cargo.toml dependencies

## [0.1.163](https://github.com/ExaDev/cascade/compare/cascade-v0.1.162...cascade-v0.1.163) - 2026-12-07

### Other

- update Cargo.toml dependencies

## [0.1.162](https://github.com/ExaDev/cascade/compare/cascade-v0.1.161...cascade-v0.1.162) - 2026-12-04

### Fixed

- *(engine)* refuse configuring a volume scope while the class is disabled

### Other

- refuse configuring a volume scope through a mount and in config-validate

## [0.1.161](https://github.com/ExaDev/cascade/compare/cascade-v0.1.160...cascade-v0.1.161) - 2026-12-04

### Fixed

- *(cascade)* label conflict copies with this device's name
- *(web-api)* take a P2P backend's folder id from its registered id

### Other

- *(cascade)* fold the TUI's go-up check into its match arm guard

## [0.1.160](https://github.com/ExaDev/cascade/compare/cascade-v0.1.159...cascade-v0.1.160) - 2026-12-04

### Other

- update Cargo.toml dependencies

## [0.1.159](https://github.com/ExaDev/cascade/compare/cascade-v0.1.158...cascade-v0.1.159) - 2026-12-04

### Other

- update Cargo.toml dependencies

## [0.1.158](https://github.com/ExaDev/cascade/compare/cascade-v0.1.157...cascade-v0.1.158) - 2026-12-04

### Other

- update Cargo.toml dependencies

## [0.1.157](https://github.com/ExaDev/cascade/compare/cascade-v0.1.156...cascade-v0.1.157) - 2026-12-04

### Other

- update Cargo.toml dependencies

## [0.1.156](https://github.com/ExaDev/cascade/compare/cascade-v0.1.155...cascade-v0.1.156) - 2026-12-04

### Other

- update Cargo.toml dependencies

## [0.1.155](https://github.com/ExaDev/cascade/compare/cascade-v0.1.154...cascade-v0.1.155) - 2026-12-04

### Fixed

- *(engine)* register each mounted backend under its configured type

## [0.1.154](https://github.com/ExaDev/cascade/compare/cascade-v0.1.153...cascade-v0.1.154) - 2026-12-04

### Added

- *(cascade)* build composite backends from the daemon config

### Fixed

- *(cascade)* wrap a composite mount once, in the policy its placement uses

### Other

- *(backend-composite)* format and satisfy clippy on the close and not-found paths

## [0.1.153](https://github.com/ExaDev/cascade/compare/cascade-v0.1.152...cascade-v0.1.153) - 2026-12-04

### Added

- hold every mount's reads and writes to the scope policy

### Fixed

- drop a redundant clap import and resolve a doc link

### Other

- *(cascade)* move backend construction into its own module

## [0.1.152](https://github.com/ExaDev/cascade/compare/cascade-v0.1.151...cascade-v0.1.152) - 2026-12-03

### Other

- update Cargo.toml dependencies

## [0.1.151](https://github.com/ExaDev/cascade/compare/cascade-v0.1.150...cascade-v0.1.151) - 2026-12-03

### Added

- *(engine)* close backends on removal and daemon shutdown

### Other

- *(cascade)* move presenter teardown into its own module

## [0.1.150](https://github.com/ExaDev/cascade/compare/cascade-v0.1.149...cascade-v0.1.150) - 2026-12-03

### Other

- update Cargo.toml dependencies

## [0.1.149](https://github.com/ExaDev/cascade/compare/cascade-v0.1.148...cascade-v0.1.149) - 2026-12-03

### Added

- *(engine)* carry each listed file's size in DirEntry

### Fixed

- *(presenter-fuse)* give FUSE callbacks the daemon's runtime handle

## [0.1.148](https://github.com/ExaDev/cascade/compare/cascade-v0.1.147...cascade-v0.1.148) - 2026-12-02

### Other

- update Cargo.toml dependencies

## [0.1.147](https://github.com/ExaDev/cascade/compare/cascade-v0.1.146...cascade-v0.1.147) - 2026-12-01

### Other

- update Cargo.toml dependencies

## [0.1.146](https://github.com/ExaDev/cascade/compare/cascade-v0.1.145...cascade-v0.1.146) - 2026-12-01

### Fixed

- *(docker)* require fuse3 rather than a versioned libfuse package

## [0.1.145](https://github.com/ExaDev/cascade/compare/cascade-v0.1.144...cascade-v0.1.145) - 2026-12-01

### Fixed

- *(backend-p2p)* converge concurrent edits on one winner everywhere

## [0.1.144](https://github.com/ExaDev/cascade/compare/cascade-v0.1.143...cascade-v0.1.144) - 2026-12-01

### Fixed

- *(backend-p2p)* send offline changes on reconnect

## [0.1.143](https://github.com/ExaDev/cascade/compare/cascade-v0.1.142...cascade-v0.1.143) - 2026-12-01

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- report a response body that cannot be read
- *(webdav)* reject a PUT whose body cannot be read whole

## [0.1.142](https://github.com/ExaDev/cascade/compare/cascade-v0.1.141...cascade-v0.1.142) - 2026-11-16

### Other

- update Cargo.toml dependencies

## [0.1.141](https://github.com/Mearman/cascade/compare/cascade-v0.1.140...cascade-v0.1.141) - 2026-06-17

### Other

- update Cargo.toml dependencies

## [0.1.140](https://github.com/Mearman/cascade/compare/cascade-v0.1.139...cascade-v0.1.140) - 2026-06-16

### Other

- Propagate the remote exec exit code over the P2P exec plane ([#34](https://github.com/Mearman/cascade/pull/34))

## [0.1.139](https://github.com/Mearman/cascade/compare/cascade-v0.1.138...cascade-v0.1.139) - 2026-06-16

### Other

- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/Mearman/cascade/pull/33))

## [0.1.138](https://github.com/Mearman/cascade/compare/cascade-v0.1.137...cascade-v0.1.138) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.137](https://github.com/Mearman/cascade/compare/cascade-v0.1.136...cascade-v0.1.137) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.136](https://github.com/Mearman/cascade/compare/cascade-v0.1.135...cascade-v0.1.136) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.135](https://github.com/Mearman/cascade/compare/cascade-v0.1.134...cascade-v0.1.135) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.134](https://github.com/Mearman/cascade/compare/cascade-v0.1.133...cascade-v0.1.134) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.133](https://github.com/Mearman/cascade/compare/cascade-v0.1.132...cascade-v0.1.133) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.132](https://github.com/Mearman/cascade/compare/cascade-v0.1.131...cascade-v0.1.132) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.131](https://github.com/Mearman/cascade/compare/cascade-v0.1.130...cascade-v0.1.131) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.130](https://github.com/Mearman/cascade/compare/cascade-v0.1.129...cascade-v0.1.130) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.129](https://github.com/Mearman/cascade/compare/cascade-v0.1.128...cascade-v0.1.129) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.128](https://github.com/Mearman/cascade/compare/cascade-v0.1.127...cascade-v0.1.128) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.127](https://github.com/Mearman/cascade/compare/cascade-v0.1.126...cascade-v0.1.127) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.126](https://github.com/Mearman/cascade/compare/cascade-v0.1.125...cascade-v0.1.126) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.125](https://github.com/Mearman/cascade/compare/cascade-v0.1.124...cascade-v0.1.125) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.124](https://github.com/Mearman/cascade/compare/cascade-v0.1.123...cascade-v0.1.124) - 2026-06-16

### Other

- update Cargo.toml dependencies

## [0.1.123](https://github.com/Mearman/cascade/compare/cascade-v0.1.122...cascade-v0.1.123) - 2026-06-15

### Other

- update Cargo.toml dependencies

## [0.1.122](https://github.com/Mearman/cascade/compare/cascade-v0.1.121...cascade-v0.1.122) - 2026-06-15

### Other

- update Cargo.toml dependencies

## [0.1.121](https://github.com/Mearman/cascade/compare/cascade-v0.1.120...cascade-v0.1.121) - 2026-06-15

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(exec)* wire exec capability into the management plane

### Other

- *(cascade)* move webdav_mount_command test helper to the test sibling

## [0.1.120](https://github.com/Mearman/cascade/compare/cascade-v0.1.119...cascade-v0.1.120) - 2026-06-12

### Other

- update Cargo.toml dependencies

## [0.1.119](https://github.com/Mearman/cascade/compare/cascade-v0.1.118...cascade-v0.1.119) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.118](https://github.com/Mearman/cascade/compare/cascade-v0.1.117...cascade-v0.1.118) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.117](https://github.com/Mearman/cascade/compare/cascade-v0.1.116...cascade-v0.1.117) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.116](https://github.com/Mearman/cascade/compare/cascade-v0.1.115...cascade-v0.1.116) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.115](https://github.com/Mearman/cascade/compare/cascade-v0.1.114...cascade-v0.1.115) - 2026-06-11

### Added

- *(presenter-fuse)* path-aware inode model with child-mount injection

## [0.1.114](https://github.com/Mearman/cascade/compare/cascade-v0.1.113...cascade-v0.1.114) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.113](https://github.com/Mearman/cascade/compare/cascade-v0.1.112...cascade-v0.1.113) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.112](https://github.com/Mearman/cascade/compare/cascade-v0.1.111...cascade-v0.1.112) - 2026-06-11

### Other

- update Cargo.toml dependencies

## [0.1.111](https://github.com/Mearman/cascade/compare/cascade-v0.1.110...cascade-v0.1.111) - 2026-06-11

### Added

- *(cli)* add BackendConfig.mount, deterministic rebuild_backends, consistent init/backend-add
- *(engine)* assemble mount-prefixed VFS paths in the sync runner
- *(engine)* mount backends uniformly under a neutral VFS root

### Fixed

- *(webdav)* wire the engine mount table into the presenter

## [0.1.110](https://github.com/Mearman/cascade/compare/cascade-v0.1.109...cascade-v0.1.110) - 2026-06-08

### Other

- *(engine)* cover the DataAuthority P2P data-plane access gate

## [0.1.109](https://github.com/Mearman/cascade/compare/cascade-v0.1.108...cascade-v0.1.109) - 2026-06-08

### Other

- *(cache)* cover CacheManager eviction-sweep orchestration

## [0.1.108](https://github.com/Mearman/cascade/compare/cascade-v0.1.107...cascade-v0.1.108) - 2026-06-07

### Other

- *(p2p)* split sync.rs relay/session methods to a submodule; add source-length cap
- extract large test modules to sibling files via #[path]

## [0.1.107](https://github.com/Mearman/cascade/compare/cascade-v0.1.106...cascade-v0.1.107) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.106](https://github.com/Mearman/cascade/compare/cascade-v0.1.105...cascade-v0.1.106) - 2026-06-07

### Other

- *(gdrive)* remove the TLS deadlock workaround, collapse onto one shared pooled client

## [0.1.105](https://github.com/Mearman/cascade/compare/cascade-v0.1.104...cascade-v0.1.105) - 2026-06-07

### Added

- *(gdrive)* make the shared pooled HTTP client the default; workaround is now an escape hatch

## [0.1.104](https://github.com/Mearman/cascade/compare/cascade-v0.1.103...cascade-v0.1.104) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.103](https://github.com/Mearman/cascade/compare/cascade-v0.1.102...cascade-v0.1.103) - 2026-06-07

### Added

- *(cascade)* wire pooled-shared mode through daemon start and backend factory

## [0.1.102](https://github.com/Mearman/cascade/compare/cascade-v0.1.101...cascade-v0.1.102) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.101](https://github.com/Mearman/cascade/compare/cascade-v0.1.100...cascade-v0.1.101) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.100](https://github.com/Mearman/cascade/compare/cascade-v0.1.99...cascade-v0.1.100) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.99](https://github.com/Mearman/cascade/compare/cascade-v0.1.98...cascade-v0.1.99) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.98](https://github.com/Mearman/cascade/compare/cascade-v0.1.97...cascade-v0.1.98) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.97](https://github.com/Mearman/cascade/compare/cascade-v0.1.96...cascade-v0.1.97) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.96](https://github.com/Mearman/cascade/compare/cascade-v0.1.95...cascade-v0.1.96) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.95](https://github.com/Mearman/cascade/compare/cascade-v0.1.94...cascade-v0.1.95) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.94](https://github.com/Mearman/cascade/compare/cascade-v0.1.93...cascade-v0.1.94) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.93](https://github.com/Mearman/cascade/compare/cascade-v0.1.92...cascade-v0.1.93) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.92](https://github.com/Mearman/cascade/compare/cascade-v0.1.91...cascade-v0.1.92) - 2026-06-07

### Other

- update Cargo.toml dependencies

## [0.1.91](https://github.com/Mearman/cascade/compare/cascade-v0.1.90...cascade-v0.1.91) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.90](https://github.com/Mearman/cascade/compare/cascade-v0.1.89...cascade-v0.1.90) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.89](https://github.com/Mearman/cascade/compare/cascade-v0.1.88...cascade-v0.1.89) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.88](https://github.com/Mearman/cascade/compare/cascade-v0.1.87...cascade-v0.1.88) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.87](https://github.com/Mearman/cascade/compare/cascade-v0.1.86...cascade-v0.1.87) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.86](https://github.com/Mearman/cascade/compare/cascade-v0.1.85...cascade-v0.1.86) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.85](https://github.com/Mearman/cascade/compare/cascade-v0.1.84...cascade-v0.1.85) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.84](https://github.com/Mearman/cascade/compare/cascade-v0.1.83...cascade-v0.1.84) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.83](https://github.com/Mearman/cascade/compare/cascade-v0.1.82...cascade-v0.1.83) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.82](https://github.com/Mearman/cascade/compare/cascade-v0.1.81...cascade-v0.1.82) - 2026-06-06

### Other

- update Cargo.toml dependencies

## [0.1.81](https://github.com/Mearman/cascade/compare/cascade-v0.1.80...cascade-v0.1.81) - 2026-06-06

### Fixed

- *(clippy)* suppress trivially_copy_pass_by_ref on cfg-polymorphic no-op stub
- *(cli)* align mark_web_ready signature across cfg variants

### Other

- *(engine)* port engine/cache/sync to portable traits for WASM
- integrate max-file-length branch into main
- *(presenters)* update all presenters to portable Backend trait signatures

## [0.1.80](https://github.com/Mearman/cascade/compare/cascade-v0.1.79...cascade-v0.1.80) - 2026-06-05

### Other

- update Cargo.toml dependencies

## [0.1.79](https://github.com/Mearman/cascade/compare/cascade-v0.1.78...cascade-v0.1.79) - 2026-06-05

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code

## [0.1.78](https://github.com/Mearman/cascade/compare/cascade-v0.1.77...cascade-v0.1.78) - 2026-06-05

### Other

- update Cargo.toml dependencies

## [0.1.77](https://github.com/Mearman/cascade/compare/cascade-v0.1.76...cascade-v0.1.77) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.76](https://github.com/Mearman/cascade/compare/cascade-v0.1.75...cascade-v0.1.76) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.75](https://github.com/Mearman/cascade/compare/cascade-v0.1.74...cascade-v0.1.75) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.74](https://github.com/Mearman/cascade/compare/cascade-v0.1.73...cascade-v0.1.74) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.73](https://github.com/Mearman/cascade/compare/cascade-v0.1.72...cascade-v0.1.73) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.72](https://github.com/Mearman/cascade/compare/cascade-v0.1.71...cascade-v0.1.72) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.71](https://github.com/Mearman/cascade/compare/cascade-v0.1.70...cascade-v0.1.71) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.70](https://github.com/Mearman/cascade/compare/cascade-v0.1.69...cascade-v0.1.70) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(clippy)* pass WebRuntimeOpt by value in mark_web_ready

## [0.1.69](https://github.com/Mearman/cascade/compare/cascade-v0.1.68...cascade-v0.1.69) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.68](https://github.com/Mearman/cascade/compare/cascade-v0.1.67...cascade-v0.1.68) - 2026-06-04

### Other

- update Cargo.toml dependencies

## [0.1.67](https://github.com/Mearman/cascade/compare/cascade-v0.1.66...cascade-v0.1.67) - 2026-06-04

### Fixed

- *(directional-share)* block node-wide data-verb grants and tokens (F4)
- *(directional-share)* bind grant scope to the canonical BEP folder id (F1)

### Other

- apply cargo fmt to directional-share fix files
- *(p2p)* directional data-sharing implementation (FAILS ADVERSARIAL REVIEW — do not merge)

## [0.1.66](https://github.com/Mearman/cascade/compare/cascade-v0.1.65...cascade-v0.1.66) - 2026-06-03

### Added

- *(cascade)* add a headless daemon Docker image for NAS deployment
- *(cascade)* express P2P posture and relay in config and honour --no-mount on Linux

### Fixed

- *(cascade)* satisfy Linux-gated clippy in the start fallback chain

## [0.1.65](https://github.com/Mearman/cascade/compare/cascade-v0.1.64...cascade-v0.1.65) - 2026-06-03

### Other

- update Cargo.toml dependencies

## [0.1.64](https://github.com/Mearman/cascade/compare/cascade-v0.1.63...cascade-v0.1.64) - 2026-06-03

### Other

- update Cargo.toml dependencies

## [0.1.63](https://github.com/Mearman/cascade/compare/cascade-v0.1.62...cascade-v0.1.63) - 2026-06-03

### Fixed

- *(cascade)* bound daemon shutdown so stop can't leave a hung process

### Other

- *(cascade)* wrap the shutdown timeout chain per rustfmt

## [0.1.62](https://github.com/Mearman/cascade/compare/cascade-v0.1.61...cascade-v0.1.62) - 2026-06-03

### Other

- update Cargo.toml dependencies

## [0.1.61](https://github.com/Mearman/cascade/compare/cascade-v0.1.60...cascade-v0.1.61) - 2026-06-03

### Added

- *(cli-service)* implement the Linux system scope for cascade service

### Fixed

- *(cli-service)* correct the desktop scope prompt for Linux system support

### Other

- *(cli-service)* record Linux system scope as implemented

## [0.1.60](https://github.com/Mearman/cascade/compare/cascade-v0.1.59...cascade-v0.1.60) - 2026-06-03

### Added

- *(cascade)* resolve the service install scope from flags, session, and a desktop prompt
- *(cascade)* implement the Windows per-user scheduled-task service backend
- *(cascade)* implement the Linux systemd --user service backend
- *(cascade)* implement the macOS launchd service backend
- *(cascade)* wire cascade service into the clap command tree
- *(cascade)* scaffold the service module framework

### Fixed

- *(cascade)* satisfy Windows-gated clippy in the service backend
- *(cascade)* make async-trait an unconditional dependency
- *(cascade)* exit cleanly when no backends are configured

## [0.1.59](https://github.com/Mearman/cascade/compare/cascade-v0.1.58...cascade-v0.1.59) - 2026-06-03

### Other

- update Cargo.toml dependencies

## [0.1.58](https://github.com/Mearman/cascade/compare/cascade-v0.1.57...cascade-v0.1.58) - 2026-06-03

### Added

- *(cli)* cascade token issue/revoke/list and a --token flag on remote
- *(cascade)* surface the remote management verbs in the manager CLI
- *(cascade)* inject the backend factory for runtime BackendAdd
- *(cascade)* wire the management dispatcher into daemon backends at startup
- *(cascade)* add grant and remote management-plane CLI commands
- *(cascade)* wire engine-backed ContentProvider into ProjFS mount
- *(cascade)* serve the File Provider RPC bridge from the daemon
- *(cli)* prompt for device_name and per-peer name in p2p backend-add
- *(presenter-projfs)* wire ProjFS as the preferred Windows presenter
- *(p2p)* add invalid and no_permissions flags to FileInfo
- *(p2p)* add per-row sequence to FileInfo for delta sync
- *(p2p)* add request_id field to BEP Request/Response
- *(p2p)* add Version vector type and FileInfo field
- *(p2p)* add FileInfo.deleted flag to BEP wire protocol
- *(cli)* support p2p backend in backend-add wizard
- *(p2p)* unit + integration + Docker Compose e2e for the P2P backend
- *(p2p)* add cascade-backend-p2p crate with content-addressed storage
- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag
- *(cli,ci)* expose local backend and add end-to-end smoke tests
- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill
- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows
- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand
- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(cascade)* shut the daemon down gracefully on SIGTERM as well as SIGINT
- *(cascade)* fully-qualify the DeviceIdentity intra-doc link in grant.rs
- *(engine-manage)* sign capability tokens with the node's real device key
- *(engine)* confine pushed config rules and stop the sync runner
- *(cascade)* use a TOML literal string for the Windows path in grant test seed
- *(cascade)* fully-qualify ProjFS provider module-doc links
- *(cascade)* correct ProjFS runtime note and assert the multi-thread flavour
- *(cascade)* panic-proof the ProjFS provider runtime bridge and validate downloads
- *(cascade)* backtick FSKit in non-macOS test doc
- *(p2p)* surface review-flagged recommended issues from roadmap batch
- *(cli)* tighten p2p backend-add wizard output and discovery handling
- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import
- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper
- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends
- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- release v0.1.57
- release v0.1.56
- release v0.1.55
- release v0.1.54
- release v0.1.53
- release v0.1.52
- *(presenter-nfs)* type the NFS cache mode as an enum
- *(cascade)* use human-readable cache values in TOML fixture
- *(cascade-config)* type cache posture and quantity settings
- *(backend-p2p)* collapse connectivity flags into a DiscoveryReach posture
- release v0.1.51
- release v0.1.50
- release v0.1.49
- release v0.1.48
- release v0.1.47
- *(projfs-provider)* serve reads via Backend::read_range
- release v0.1.46
- release v0.1.45
- release v0.1.44
- release v0.1.43
- release v0.1.42
- release v0.1.41
- enforce clippy on all targets, scope restriction lints out of tests
- release v0.1.40
- release v0.1.39
- release v0.1.38
- release v0.1.37
- release v0.1.36
- release v0.1.35
- release v0.1.34
- release v0.1.33
- release v0.1.32
- release v0.1.31
- release v0.1.30
- release v0.1.29
- release v0.1.28
- release v0.1.27
- release v0.1.26
- release v0.1.25
- release v0.1.24
- release v0.1.23
- release v0.1.22
- *(presenter-projfs)* apply rustfmt to try_projfs Arc construction
- *(p2p)* cover WAN gossip end-to-end and in encode/decode round-trips
- release v0.1.21
- *(cli)* cover p2p backend-add config round-trip
- release v0.1.20
- release v0.1.19
- release v0.1.18
- release v0.1.17
- release v0.1.16
- release v0.1.15
- release v0.1.14
- release v0.1.13
- release v0.1.12
- release v0.1.11
- release v0.1.10
- release v0.1.9
- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]
- release v0.1.8
- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented
- release v0.1.7
- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers
- release v0.1.6
- release v0.1.5
- release v0.1.4
- release v0.1.3
- release v0.1.2
- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.57](https://github.com/Mearman/cascade/compare/v0.1.56...v0.1.57) - 2026-06-03

### Added

- *(cli)* cascade token issue/revoke/list and a --token flag on remote
- *(cascade)* surface the remote management verbs in the manager CLI
- *(cascade)* inject the backend factory for runtime BackendAdd
- *(cascade)* wire the management dispatcher into daemon backends at startup
- *(cascade)* add grant and remote management-plane CLI commands
- *(cascade)* wire engine-backed ContentProvider into ProjFS mount
- *(cascade)* serve the File Provider RPC bridge from the daemon
- *(cli)* prompt for device_name and per-peer name in p2p backend-add
- *(presenter-projfs)* wire ProjFS as the preferred Windows presenter
- *(p2p)* add invalid and no_permissions flags to FileInfo
- *(p2p)* add per-row sequence to FileInfo for delta sync
- *(p2p)* add request_id field to BEP Request/Response
- *(p2p)* add Version vector type and FileInfo field
- *(p2p)* add FileInfo.deleted flag to BEP wire protocol
- *(cli)* support p2p backend in backend-add wizard
- *(p2p)* unit + integration + Docker Compose e2e for the P2P backend
- *(p2p)* add cascade-backend-p2p crate with content-addressed storage
- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag
- *(cli,ci)* expose local backend and add end-to-end smoke tests
- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill
- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows
- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand
- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(cascade)* shut the daemon down gracefully on SIGTERM as well as SIGINT
- *(cascade)* fully-qualify the DeviceIdentity intra-doc link in grant.rs
- *(engine-manage)* sign capability tokens with the node's real device key
- *(engine)* confine pushed config rules and stop the sync runner
- *(cascade)* use a TOML literal string for the Windows path in grant test seed
- *(cascade)* fully-qualify ProjFS provider module-doc links
- *(cascade)* correct ProjFS runtime note and assert the multi-thread flavour
- *(cascade)* panic-proof the ProjFS provider runtime bridge and validate downloads
- *(cascade)* backtick FSKit in non-macOS test doc
- *(p2p)* surface review-flagged recommended issues from roadmap batch
- *(cli)* tighten p2p backend-add wizard output and discovery handling
- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import
- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper
- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends
- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- release v0.1.56
- release v0.1.55
- release v0.1.54
- release v0.1.53
- release v0.1.52
- *(presenter-nfs)* type the NFS cache mode as an enum
- *(cascade)* use human-readable cache values in TOML fixture
- *(cascade-config)* type cache posture and quantity settings
- *(backend-p2p)* collapse connectivity flags into a DiscoveryReach posture
- release v0.1.51
- release v0.1.50
- release v0.1.49
- release v0.1.48
- release v0.1.47
- *(projfs-provider)* serve reads via Backend::read_range
- release v0.1.46
- release v0.1.45
- release v0.1.44
- release v0.1.43
- release v0.1.42
- release v0.1.41
- enforce clippy on all targets, scope restriction lints out of tests
- release v0.1.40
- release v0.1.39
- release v0.1.38
- release v0.1.37
- release v0.1.36
- release v0.1.35
- release v0.1.34
- release v0.1.33
- release v0.1.32
- release v0.1.31
- release v0.1.30
- release v0.1.29
- release v0.1.28
- release v0.1.27
- release v0.1.26
- release v0.1.25
- release v0.1.24
- release v0.1.23
- release v0.1.22
- *(presenter-projfs)* apply rustfmt to try_projfs Arc construction
- *(p2p)* cover WAN gossip end-to-end and in encode/decode round-trips
- release v0.1.21
- *(cli)* cover p2p backend-add config round-trip
- release v0.1.20
- release v0.1.19
- release v0.1.18
- release v0.1.17
- release v0.1.16
- release v0.1.15
- release v0.1.14
- release v0.1.13
- release v0.1.12
- release v0.1.11
- release v0.1.10
- release v0.1.9
- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]
- release v0.1.8
- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented
- release v0.1.7
- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers
- release v0.1.6
- release v0.1.5
- release v0.1.4
- release v0.1.3
- release v0.1.2
- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.56](https://github.com/Mearman/cascade/compare/cascade-v0.1.55...cascade-v0.1.56) - 2026-06-03

### Other

- update Cargo.toml dependencies

## [0.1.55](https://github.com/Mearman/cascade/compare/cascade-v0.1.54...cascade-v0.1.55) - 2026-06-03

### Fixed

- *(cascade)* shut the daemon down gracefully on SIGTERM as well as SIGINT

## [0.1.54](https://github.com/Mearman/cascade/compare/cascade-v0.1.53...cascade-v0.1.54) - 2026-06-03

### Added

- *(cli)* cascade token issue/revoke/list and a --token flag on remote

### Fixed

- *(cascade)* fully-qualify the DeviceIdentity intra-doc link in grant.rs
- *(engine-manage)* sign capability tokens with the node's real device key

## [0.1.53](https://github.com/Mearman/cascade/compare/cascade-v0.1.52...cascade-v0.1.53) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.52](https://github.com/Mearman/cascade/compare/cascade-v0.1.51...cascade-v0.1.52) - 2026-06-02

### Other

- *(presenter-nfs)* type the NFS cache mode as an enum
- *(cascade)* use human-readable cache values in TOML fixture
- *(cascade-config)* type cache posture and quantity settings
- *(backend-p2p)* collapse connectivity flags into a DiscoveryReach posture

## [0.1.51](https://github.com/Mearman/cascade/compare/cascade-v0.1.50...cascade-v0.1.51) - 2026-06-02

### Added

- *(cascade)* surface the remote management verbs in the manager CLI
- *(cascade)* inject the backend factory for runtime BackendAdd

### Fixed

- *(engine)* confine pushed config rules and stop the sync runner

## [0.1.50](https://github.com/Mearman/cascade/compare/cascade-v0.1.49...cascade-v0.1.50) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.49](https://github.com/Mearman/cascade/compare/cascade-v0.1.48...cascade-v0.1.49) - 2026-06-02

### Added

- *(cascade)* wire the management dispatcher into daemon backends at startup
- *(cascade)* add grant and remote management-plane CLI commands

### Fixed

- *(cascade)* use a TOML literal string for the Windows path in grant test seed

## [0.1.48](https://github.com/Mearman/cascade/compare/cascade-v0.1.47...cascade-v0.1.48) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.47](https://github.com/Mearman/cascade/compare/cascade-v0.1.46...cascade-v0.1.47) - 2026-06-02

### Other

- *(projfs-provider)* serve reads via Backend::read_range

## [0.1.46](https://github.com/Mearman/cascade/compare/cascade-v0.1.45...cascade-v0.1.46) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.45](https://github.com/Mearman/cascade/compare/cascade-v0.1.44...cascade-v0.1.45) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.44](https://github.com/Mearman/cascade/compare/cascade-v0.1.43...cascade-v0.1.44) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.43](https://github.com/Mearman/cascade/compare/cascade-v0.1.42...cascade-v0.1.43) - 2026-06-02

### Added

- *(cascade)* wire engine-backed ContentProvider into ProjFS mount

### Fixed

- *(cascade)* fully-qualify ProjFS provider module-doc links
- *(cascade)* correct ProjFS runtime note and assert the multi-thread flavour
- *(cascade)* panic-proof the ProjFS provider runtime bridge and validate downloads

## [0.1.42](https://github.com/Mearman/cascade/compare/cascade-v0.1.41...cascade-v0.1.42) - 2026-06-02

### Other

- update Cargo.toml dependencies

## [0.1.41](https://github.com/Mearman/cascade/compare/cascade-v0.1.40...cascade-v0.1.41) - 2026-06-02

### Fixed

- *(cascade)* backtick FSKit in non-macOS test doc

### Other

- enforce clippy on all targets, scope restriction lints out of tests

## [0.1.40](https://github.com/Mearman/cascade/compare/cascade-v0.1.39...cascade-v0.1.40) - 2026-06-01

### Added

- *(cascade)* serve the File Provider RPC bridge from the daemon

## [0.1.39](https://github.com/Mearman/cascade/compare/cascade-v0.1.38...cascade-v0.1.39) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.38](https://github.com/Mearman/cascade/compare/cascade-v0.1.37...cascade-v0.1.38) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.37](https://github.com/Mearman/cascade/compare/cascade-v0.1.36...cascade-v0.1.37) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.36](https://github.com/Mearman/cascade/compare/cascade-v0.1.35...cascade-v0.1.36) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.35](https://github.com/Mearman/cascade/compare/cascade-v0.1.34...cascade-v0.1.35) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.34](https://github.com/Mearman/cascade/compare/cascade-v0.1.33...cascade-v0.1.34) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.33](https://github.com/Mearman/cascade/compare/cascade-v0.1.32...cascade-v0.1.33) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.32](https://github.com/Mearman/cascade/compare/cascade-v0.1.31...cascade-v0.1.32) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.31](https://github.com/Mearman/cascade/compare/cascade-v0.1.30...cascade-v0.1.31) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.30](https://github.com/Mearman/cascade/compare/cascade-v0.1.29...cascade-v0.1.30) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.29](https://github.com/Mearman/cascade/compare/cascade-v0.1.28...cascade-v0.1.29) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.28](https://github.com/Mearman/cascade/compare/cascade-v0.1.27...cascade-v0.1.28) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.27](https://github.com/Mearman/cascade/compare/cascade-v0.1.26...cascade-v0.1.27) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.26](https://github.com/Mearman/cascade/compare/cascade-v0.1.25...cascade-v0.1.26) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.25](https://github.com/Mearman/cascade/compare/cascade-v0.1.24...cascade-v0.1.25) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.24](https://github.com/Mearman/cascade/compare/cascade-v0.1.23...cascade-v0.1.24) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.23](https://github.com/Mearman/cascade/compare/cascade-v0.1.22...cascade-v0.1.23) - 2026-06-01

### Other

- update Cargo.toml dependencies

## [0.1.22](https://github.com/Mearman/cascade/compare/cascade-v0.1.21...cascade-v0.1.22) - 2026-06-01

### Added

- *(cli)* prompt for device_name and per-peer name in p2p backend-add
- *(presenter-projfs)* wire ProjFS as the preferred Windows presenter
- *(p2p)* add invalid and no_permissions flags to FileInfo
- *(p2p)* add per-row sequence to FileInfo for delta sync
- *(p2p)* add request_id field to BEP Request/Response
- *(p2p)* add Version vector type and FileInfo field
- *(p2p)* add FileInfo.deleted flag to BEP wire protocol
- *(cli)* support p2p backend in backend-add wizard
- *(p2p)* unit + integration + Docker Compose e2e for the P2P backend
- *(p2p)* add cascade-backend-p2p crate with content-addressed storage
- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag
- *(cli,ci)* expose local backend and add end-to-end smoke tests
- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill
- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows
- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand
- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(p2p)* surface review-flagged recommended issues from roadmap batch
- *(cli)* tighten p2p backend-add wizard output and discovery handling
- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import
- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper
- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends
- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- *(presenter-projfs)* apply rustfmt to try_projfs Arc construction
- *(p2p)* cover WAN gossip end-to-end and in encode/decode round-trips
- release v0.1.21
- *(cli)* cover p2p backend-add config round-trip
- release v0.1.20
- release v0.1.19
- release v0.1.18
- release v0.1.17
- release v0.1.16
- release v0.1.15
- release v0.1.14
- release v0.1.13
- release v0.1.12
- release v0.1.11
- release v0.1.10
- release v0.1.9
- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]
- release v0.1.8
- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented
- release v0.1.7
- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers
- release v0.1.6
- release v0.1.5
- release v0.1.4
- release v0.1.3
- release v0.1.2
- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.21](https://github.com/Mearman/cascade/compare/v0.1.20...v0.1.21) - 2026-05-31

### Added

- *(p2p)* add request_id field to BEP Request/Response
- *(p2p)* add Version vector type and FileInfo field
- *(p2p)* add FileInfo.deleted flag to BEP wire protocol
- *(cli)* support p2p backend in backend-add wizard

### Fixed

- *(cli)* tighten p2p backend-add wizard output and discovery handling

### Other

- *(cli)* cover p2p backend-add config round-trip

## [0.1.20](https://github.com/Mearman/cascade/compare/v0.1.19...v0.1.20) - 2026-05-31

### Added

- *(p2p)* unit + integration + Docker Compose e2e for the P2P backend

## [0.1.19](https://github.com/Mearman/cascade/compare/v0.1.18...v0.1.19) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.18](https://github.com/Mearman/cascade/compare/v0.1.17...v0.1.18) - 2026-05-31

### Added

- *(p2p)* add cascade-backend-p2p crate with content-addressed storage
- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag
- *(cli,ci)* expose local backend and add end-to-end smoke tests
- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill
- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows
- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand
- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import
- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper
- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends
- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- release v0.1.17
- release v0.1.16
- release v0.1.15
- release v0.1.14
- release v0.1.13
- release v0.1.12
- release v0.1.11
- release v0.1.10
- release v0.1.9
- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]
- release v0.1.8
- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented
- release v0.1.7
- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers
- release v0.1.6
- release v0.1.5
- release v0.1.4
- release v0.1.3
- release v0.1.2
- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.17](https://github.com/Mearman/cascade/compare/cascade-v0.1.16...cascade-v0.1.17) - 2026-05-31

### Added

- *(p2p)* add cascade-backend-p2p crate with content-addressed storage
- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag
- *(cli,ci)* expose local backend and add end-to-end smoke tests
- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill
- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows
- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand
- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import
- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper
- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends
- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- release v0.1.16
- release v0.1.15
- release v0.1.14
- release v0.1.13
- release v0.1.12
- release v0.1.11
- release v0.1.10
- release v0.1.9
- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]
- release v0.1.8
- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented
- release v0.1.7
- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers
- release v0.1.6
- release v0.1.5
- release v0.1.4
- release v0.1.3
- release v0.1.2
- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.16](https://github.com/Mearman/cascade/compare/v0.1.15...v0.1.16) - 2026-05-31

### Added

- *(cli)* enable P2P optimisation layer via [p2p] config and --p2p flag

## [0.1.15](https://github.com/Mearman/cascade/compare/v0.1.14...v0.1.15) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.14](https://github.com/Mearman/cascade/compare/v0.1.13...v0.1.14) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.13](https://github.com/Mearman/cascade/compare/v0.1.12...v0.1.13) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.12](https://github.com/Mearman/cascade/compare/v0.1.11...v0.1.12) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.11](https://github.com/Mearman/cascade/compare/v0.1.10...v0.1.11) - 2026-05-31

### Added

- *(cli,ci)* expose local backend and add end-to-end smoke tests

## [0.1.10](https://github.com/Mearman/cascade/compare/v0.1.9...v0.1.10) - 2026-05-31

### Other

- update Cargo.toml dependencies

## [0.1.9](https://github.com/Mearman/cascade/compare/v0.1.8...v0.1.9) - 2026-05-31

### Added

- *(mount)* implement NFS mount on Linux
- *(mount)* implement cascade stop on Windows via taskkill

### Fixed

- *(ci)* silence Linux unmount_path clippy lint and gate Windows-unused import

### Other

- *(build)* hoist dirs to workspace deps and fix lint comment
- *(mount)* cover Windows stop and Linux NFS command construction
- *(cli)* split is_process_alive by cfg to drop #[allow]

## [0.1.8](https://github.com/Mearman/cascade/compare/v0.1.7...v0.1.8) - 2026-05-31

### Added

- *(mount)* wire FUSE on Linux and net-use WebDAV on Windows

### Fixed

- *(mount)* doc link only resolves on macOS; describe behaviour inline instead
- *(mount)* silence Windows clippy on unused try_nfs/mount_nfs and doc backticks
- *(mount)* include Windows in VfsPresenter import for try_webdav
- *(mount)* bring VfsPresenter into scope on Linux and WebDavPresenter on Windows
- *(cli)* allow non-const fn on is_process_alive (unix branch isn't const)
- *(mount)* silence dead_code on Windows for unix-only stop helper

### Other

- *(expr)* gate DISK.free assertion to unix where statfs is implemented
- cargo fmt
- *(mount)* silence dead_code on Windows for make_ctx (only used by gated tests)
- *(mount)* gate stop tests to unix where stop is actually implemented

## [0.1.7](https://github.com/Mearman/cascade/compare/v0.1.6...v0.1.7) - 2026-05-30

### Added

- *(cli)* add --no-mount flag to skip macOS WebDAV/NFS auto-mount
- *(cli)* unmount WebDAV mount on cascade stop
- *(webdav)* lazy-load directory contents on demand

### Fixed

- *(mount)* recover from stale WebDAV mounts whose server is dead
- *(mount)* force-evict dead WebDAV mounts and handle residual EEXIST
- *(auth)* replace silent OAuth fallback with explicit --device-code flag
- *(mount)* evict stale mounts on startup and use localhost for WebDAV
- *(webdav)* avoid blocking the tokio runtime while wiring backends

### Other

- cargo fmt
- *(mount)* replace raw fs calls with path-aware error helpers

## [0.1.6](https://github.com/Mearman/cascade/compare/v0.1.5...v0.1.6) - 2026-05-29

### Other

- update Cargo.toml dependencies

## [0.1.5](https://github.com/Mearman/cascade/compare/v0.1.4...v0.1.5) - 2026-05-29

### Other

- update Cargo.toml dependencies

## [0.1.4](https://github.com/Mearman/cascade/compare/v0.1.3...v0.1.4) - 2026-05-29

### Other

- update Cargo.toml dependencies

## [0.1.3](https://github.com/Mearman/cascade/compare/v0.1.2...v0.1.3) - 2026-05-29

### Other

- update Cargo.toml dependencies

## [0.1.2](https://github.com/Mearman/cascade/compare/v0.1.1...v0.1.2) - 2026-05-29

### Added

- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- release v0.1.1
- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests

## [0.1.1](https://github.com/Mearman/cascade/compare/v0.1.0...v0.1.1) - 2026-05-29

### Added

- *(mount)* add FSKit as primary macOS presenter with proper fallback cleanup
- *(mount)* prefer NFSv4 on macOS, fall back to v3 with escalation
- *(mount)* use WebDAV presenter on macOS, NFS fallback elsewhere
- add cascade-presenter-webdav to workspace members
- *(mount)* retry NFS mount with admin privileges on macOS
- *(auth)* support user-provided OAuth clients
- *(auth)* add localhost redirect OAuth2 flow and compile-time credentials
- *(init)* add non-interactive flags for scripted setup
- *(mount)* wire NFS presenter into sync runner
- *(cli)* implement cache warm and cache clear commands
- *(cascade)* implement PID file and SIGTERM for cascade stop
- *(cascade)* prompt for type-specific credentials in backend add
- *(cascade)* prompt for S3 credentials in init wizard
- *(cascade)* wire multi-backend dispatcher into cascade start
- *(cascade)* add backend-auth command for gdrive OAuth device-code flow
- *(cli)* add cascade init command with guided setup
- *(ci)* maximise strictness of all quality gates
- add backend-add and backend-remove CLI commands
- sync runner auto-pins new files, mount starts cache manager
- wire pin/unpin/pin-list/cache CLI commands to cache manager
- add cache manager with pinning, eviction, and lifecycle policies
- *(cli)* implement status and backend-list with real state DB queries
- *(nfs)* bridge NFS procedures to VFS tree via NfsContext
- *(engine)* integrate .cascade config filtering into sync runner
- *(cli)* wire start command to NFS server, sync runner, and GDrive backend
- *(cli)* cascade binary with clap commands and integration tests

### Fixed

- *(ci)* replace platform-specific doc link with generic description
- *(ci)* allow missing_const_for_fn on non-macOS unmount_path stub
- *(ci)* gate VfsPresenter and WebDavPresenter imports to macOS only
- *(ci)* gate macOS-only tests behind cfg target_os, fix clippy in presenter-webdav
- *(mount)* resolve nfsv4/webdav conflict — WebDAV → NFS fallback chain on macOS
- *(ci)* suppress missing_const_for_fn and unnecessary_wraps on non-macOS stubs
- *(cli)* suppress dead_code for is_mounted stub on non-macOS
- *(cli)* remove unimplemented backend type claims from help text and display
- *(mount)* gate NFS helpers behind #[cfg(target_os = "macos")]
- *(mount)* guard against double-start using PID file liveness check
- *(init)* register backend in state DB after writing config
- *(backend)* sync config.toml on backend-add and backend-remove
- *(cache)* use config_dir() helper for DB path in open_db()
- *(init)* write gdrive credential file during cascade init
- *(cli)* check PID file liveness in cascade status
- *(cascade)* gate nix dependency and stop() on unix cfg
- *(cascade)* clean up pre-existing clippy errors in test files
- *(cascade)* fail loudly on missing config files and remove unsupported local backend
- *(auth)* platform-guard token storage and redact OAuthConfig debug output
- *(cascade)* resolve clippy errors in CLI modules
- *(cascade)* resolve test compile errors after sync API changes
- resolve reconciliation conflicts and RwLock type mismatch
- *(fuse)* use Generation newtype and commit mount.rs format
- resolve reconciliation conflicts in mount CLI, clippy warnings

### Other

- remove hardcoded toolchain paths from git hooks
- *(engine)* separate sync runner from Engine::start()
- *(cli)* add integration tests for CLI command functions
- fmt after CliContext refactor
- *(cli)* introduce CliContext for shared config paths and verbosity
- apply cargo fmt across workspace
- apply automated clippy fixes across workspace
- fmt fixes from shared compilation CI
- add engine lifecycle and init config integration tests
- *(cli)* use Engine struct in mount command
- add NFS/FUSE presenter integration tests
- add P2P integration, e2e, and property tests
- add 11 integration tests for expression evaluation and providers
- add 8 integration tests for conflict detection and multi-backend VFS
- add 8 integration tests for cache lifecycle
- add integration tests for config, state DB, and VFS routing
- clippy and rustfmt pass across workspace
- add .cascade fixture files for config parser integration tests
