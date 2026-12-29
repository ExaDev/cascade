# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.9](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.8...cascade-leasefs-v0.2.9) - 2026-12-29

### Added

- *(leasefs)* show the live files of another volume through an overlay
- *(leasefs)* repair stripes whose shards are lost or damaged
- *(leasefs)* compact small writes from a 1 + m journal into (k, m) stripes
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* do not send shards while too few hosts take them
- *(leasefs)* share the fences and epochs of a store between processes
- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.8 [skip ci]
- release v0.2.7 [skip ci]
- *(leasefs)* give the patience of the volume tests in minutes
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.8](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.7...cascade-leasefs-v0.2.8) - 2026-12-29

### Added

- *(leasefs)* show the live files of another volume through an overlay
- *(leasefs)* repair stripes whose shards are lost or damaged
- *(leasefs)* compact small writes from a 1 + m journal into (k, m) stripes
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* share the fences and epochs of a store between processes
- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.7 [skip ci]
- *(leasefs)* give the patience of the volume tests in minutes
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.6...cascade-leasefs-v0.2.7) - 2026-12-29

### Added

- *(leasefs)* show the live files of another volume through an overlay
- *(leasefs)* repair stripes whose shards are lost or damaged
- *(leasefs)* compact small writes from a 1 + m journal into (k, m) stripes
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* share the fences and epochs of a store between processes
- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- *(leasefs)* give the patience of the volume tests in minutes
- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.5...cascade-leasefs-v0.2.6) - 2026-12-29

### Added

- *(leasefs)* compact small writes from a 1 + m journal into (k, m) stripes
- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.4...cascade-leasefs-v0.2.5) - 2026-12-27

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.3...cascade-leasefs-v0.2.4) - 2026-12-27

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.2...cascade-leasefs-v0.2.3) - 2026-12-27

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.1...cascade-leasefs-v0.2.2) - 2026-12-26

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.2.0...cascade-leasefs-v0.2.1) - 2026-12-26

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.2.0 [skip ci]
- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.199...cascade-leasefs-v0.2.0) - 2026-12-26

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* match a directory and all below it with a double star
- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- *(leasefs)* visit only the discarded range of a swap device
- *(leasefs)* write only the new extents of a volume in a commit
- release v0.1.199 [skip ci]
- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.198...cascade-leasefs-v0.1.199) - 2026-12-25

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- check that every crate forbids unsafe code and holds only Rust
- release v0.1.198 [skip ci]
- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.197...cascade-leasefs-v0.1.198) - 2026-12-25

### Added

- *(leasefs)* store chunks, trees, fsync epochs and swap for fabric
- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* keep every commit when several run at once
- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.196...cascade-leasefs-v0.1.197) - 2026-12-25

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.195...cascade-leasefs-v0.1.196) - 2026-12-25

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.194...cascade-leasefs-v0.1.195) - 2026-12-25

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.193...cascade-leasefs-v0.1.194) - 2026-12-24

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.193 [skip ci]
- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.192...cascade-leasefs-v0.1.193) - 2026-12-24

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- *(leasefs)* take wire-mesh from one revision named in the workspace
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.191...cascade-leasefs-v0.1.192) - 2026-12-24

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.190...cascade-leasefs-v0.1.191) - 2026-12-24

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.189...cascade-leasefs-v0.1.190) - 2026-12-24

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.188...cascade-leasefs-v0.1.189) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.187...cascade-leasefs-v0.1.188) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(leasefs)* [**breaking**] move to the wire-mesh revision with mutual TLS cluster RPC
- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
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

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.186...cascade-leasefs-v0.1.187) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.186 [skip ci]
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

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.185...cascade-leasefs-v0.1.186) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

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

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.184...cascade-leasefs-v0.1.185) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.183...cascade-leasefs-v0.1.184) - 2026-12-23

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.182...cascade-leasefs-v0.1.183) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.181...cascade-leasefs-v0.1.182) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.180...cascade-leasefs-v0.1.181) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.179...cascade-leasefs-v0.1.180) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.178...cascade-leasefs-v0.1.179) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.177...cascade-leasefs-v0.1.178) - 2026-12-22

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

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

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.176...cascade-leasefs-v0.1.177) - 2026-12-21

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.176 [skip ci]
- release v0.1.175 [skip ci]
- release v0.1.174 [skip ci]
- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.175...cascade-leasefs-v0.1.176) - 2026-12-21

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.175 [skip ci]
- release v0.1.174 [skip ci]
- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.174...cascade-leasefs-v0.1.175) - 2026-12-21

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.174 [skip ci]
- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.173...cascade-leasefs-v0.1.174) - 2026-12-21

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.173 [skip ci]
- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.172...cascade-leasefs-v0.1.173) - 2026-12-20

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.171...cascade-leasefs-v0.1.172) - 2026-12-20

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.170...cascade-leasefs-v0.1.171) - 2026-12-19

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.169...cascade-leasefs-v0.1.170) - 2026-12-18

### Added

- *(m7)* add multi-peer CAS/WAL replication over wire-mesh-tokio and APFS F_FULLFSYNC backend
- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* satisfy Windows clippy const fn and cfg durability test in cascade-leasefs
- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct

### Other

- release v0.1.169 [skip ci]

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-leasefs-v0.1.168...cascade-leasefs-v0.1.169) - 2026-12-18

### Added

- *(m2)* add Cauchy RS, 1+m WAL, CLOCK_BOOTTIME ABD, Loop 1 & Spike S1 io_uring recall
- *(m1)* add leasefs CasLeaseStore, presenter-vm-attach, and presenter-fuse split DAX (Spike S3)

### Fixed

- *(m7)* pin cross-OS fabric-schema/traits and cfg-gate unix cas-direct
