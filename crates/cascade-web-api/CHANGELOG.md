# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.2.2...cascade-web-api-v0.2.3) - 2026-12-27

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.2.1...cascade-web-api-v0.2.2) - 2026-12-26

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.2.0...cascade-web-api-v0.2.1) - 2026-12-26

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.199...cascade-web-api-v0.2.0) - 2026-12-26

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.198...cascade-web-api-v0.1.199) - 2026-12-25

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.197...cascade-web-api-v0.1.198) - 2026-12-25

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.197 [skip ci]
- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.196...cascade-web-api-v0.1.197) - 2026-12-25

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.196 [skip ci]
- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.195...cascade-web-api-v0.1.196) - 2026-12-25

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.195 [skip ci]
- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.194...cascade-web-api-v0.1.195) - 2026-12-25

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.194 [skip ci]
- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.193...cascade-web-api-v0.1.194) - 2026-12-24

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.193 [skip ci]
- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.192...cascade-web-api-v0.1.193) - 2026-12-24

### Added

- *(membership)* end a peer's access with its removal from a wire-mesh group
- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.192 [skip ci]
- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.191...cascade-web-api-v0.1.192) - 2026-12-24

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.191 [skip ci]
- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.190...cascade-web-api-v0.1.191) - 2026-12-24

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.190 [skip ci]
- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.189...cascade-web-api-v0.1.190) - 2026-12-24

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.189 [skip ci]
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.188...cascade-web-api-v0.1.189) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.187...cascade-web-api-v0.1.188) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.186...cascade-web-api-v0.1.187) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.185...cascade-web-api-v0.1.186) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.185 [skip ci]
- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.184...cascade-web-api-v0.1.185) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(cascade)* count a PID file only while its daemon holds the lock
- *(web-api)* stop declaring the removed error schema module
- *(presenter-webdav)* store a PUT body without holding it in memory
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

- *(web-api)* drop the error schema nothing parses
- *(web-api)* open terminals through the terminal.open stream
- *(web-api)* serve file content through the content capabilities only
- *(web-api)* drop the REST management routes the registry replaced
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.183...cascade-web-api-v0.1.184) - 2026-12-23

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.182...cascade-web-api-v0.1.183) - 2026-12-22

### Added

- *(wasm)* the worker answers capabilities from the registry's contracts
- *(web-api)* serve the registry to agents at /mcp
- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(presenter-webdav)* store a PUT body without holding it in memory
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

- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.181...cascade-web-api-v0.1.182) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- release v0.1.181 [skip ci]
- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.180...cascade-web-api-v0.1.181) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(capabilities)* file.read, file.write and file.archive as content capabilities
- *(capabilities)* folder reads as capabilities
- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- *(web-api)* read route paths without slicing strings
- generate the capability reference and check the contract against the router
- release v0.1.180 [skip ci]
- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.179...cascade-web-api-v0.1.180) - 2026-12-22

### Added

- *(web-api)* serve the capability registry beside the hand-written routes
- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- *(web-api)* do not link a private item from public documentation
- depend on Herald's release tag through one workspace entry
- release v0.1.179 [skip ci]
- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.178...cascade-web-api-v0.1.179) - 2026-12-22

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- release v0.1.178 [skip ci]
- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.177...cascade-web-api-v0.1.178) - 2026-12-22

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- *(web-api)* classify every route and scan every source for registrations
- release v0.1.177 [skip ci]
- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.176...cascade-web-api-v0.1.177) - 2026-12-21

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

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

- *(web-api)* drop an unused closure parameter
- release v0.1.176 [skip ci]
- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.175...cascade-web-api-v0.1.176) - 2026-12-21

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* issue an owner session only on proof of control of the node
- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- *(web-api)* refuse any route outside the logins that answers without a session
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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.174...cascade-web-api-v0.1.175) - 2026-12-21

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.173...cascade-web-api-v0.1.174) - 2026-12-21

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.172...cascade-web-api-v0.1.173) - 2026-12-20

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.171...cascade-web-api-v0.1.172) - 2026-12-20

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.170...cascade-web-api-v0.1.171) - 2026-12-19

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.169...cascade-web-api-v0.1.170) - 2026-12-18

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.168...cascade-web-api-v0.1.169) - 2026-12-18

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.168](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.167...cascade-web-api-v0.1.168) - 2026-12-10

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.167](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.166...cascade-web-api-v0.1.167) - 2026-12-10

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.166 [skip ci]
- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.166](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.165...cascade-web-api-v0.1.166) - 2026-12-08

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.165 [skip ci]
- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.165](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.164...cascade-web-api-v0.1.165) - 2026-12-08

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.164 [skip ci]
- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.164](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.163...cascade-web-api-v0.1.164) - 2026-12-08

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.163 [skip ci]
- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.163](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.162...cascade-web-api-v0.1.163) - 2026-12-07

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.162 [skip ci]
- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.162](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.161...cascade-web-api-v0.1.162) - 2026-12-04

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.161 [skip ci]
- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.161](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.160...cascade-web-api-v0.1.161) - 2026-12-04

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* take a P2P backend's folder id from its registered id
- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.160 [skip ci]
- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.160](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.159...cascade-web-api-v0.1.160) - 2026-12-04

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.159 [skip ci]
- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.159](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.158...cascade-web-api-v0.1.159) - 2026-12-04

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- keep a plain write over a version its client never read on every presenter
- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- format the plain-write changes and import the moved commit types in policy tests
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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.158](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.157...cascade-web-api-v0.1.158) - 2026-12-04

### Added

- *(web-api)* serve a folder's verified replication status
- *(p2p)* exchange block holdings between peers
- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.157](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.156...cascade-web-api-v0.1.157) - 2026-12-04

### Added

- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.156](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.155...cascade-web-api-v0.1.156) - 2026-12-04

### Added

- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.155](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.154...cascade-web-api-v0.1.155) - 2026-12-04

### Added

- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* serve every mounted backend through the file routes
- *(engine)* register each mounted backend under its configured type
- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.154](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.153...cascade-web-api-v0.1.154) - 2026-12-04

### Added

- *(web-api)* serve a path's block holdings
- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.153](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.152...cascade-web-api-v0.1.153) - 2026-12-04

### Added

- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(web-api)* check If-Match in the same step as the write
- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.152](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.151...cascade-web-api-v0.1.152) - 2026-12-03

### Added

- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.151](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.150...cascade-web-api-v0.1.151) - 2026-12-03

### Added

- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.150](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.149...cascade-web-api-v0.1.150) - 2026-12-03

### Added

- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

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
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.149](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.148...cascade-web-api-v0.1.149) - 2026-12-03

### Added

- *(engine)* carry each listed file's size in DirEntry
- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.148 [skip ci]
- release v0.1.147 [skip ci]
- release v0.1.146 [skip ci]
- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.148](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.147...cascade-web-api-v0.1.148) - 2026-12-02

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.147 [skip ci]
- release v0.1.146 [skip ci]
- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.147](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.146...cascade-web-api-v0.1.147) - 2026-12-01

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.146 [skip ci]
- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.146](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.145...cascade-web-api-v0.1.146) - 2026-12-01

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.145 [skip ci]
- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.145](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.144...cascade-web-api-v0.1.145) - 2026-12-01

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.144 [skip ci]
- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.144](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.143...cascade-web-api-v0.1.144) - 2026-12-01

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.143 [skip ci]
- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.143](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.142...cascade-web-api-v0.1.143) - 2026-12-01

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Fixed

- *(webdav)* keep the 10 MiB PUT body limit
- *(webdav)* reject a PUT whose body cannot be read whole

### Other

- release v0.1.142 [skip ci]
- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.142](https://github.com/ExaDev/cascade/compare/cascade-web-api-v0.1.141...cascade-web-api-v0.1.142) - 2026-11-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.141 [skip ci]
- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/ExaDev/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/ExaDev/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/ExaDev/cascade/pull/27))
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

## [0.1.141](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.140...cascade-web-api-v0.1.141) - 2026-06-17

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- Android SAF create/delete/rename, write-back error surfacing, and a single-use exec-websocket ticket ([#35](https://github.com/Mearman/cascade/pull/35))
- release v0.1.140 [skip ci]
- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/Mearman/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.140](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.139...cascade-web-api-v0.1.140) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.139 [skip ci]
- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/Mearman/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.139](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.138...cascade-web-api-v0.1.139) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- Fill the read-only UI gaps: web/mobile/CLI writes, exec, TUI ([#33](https://github.com/Mearman/cascade/pull/33))
- release v0.1.138 [skip ci]
- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.138](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.137...cascade-web-api-v0.1.138) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.137 [skip ci]
- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.137](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.136...cascade-web-api-v0.1.137) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.136 [skip ci]
- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.136](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.135...cascade-web-api-v0.1.136) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.135 [skip ci]
- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.135](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.134...cascade-web-api-v0.1.135) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.134 [skip ci]
- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.134](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.133...cascade-web-api-v0.1.134) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.133 [skip ci]
- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.133](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.132...cascade-web-api-v0.1.133) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.132 [skip ci]
- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.132](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.131...cascade-web-api-v0.1.132) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- bump tower-http from 0.6.11 to 0.7.0 ([#27](https://github.com/Mearman/cascade/pull/27))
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

## [0.1.131](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.130...cascade-web-api-v0.1.131) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.130](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.129...cascade-web-api-v0.1.130) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.129](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.128...cascade-web-api-v0.1.129) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.128](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.127...cascade-web-api-v0.1.128) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.127](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.126...cascade-web-api-v0.1.127) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.126](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.125...cascade-web-api-v0.1.126) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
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

## [0.1.125](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.124...cascade-web-api-v0.1.125) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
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

## [0.1.124](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.123...cascade-web-api-v0.1.124) - 2026-06-16

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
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

## [0.1.123](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.122...cascade-web-api-v0.1.123) - 2026-06-15

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]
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

## [0.1.122](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.121...cascade-web-api-v0.1.122) - 2026-06-15

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.121 [skip ci]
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

## [0.1.121](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.120...cascade-web-api-v0.1.121) - 2026-06-15

### Added

- *(engine)* compile vfs/engine/changefeed under the portable feature
- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.120](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.119...cascade-web-api-v0.1.120) - 2026-06-12

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.119](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.118...cascade-web-api-v0.1.119) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.118](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.117...cascade-web-api-v0.1.118) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.117](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.116...cascade-web-api-v0.1.117) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.116](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.115...cascade-web-api-v0.1.116) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.115](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.114...cascade-web-api-v0.1.115) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.114](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.113...cascade-web-api-v0.1.114) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.113](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.112...cascade-web-api-v0.1.113) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.112](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.111...cascade-web-api-v0.1.112) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.111](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.110...cascade-web-api-v0.1.111) - 2026-06-11

### Added

- *(engine)* mount backends uniformly under a neutral VFS root
- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.110](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.109...cascade-web-api-v0.1.110) - 2026-06-08

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.109](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.108...cascade-web-api-v0.1.109) - 2026-06-08

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.108](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.107...cascade-web-api-v0.1.108) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.107](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.106...cascade-web-api-v0.1.107) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.106](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.105...cascade-web-api-v0.1.106) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.105](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.104...cascade-web-api-v0.1.105) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.104](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.103...cascade-web-api-v0.1.104) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.103](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.102...cascade-web-api-v0.1.103) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.102](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.101...cascade-web-api-v0.1.102) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.101](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.100...cascade-web-api-v0.1.101) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.100](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.99...cascade-web-api-v0.1.100) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.99](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.98...cascade-web-api-v0.1.99) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.98](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.97...cascade-web-api-v0.1.98) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.97](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.96...cascade-web-api-v0.1.97) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.96](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.95...cascade-web-api-v0.1.96) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.95](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.94...cascade-web-api-v0.1.95) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.94](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.93...cascade-web-api-v0.1.94) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.93](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.92...cascade-web-api-v0.1.93) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.92](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.91...cascade-web-api-v0.1.92) - 2026-06-07

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.91](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.90...cascade-web-api-v0.1.91) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.90](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.89...cascade-web-api-v0.1.90) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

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

## [0.1.89](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.88...cascade-web-api-v0.1.89) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.88](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.87...cascade-web-api-v0.1.88) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.87](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.86...cascade-web-api-v0.1.87) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.86](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.85...cascade-web-api-v0.1.86) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.85](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.84...cascade-web-api-v0.1.85) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.84](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.83...cascade-web-api-v0.1.84) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.83](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.82...cascade-web-api-v0.1.83) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.82](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.81...cascade-web-api-v0.1.82) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.81](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.80...cascade-web-api-v0.1.81) - 2026-06-06

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.80](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.79...cascade-web-api-v0.1.80) - 2026-06-05

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.79](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.78...cascade-web-api-v0.1.79) - 2026-06-05

### Added

- *(auth)* PWA authentication via pairing code, shared secret, and device code
- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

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

## [0.1.78](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.77...cascade-web-api-v0.1.78) - 2026-06-05

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.77 [skip ci]
- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.77](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.76...cascade-web-api-v0.1.77) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.76 [skip ci]
- release v0.1.75 [skip ci]
- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.76](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.75...cascade-web-api-v0.1.76) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.75 [skip ci]
- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.75](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.74...cascade-web-api-v0.1.75) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.74 [skip ci]
- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.74](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.73...cascade-web-api-v0.1.74) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.73 [skip ci]
- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.73](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.72...cascade-web-api-v0.1.73) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.72 [skip ci]
- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.72](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.71...cascade-web-api-v0.1.72) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.71 [skip ci]
- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.71](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.70...cascade-web-api-v0.1.71) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- release v0.1.70 [skip ci]
- *(web-api)* apply cargo fmt to web-api crate

## [0.1.70](https://github.com/Mearman/cascade/compare/cascade-web-api-v0.1.69...cascade-web-api-v0.1.70) - 2026-06-04

### Added

- *(web-api)* add daemon HTTP JSON API for the v1 PWA

### Other

- *(web-api)* apply cargo fmt to web-api crate
