# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.9](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.8...cascade-exec-v0.2.9) - 2026-12-29

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.8](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.7...cascade-exec-v0.2.8) - 2026-12-29

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.7](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.6...cascade-exec-v0.2.7) - 2026-12-29

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.6](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.5...cascade-exec-v0.2.6) - 2026-12-29

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.5](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.4...cascade-exec-v0.2.5) - 2026-12-27

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.4](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.3...cascade-exec-v0.2.4) - 2026-12-27

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.3](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.2...cascade-exec-v0.2.3) - 2026-12-27

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.2](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.1...cascade-exec-v0.2.2) - 2026-12-26

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.1](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.2.0...cascade-exec-v0.2.1) - 2026-12-26

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.2.0](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.199...cascade-exec-v0.2.0) - 2026-12-26

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.199](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.198...cascade-exec-v0.1.199) - 2026-12-25

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.198](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.197...cascade-exec-v0.1.198) - 2026-12-25

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.197](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.196...cascade-exec-v0.1.197) - 2026-12-25

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.196](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.195...cascade-exec-v0.1.196) - 2026-12-25

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.195](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.194...cascade-exec-v0.1.195) - 2026-12-25

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.194](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.193...cascade-exec-v0.1.194) - 2026-12-24

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.193](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.192...cascade-exec-v0.1.193) - 2026-12-24

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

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
- *(exec)* print with cmd's echo on Windows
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

## [0.1.192](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.191...cascade-exec-v0.1.192) - 2026-12-24

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- *(exec)* print with cmd's echo on Windows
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

## [0.1.191](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.190...cascade-exec-v0.1.191) - 2026-12-24

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- *(exec)* print with cmd's echo on Windows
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

## [0.1.190](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.189...cascade-exec-v0.1.190) - 2026-12-24

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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
- *(exec)* print with cmd's echo on Windows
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

## [0.1.189](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.188...cascade-exec-v0.1.189) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.188 [skip ci]
- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.188](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.187...cascade-exec-v0.1.188) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.187 [skip ci]
- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.187](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.186...cascade-exec-v0.1.187) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.186 [skip ci]
- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.186](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.185...cascade-exec-v0.1.186) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.185 [skip ci]
- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.185](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.184...cascade-exec-v0.1.185) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.184 [skip ci]
- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.184](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.183...cascade-exec-v0.1.184) - 2026-12-23

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.183 [skip ci]
- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.183](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.182...cascade-exec-v0.1.183) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.182 [skip ci]
- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.182](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.181...cascade-exec-v0.1.182) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.181 [skip ci]
- *(exec)* print with cmd's echo on Windows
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

## [0.1.181](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.180...cascade-exec-v0.1.181) - 2026-12-22

### Added

- *(capabilities)* terminal and process sessions as stream capabilities
- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* a pseudo-terminal session's exit no longer waits for end of file
- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- *(exec)* print with cmd's echo on Windows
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

## [0.1.180](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.179...cascade-exec-v0.1.180) - 2026-12-22

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.179](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.178...cascade-exec-v0.1.179) - 2026-12-22

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* report a process's exit after all of its output
- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.178](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.177...cascade-exec-v0.1.178) - 2026-12-22

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.177](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.176...cascade-exec-v0.1.177) - 2026-12-21

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.176](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.175...cascade-exec-v0.1.176) - 2026-12-21

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.175](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.174...cascade-exec-v0.1.175) - 2026-12-21

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.174](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.173...cascade-exec-v0.1.174) - 2026-12-21

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.173](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.172...cascade-exec-v0.1.173) - 2026-12-20

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.172](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.171...cascade-exec-v0.1.172) - 2026-12-20

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.171](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.170...cascade-exec-v0.1.171) - 2026-12-19

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.170](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.169...cascade-exec-v0.1.170) - 2026-12-18

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.169](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.168...cascade-exec-v0.1.169) - 2026-12-18

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.168](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.167...cascade-exec-v0.1.168) - 2026-12-10

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.167](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.166...cascade-exec-v0.1.167) - 2026-12-10

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.166](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.165...cascade-exec-v0.1.166) - 2026-12-08

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.165](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.164...cascade-exec-v0.1.165) - 2026-12-08

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.164](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.163...cascade-exec-v0.1.164) - 2026-12-08

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.163](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.162...cascade-exec-v0.1.163) - 2026-12-07

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.162](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.161...cascade-exec-v0.1.162) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.161](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.160...cascade-exec-v0.1.161) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.160](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.159...cascade-exec-v0.1.160) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.159](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.158...cascade-exec-v0.1.159) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.158](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.157...cascade-exec-v0.1.158) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.157](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.156...cascade-exec-v0.1.157) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.156](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.155...cascade-exec-v0.1.156) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.155](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.154...cascade-exec-v0.1.155) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.154](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.153...cascade-exec-v0.1.154) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.153](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.152...cascade-exec-v0.1.153) - 2026-12-04

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.152](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.151...cascade-exec-v0.1.152) - 2026-12-03

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.151](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.150...cascade-exec-v0.1.151) - 2026-12-03

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.150](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.149...cascade-exec-v0.1.150) - 2026-12-03

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.149](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.148...cascade-exec-v0.1.149) - 2026-12-03

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.148](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.147...cascade-exec-v0.1.148) - 2026-12-02

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.147](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.146...cascade-exec-v0.1.147) - 2026-12-01

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.146](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.145...cascade-exec-v0.1.146) - 2026-12-01

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.145](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.144...cascade-exec-v0.1.145) - 2026-12-01

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.144](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.143...cascade-exec-v0.1.144) - 2026-12-01

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.143](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.142...cascade-exec-v0.1.143) - 2026-12-01

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.142](https://github.com/ExaDev/cascade/compare/cascade-exec-v0.1.141...cascade-exec-v0.1.142) - 2026-11-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.141](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.140...cascade-exec-v0.1.141) - 2026-06-17

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.140](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.139...cascade-exec-v0.1.140) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.139](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.138...cascade-exec-v0.1.139) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.138](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.137...cascade-exec-v0.1.138) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.137](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.136...cascade-exec-v0.1.137) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.136](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.135...cascade-exec-v0.1.136) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.135](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.134...cascade-exec-v0.1.135) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.134](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.133...cascade-exec-v0.1.134) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.133](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.132...cascade-exec-v0.1.133) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.132](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.131...cascade-exec-v0.1.132) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.131](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.130...cascade-exec-v0.1.131) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.130](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.129...cascade-exec-v0.1.130) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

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

## [0.1.129](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.128...cascade-exec-v0.1.129) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.128 [skip ci]
- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.128](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.127...cascade-exec-v0.1.128) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.127 [skip ci]
- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.127](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.126...cascade-exec-v0.1.127) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.126 [skip ci]
- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.126](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.125...cascade-exec-v0.1.126) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.125 [skip ci]
- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.125](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.124...cascade-exec-v0.1.125) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.124 [skip ci]
- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.124](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.123...cascade-exec-v0.1.124) - 2026-06-16

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* de-flake the Windows process-event tests
- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.123 [skip ci]
- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.123](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.122...cascade-exec-v0.1.123) - 2026-06-15

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.122 [skip ci]
- release v0.1.121 [skip ci]

## [0.1.122](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.121...cascade-exec-v0.1.122) - 2026-06-15

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links

### Other

- release v0.1.121 [skip ci]

## [0.1.121](https://github.com/Mearman/cascade/compare/cascade-exec-v0.1.120...cascade-exec-v0.1.121) - 2026-06-15

### Added

- *(exec)* make session kill and teardown race-free for the data plane
- *(exec)* add crates/exec — PTY and process capability provider

### Fixed

- *(exec)* use cmd on Windows in the PTY spawn test
- *(docs)* resolve two broken intra-doc links
