# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
