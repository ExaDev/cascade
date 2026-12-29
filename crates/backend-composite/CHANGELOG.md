# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.9](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.8...cascade-backend-composite-v0.2.9) - 2026-12-29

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

### Other

- release v0.2.8 [skip ci]
- release v0.2.7 [skip ci]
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

## [0.2.8](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.7...cascade-backend-composite-v0.2.8) - 2026-12-29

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

### Other

- release v0.2.7 [skip ci]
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

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.6...cascade-backend-composite-v0.2.7) - 2026-12-29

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

### Other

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

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.5...cascade-backend-composite-v0.2.6) - 2026-12-29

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

### Other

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

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.4...cascade-backend-composite-v0.2.5) - 2026-12-27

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

### Other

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

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.3...cascade-backend-composite-v0.2.4) - 2026-12-27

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

### Other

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

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.2...cascade-backend-composite-v0.2.3) - 2026-12-27

### Added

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

### Other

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

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.1...cascade-backend-composite-v0.2.2) - 2026-12-26

### Added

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

### Other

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

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.2.0...cascade-backend-composite-v0.2.1) - 2026-12-26

### Added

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

### Other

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

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.199...cascade-backend-composite-v0.2.0) - 2026-12-26

### Added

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

### Other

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

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.198...cascade-backend-composite-v0.1.199) - 2026-12-25

### Added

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

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.197...cascade-backend-composite-v0.1.198) - 2026-12-25

### Added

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

### Other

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

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.196...cascade-backend-composite-v0.1.197) - 2026-12-25

### Added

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

### Other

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

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.195...cascade-backend-composite-v0.1.196) - 2026-12-25

### Added

- require copies in more than one zone with min_zones
- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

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

### Other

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

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.194...cascade-backend-composite-v0.1.195) - 2026-12-25

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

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

### Other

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

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.193...cascade-backend-composite-v0.1.194) - 2026-12-24

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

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

### Other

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

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.192...cascade-backend-composite-v0.1.193) - 2026-12-24

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.191...cascade-backend-composite-v0.1.192) - 2026-12-24

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.190...cascade-backend-composite-v0.1.191) - 2026-12-24

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.189...cascade-backend-composite-v0.1.190) - 2026-12-24

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.188...cascade-backend-composite-v0.1.189) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.187...cascade-backend-composite-v0.1.188) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.186...cascade-backend-composite-v0.1.187) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.185...cascade-backend-composite-v0.1.186) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.184...cascade-backend-composite-v0.1.185) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.183...cascade-backend-composite-v0.1.184) - 2026-12-23

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.182...cascade-backend-composite-v0.1.183) - 2026-12-22

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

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

### Other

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

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.181...cascade-backend-composite-v0.1.182) - 2026-12-22

### Added

- *(capabilities)* folder.replication.watch, folder.changes and sync.progress subscriptions
- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* ask each child for a directory by its own id
- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.180...cascade-backend-composite-v0.1.181) - 2026-12-22

### Added

- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.179...cascade-backend-composite-v0.1.180) - 2026-12-22

### Added

- *(backend-composite)* report the authority's content digest
- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.178...cascade-backend-composite-v0.1.179) - 2026-12-22

### Added

- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.177...cascade-backend-composite-v0.1.178) - 2026-12-22

### Added

- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.176...cascade-backend-composite-v0.1.177) - 2026-12-21

### Added

- *(engine)* add a conditional delete to the backend trait
- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.175...cascade-backend-composite-v0.1.176) - 2026-12-21

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.174...cascade-backend-composite-v0.1.175) - 2026-12-21

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.173...cascade-backend-composite-v0.1.174) - 2026-12-21

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.172...cascade-backend-composite-v0.1.173) - 2026-12-20

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.171...cascade-backend-composite-v0.1.172) - 2026-12-20

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.170...cascade-backend-composite-v0.1.171) - 2026-12-19

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.169...cascade-backend-composite-v0.1.170) - 2026-12-18

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.168...cascade-backend-composite-v0.1.169) - 2026-12-18

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.168](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.167...cascade-backend-composite-v0.1.168) - 2026-12-10

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.167](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.166...cascade-backend-composite-v0.1.167) - 2026-12-10

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.166](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.165...cascade-backend-composite-v0.1.166) - 2026-12-08

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.165](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.164...cascade-backend-composite-v0.1.165) - 2026-12-08

### Added

- *(placement)* keep zones, settled files and last figures under weighted placement
- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.164](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.163...cascade-backend-composite-v0.1.164) - 2026-12-08

### Added

- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.163](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.162...cascade-backend-composite-v0.1.163) - 2026-12-07

### Added

- *(p2p)* exchange storage budgets between peers and weigh placement by them
- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.162](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.161...cascade-backend-composite-v0.1.162) - 2026-12-04

### Added

- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* refuse a stale fenced commit before the authority takes it
- *(composite)* write durability copies under the commit's fence
- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.161](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.160...cascade-backend-composite-v0.1.161) - 2026-12-04

### Added

- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.160](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.159...cascade-backend-composite-v0.1.160) - 2026-12-04

### Added

- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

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

## [0.1.159](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.158...cascade-backend-composite-v0.1.159) - 2026-12-04

### Added

- *(engine)* commit a plain write against the version its client was served
- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported

## [0.1.158](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.157...cascade-backend-composite-v0.1.158) - 2026-12-04

### Added

- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* count only verified copies and pass over stalled targets
- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported

## [0.1.157](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.156...cascade-backend-composite-v0.1.157) - 2026-12-04

### Added

- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* report the other children's changes when a store child cannot answer
- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported

## [0.1.156](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.155...cascade-backend-composite-v0.1.156) - 2026-12-04

### Added

- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported

## [0.1.155](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.154...cascade-backend-composite-v0.1.155) - 2026-12-04

### Added

- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(composite)* place every file when one of them fails
- *(composite)* write a file under a directory at its full path
- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- release v0.1.154 [skip ci]
- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported

## [0.1.154](https://github.com/ExaDev/cascade/compare/cascade-backend-composite-v0.1.153...cascade-backend-composite-v0.1.154) - 2026-12-04

### Added

- *(backend-composite)* name paths by native id
- *(backend-composite)* place files on several backends by policy

### Fixed

- *(backend-composite)* join an upload's directory and name with a slash
- *(backend-composite)* report absent paths as not found and close every child

### Other

- run the scaled composite scenario once, in a release build
- *(backend-composite)* format and satisfy clippy on the close and not-found paths
- *(backend-composite)* a malformed policy tree fails the resolve
- *(backend-composite)* a replica arriving in a later poll is not reported
