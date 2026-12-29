# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.9](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.8...cascade-capabilities-v0.2.9) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(adopt)* wait up to an hour for a shared tree that cannot be reached
- *(adopt)* keep the digest's form out of the name of a later variant
- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(adopt)* wait out a shared tree that is away for half an hour
- *(adopt)* name a later variant with the digits of its digest alone
- release v0.2.8 [skip ci]
- release v0.2.7 [skip ci]
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.8](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.7...cascade-capabilities-v0.2.8) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.7 [skip ci]
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.6...cascade-capabilities-v0.2.7) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.5...cascade-capabilities-v0.2.6) - 2026-12-29

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.4...cascade-capabilities-v0.2.5) - 2026-12-27

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.3...cascade-capabilities-v0.2.4) - 2026-12-27

### Added

- place a file no target has room for by ranges of its blocks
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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.3 [skip ci]
- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.2...cascade-capabilities-v0.2.3) - 2026-12-27

### Added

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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(web-api)* create a file atomically when the write says it must not exist
- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- rustfmt
- satisfy clippy and rustfmt
- *(web-api)* race writes that must create a file
- release v0.2.2 [skip ci]
- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.1...cascade-capabilities-v0.2.2) - 2026-12-26

### Added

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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(adopt)* store a file that changed again beside its earlier variant
- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(adopt)* store every later variant and name every failure
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.2.0...cascade-capabilities-v0.2.1) - 2026-12-26

### Added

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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.2.0 [skip ci]
- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.199...cascade-capabilities-v0.2.0) - 2026-12-26

### Added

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
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- depend on the crates of this repository by path alone
- *(capabilities)* kill a program only once it has started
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
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.198...cascade-capabilities-v0.1.199) - 2026-12-25

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(adopt)* store nothing for a file that changes during its upload
- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- move the peer transport into cascade-backend-p2p
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.197...cascade-capabilities-v0.1.198) - 2026-12-25

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.196...cascade-capabilities-v0.1.197) - 2026-12-25

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.195...cascade-capabilities-v0.1.196) - 2026-12-25

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.194...cascade-capabilities-v0.1.195) - 2026-12-25

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.193...cascade-capabilities-v0.1.194) - 2026-12-24

### Added

- *(backend-p2p)* share over relayed and hole-punched sessions
- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- allow large uploads time to finish, and fail a file alone
- *(composite)* bound the list of under-replicated files
- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.192...cascade-capabilities-v0.1.193) - 2026-12-24

### Added

- *(capabilities)* link peers to a group and import its records
- *(capabilities)* add share.restrict and share.unrestrict
- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.192 [skip ci]
- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.191...cascade-capabilities-v0.1.192) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(capabilities)* name the file when its local source cannot be opened
- *(capabilities)* fail only the file whose upload body ends early
- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(capabilities)* apply rustfmt to the upload body
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.190...cascade-capabilities-v0.1.191) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.189...cascade-capabilities-v0.1.190) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(capabilities)* wait for an unreachable server during adoption
- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.189 [skip ci]
- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.188...cascade-capabilities-v0.1.189) - 2026-12-23

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(capabilities)* give every test runtime a retention that outlasts it
- *(capabilities)* keep operation records for the whole conformance run
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.187...cascade-capabilities-v0.1.188) - 2026-12-23

### Added

- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.186...cascade-capabilities-v0.1.187) - 2026-12-23

### Added

- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.186 [skip ci]
- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.185...cascade-capabilities-v0.1.186) - 2026-12-23

### Added

- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- keep a request's cost from growing with the size of the store
- release v0.1.185 [skip ci]
- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.184...cascade-capabilities-v0.1.185) - 2026-12-23

### Added

- *(contracts)* emit the PWA's capability types from the registry
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(cascade)* answer uploads in flight before closing the backends on stop
- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(capabilities)* hold changes to the same answers on every surface
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.183...cascade-capabilities-v0.1.184) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.182...cascade-capabilities-v0.1.183) - 2026-12-22

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(presenter-webdav)* store a PUT body without holding it in memory
- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- release v0.1.182 [skip ci]
- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.181...cascade-capabilities-v0.1.182) - 2026-12-22

### Added

- *(cascade)* run adoptions as the adopt.run capability
- *(cascade)* the daemon offers one capability registry to its HTTP API and its peers
- *(capabilities)* serve the registry to peers as the device the handshake named
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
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

### Fixed

- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(cascade)* keep the source files under the length cap and link the docs
- release v0.1.181 [skip ci]
- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.180...cascade-capabilities-v0.1.181) - 2026-12-22

### Added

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

### Fixed

- *(capabilities)* compare the capability reference without its line endings
- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- *(cascade)* follow the exec crate's released version
- generate the capability reference and check the contract against the router
- move the node's config.toml into its own crate
- release v0.1.180 [skip ci]
- depend on Herald's release tag through one workspace entry

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-capabilities-v0.1.179...cascade-capabilities-v0.1.180) - 2026-12-22

### Added

- *(capabilities)* confer and withdraw grants as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(capabilities)* a verified owner has the authority of the node
- *(capabilities)* lifecycle policies as capabilities
- *(capabilities)* list grants, tokens and the audit log as capabilities
- *(capabilities)* pin and cache as capabilities, and derive their commands
- *(capabilities)* authorise by the node's grants and audit before the effect
- *(capabilities)* declare the first reads once and derive their commands

### Fixed

- *(capabilities)* pin.list needs status:read, and check every name
- *(capabilities)* declare no content on the reads

### Other

- depend on Herald's release tag through one workspace entry
