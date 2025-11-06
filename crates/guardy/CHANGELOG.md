# Changelog

All notable changes to this project will be documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.2] - 2025-11-06

### Added

- `.guardyignore` file support for hierarchical file exclusion patterns
  - Works like `.gitignore` with glob patterns relative to the file location
  - Respects patterns during directory scanning via WalkBuilder
  - Filters directly specified files (e.g., from git hooks with `{staged_files}`)
  - Allows excluding documentation, examples, and test fixtures from secret scanning

## [0.2.1] - 2025-11-04

### Added

- Implemented `builtin` field in hook configuration for cleaner syntax
  - Hooks can now use `builtin: ["validate_commit_msg"]` instead of
    `run: "guardy_builtin:validate_commit_msg"`
  - Builtin commands execute with negative priority (-100) to run before custom commands
  - Optional field with default empty array for backward compatibility

### Changed

- Updated guardy.yaml to use new `builtin` field syntax for commit-msg hook

### Fixed

- Test compatibility with new optional `builtin` field using `..Default::default()` pattern

## [0.2.0] - 2025-11-03

### Added

- Restored v0.1.0 visual output and enhanced progress display for scanner
- GitLab CI integration

### Changed

- Extracted supercli and system-profile into separate repositories

## [Unreleased]

### Planned

- Customization options for commit message validation
  - Configurable allowed commit types
  - Scope validation rules
  - Custom validation patterns
