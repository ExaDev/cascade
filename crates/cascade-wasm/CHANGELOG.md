# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.9](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.8...cascade-wasm-v0.2.9) - 2026-12-29

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.8](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.7...cascade-wasm-v0.2.8) - 2026-12-29

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.6...cascade-wasm-v0.2.7) - 2026-12-29

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.6 [skip ci]
- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.5...cascade-wasm-v0.2.6) - 2026-12-29

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.5 [skip ci]
- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.4...cascade-wasm-v0.2.5) - 2026-12-27

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.4 [skip ci]
- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.3...cascade-wasm-v0.2.4) - 2026-12-27

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.3 [skip ci]
- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.2...cascade-wasm-v0.2.3) - 2026-12-27

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.2 [skip ci]
- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.1...cascade-wasm-v0.2.2) - 2026-12-26

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.1 [skip ci]
- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.2.0...cascade-wasm-v0.2.1) - 2026-12-26

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.2.0 [skip ci]
- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.199...cascade-wasm-v0.2.0) - 2026-12-26

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.199 [skip ci]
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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.198...cascade-wasm-v0.1.199) - 2026-12-25

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.197...cascade-wasm-v0.1.198) - 2026-12-25

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.196...cascade-wasm-v0.1.197) - 2026-12-25

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.195...cascade-wasm-v0.1.196) - 2026-12-25

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.194...cascade-wasm-v0.1.195) - 2026-12-25

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.193...cascade-wasm-v0.1.194) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.192...cascade-wasm-v0.1.193) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.191...cascade-wasm-v0.1.192) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.190...cascade-wasm-v0.1.191) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.189...cascade-wasm-v0.1.190) - 2026-12-24

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.189 [skip ci]
- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.188...cascade-wasm-v0.1.189) - 2026-12-23

### Added

- *(capabilities)* answer node.identity and call the registry from the TUI and the browser node
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* keep the session route, which reports the page's own sign-ins
- *(capabilities)* drop the helpers the removed callers left unused
- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- apply rustfmt
- *(wasm)* split the query from a route that still exists, and regenerate the references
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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.187...cascade-wasm-v0.1.188) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.186...cascade-wasm-v0.1.187) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.185...cascade-wasm-v0.1.186) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.184...cascade-wasm-v0.1.185) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.183...cascade-wasm-v0.1.184) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.182...cascade-wasm-v0.1.183) - 2026-12-22

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.181...cascade-wasm-v0.1.182) - 2026-12-22

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.180...cascade-wasm-v0.1.181) - 2026-12-22

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.179...cascade-wasm-v0.1.180) - 2026-12-22

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.178...cascade-wasm-v0.1.179) - 2026-12-22

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.177...cascade-wasm-v0.1.178) - 2026-12-22

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.176...cascade-wasm-v0.1.177) - 2026-12-21

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.175...cascade-wasm-v0.1.176) - 2026-12-21

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.174...cascade-wasm-v0.1.175) - 2026-12-21

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.173...cascade-wasm-v0.1.174) - 2026-12-21

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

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
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.172...cascade-wasm-v0.1.173) - 2026-12-20

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.172 [skip ci]
- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.171...cascade-wasm-v0.1.172) - 2026-12-20

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.171 [skip ci]
- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.170...cascade-wasm-v0.1.171) - 2026-12-19

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.170 [skip ci]
- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.169...cascade-wasm-v0.1.170) - 2026-12-18

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.169 [skip ci]
- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.168...cascade-wasm-v0.1.169) - 2026-12-18

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.168 [skip ci]
- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.168](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.167...cascade-wasm-v0.1.168) - 2026-12-10

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.167 [skip ci]
- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.167](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.166...cascade-wasm-v0.1.167) - 2026-12-10

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.166](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.165...cascade-wasm-v0.1.166) - 2026-12-08

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.165](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.164...cascade-wasm-v0.1.165) - 2026-12-08

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.164](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.163...cascade-wasm-v0.1.164) - 2026-12-08

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.163](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.162...cascade-wasm-v0.1.163) - 2026-12-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.162](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.161...cascade-wasm-v0.1.162) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.161](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.160...cascade-wasm-v0.1.161) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.160](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.159...cascade-wasm-v0.1.160) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.159 [skip ci]
- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.159](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.158...cascade-wasm-v0.1.159) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.158 [skip ci]
- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.158](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.157...cascade-wasm-v0.1.158) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.157 [skip ci]
- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.157](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.156...cascade-wasm-v0.1.157) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.156 [skip ci]
- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.156](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.155...cascade-wasm-v0.1.156) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.155 [skip ci]
- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.155](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.154...cascade-wasm-v0.1.155) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.154 [skip ci]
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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.154](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.153...cascade-wasm-v0.1.154) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.153](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.152...cascade-wasm-v0.1.153) - 2026-12-04

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.152](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.151...cascade-wasm-v0.1.152) - 2026-12-03

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.151](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.150...cascade-wasm-v0.1.151) - 2026-12-03

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.150](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.149...cascade-wasm-v0.1.150) - 2026-12-03

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.149](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.148...cascade-wasm-v0.1.149) - 2026-12-03

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.148](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.147...cascade-wasm-v0.1.148) - 2026-12-02

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.147](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.146...cascade-wasm-v0.1.147) - 2026-12-01

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.146](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.145...cascade-wasm-v0.1.146) - 2026-12-01

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.145](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.144...cascade-wasm-v0.1.145) - 2026-12-01

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.144](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.143...cascade-wasm-v0.1.144) - 2026-12-01

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.143](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.142...cascade-wasm-v0.1.143) - 2026-12-01

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.142](https://github.com/ExaDev/cascade/compare/cascade-wasm-v0.1.141...cascade-wasm-v0.1.142) - 2026-11-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.141](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.140...cascade-wasm-v0.1.141) - 2026-06-17

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.140](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.139...cascade-wasm-v0.1.140) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.139](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.138...cascade-wasm-v0.1.139) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.138](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.137...cascade-wasm-v0.1.138) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.137](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.136...cascade-wasm-v0.1.137) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.136](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.135...cascade-wasm-v0.1.136) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.135](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.134...cascade-wasm-v0.1.135) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.134](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.133...cascade-wasm-v0.1.134) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.133](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.132...cascade-wasm-v0.1.133) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.132](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.131...cascade-wasm-v0.1.132) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.131](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.130...cascade-wasm-v0.1.131) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.130](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.129...cascade-wasm-v0.1.130) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.129 [skip ci]
- release v0.1.128 [skip ci]
- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.129](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.128...cascade-wasm-v0.1.129) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.128 [skip ci]
- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.128](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.127...cascade-wasm-v0.1.128) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.127](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.126...cascade-wasm-v0.1.127) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.126](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.125...cascade-wasm-v0.1.126) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.125](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.124...cascade-wasm-v0.1.125) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.124](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.123...cascade-wasm-v0.1.124) - 2026-06-16

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.123](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.122...cascade-wasm-v0.1.123) - 2026-06-15

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.122](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.121...cascade-wasm-v0.1.122) - 2026-06-15

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.121 [skip ci]
- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.121](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.120...cascade-wasm-v0.1.121) - 2026-06-15

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.120 [skip ci]
- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.120](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.119...cascade-wasm-v0.1.120) - 2026-06-12

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.119 [skip ci]
- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.119](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.118...cascade-wasm-v0.1.119) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.118 [skip ci]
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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.118](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.117...cascade-wasm-v0.1.118) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.117](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.116...cascade-wasm-v0.1.117) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.116](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.115...cascade-wasm-v0.1.116) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.115](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.114...cascade-wasm-v0.1.115) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.114](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.113...cascade-wasm-v0.1.114) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.113](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.112...cascade-wasm-v0.1.113) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.112](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.111...cascade-wasm-v0.1.112) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.111](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.110...cascade-wasm-v0.1.111) - 2026-06-11

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* add path field to FileEntry literal; document nested-listing follow-up
- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.110](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.109...cascade-wasm-v0.1.110) - 2026-06-08

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.109](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.108...cascade-wasm-v0.1.109) - 2026-06-08

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.108](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.107...cascade-wasm-v0.1.108) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.107](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.106...cascade-wasm-v0.1.107) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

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
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.106](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.105...cascade-wasm-v0.1.106) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.105 [skip ci]
- release v0.1.104 [skip ci]
- release v0.1.103 [skip ci]
- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.105](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.104...cascade-wasm-v0.1.105) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.104 [skip ci]
- release v0.1.103 [skip ci]
- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.104](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.103...cascade-wasm-v0.1.104) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.103 [skip ci]
- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.103](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.102...cascade-wasm-v0.1.103) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.102 [skip ci]
- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.102](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.101...cascade-wasm-v0.1.102) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.101 [skip ci]
- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.101](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.100...cascade-wasm-v0.1.101) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.100 [skip ci]
- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.100](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.99...cascade-wasm-v0.1.100) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.99 [skip ci]
- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.99](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.98...cascade-wasm-v0.1.99) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.98 [skip ci]
- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.98](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.97...cascade-wasm-v0.1.98) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.97 [skip ci]
- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.97](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.96...cascade-wasm-v0.1.97) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* exclude cache and sync modules from wasm32 target
- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- *(wasm)* cover the limit= query truncation in the router
- release v0.1.96 [skip ci]
- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.96](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.95...cascade-wasm-v0.1.96) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- *(wasm)* inject engine state into the router and add contract tests
- release v0.1.95 [skip ci]
- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.95](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.94...cascade-wasm-v0.1.95) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.94 [skip ci]
- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.94](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.93...cascade-wasm-v0.1.94) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.93 [skip ci]
- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.93](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.92...cascade-wasm-v0.1.93) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.92 [skip ci]
- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.92](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.91...cascade-wasm-v0.1.92) - 2026-06-07

### Added

- *(wasm)* add file delete mutator for engine storage consistency
- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.91 [skip ci]
- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.91](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.90...cascade-wasm-v0.1.91) - 2026-06-06

### Added

- *(wasm)* wire lifecycle policies, pin deletion, peers, and query params
- *(wasm)* wire POST /v1/backends and POST /v1/pins through engine storage
- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- *(cascade-wasm)* apply cargo fmt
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
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.90](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.89...cascade-wasm-v0.1.90) - 2026-06-06

### Added

- *(web)* wire Google Drive API to populate engine file storage
- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.89 [skip ci]
- release v0.1.88 [skip ci]
- release v0.1.87 [skip ci]
- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.89](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.88...cascade-wasm-v0.1.89) - 2026-06-06

### Added

- *(wasm)* wire Google Drive auth route and token restore
- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.88 [skip ci]
- release v0.1.87 [skip ci]
- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.88](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.87...cascade-wasm-v0.1.88) - 2026-06-06

### Added

- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.87 [skip ci]
- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.87](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.86...cascade-wasm-v0.1.87) - 2026-06-06

### Added

- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.86 [skip ci]
- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.86](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.85...cascade-wasm-v0.1.86) - 2026-06-06

### Added

- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.85 [skip ci]
- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.85](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.84...cascade-wasm-v0.1.85) - 2026-06-06

### Added

- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.84 [skip ci]
- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.84](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.83...cascade-wasm-v0.1.84) - 2026-06-06

### Added

- *(wasm)* wire engine storage through PWA request handlers
- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.83 [skip ci]
- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.83](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.82...cascade-wasm-v0.1.83) - 2026-06-06

### Added

- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Fixed

- *(wasm)* suppress dead_code on EngineState scaffold

### Other

- release v0.1.82 [skip ci]
- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.82](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.81...cascade-wasm-v0.1.82) - 2026-06-06

### Added

- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.81 [skip ci]
- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.81](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.80...cascade-wasm-v0.1.81) - 2026-06-06

### Added

- *(wasm)* wire WASM adapters into cascade-wasm for portable engine construction
- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.80 [skip ci]
- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.80](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.79...cascade-wasm-v0.1.80) - 2026-06-05

### Added

- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.79 [skip ci]
- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.79](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.78...cascade-wasm-v0.1.79) - 2026-06-05

### Added

- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.78 [skip ci]
- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.78](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.77...cascade-wasm-v0.1.78) - 2026-06-05

### Added

- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.77 [skip ci]
- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.77](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.76...cascade-wasm-v0.1.77) - 2026-06-04

### Added

- *(wasm)* wire unified handle_request API and session state
- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- *(wasm)* fix unresolved doc links in cascade-wasm crate root
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.76](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.75...cascade-wasm-v0.1.76) - 2026-06-04

### Added

- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- release v0.1.75 [skip ci]
- apply cargo fmt to portable traits and cascade-wasm

## [0.1.75](https://github.com/Mearman/cascade/compare/cascade-wasm-v0.1.74...cascade-wasm-v0.1.75) - 2026-06-04

### Added

- *(wasm)* add cascade-wasm crate proving wasm32-unknown-unknown toolchain

### Other

- apply cargo fmt to portable traits and cascade-wasm
