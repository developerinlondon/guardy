# Changelog

All notable changes to guardy.run will be documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-rc.1] - TBD

### Added

- Initial install site for guardy
- Installer script that detects OS architecture and downloads the appropriate binary
- Deployed to Cloudflare Pages

### Changed

- Updated installer to work with new `guardy-X.Y.Z` CLI tag format
  - CLI version detection now looks for `guardy-` prefix instead of `v` prefix
  - Simplified GitLab API parsing for cleaner version detection
- Release infrastructure: Changed site tag format from `guardy.run-vX.Y.Z` to `guardy.run-X.Y.Z`
  - Site release tags now use format without `v` prefix (e.g., `guardy.run-0.1.0`)
  - Test tags use `test-guardy.run-` prefix (e.g., `test-guardy.run-0.1.0`)
  - Consistent with CLI tag format for uniformity across the project

### Fixed

- Installer now correctly detects OS architecture and maps to Rust target triples
  - Added musl vs gnu libc detection for Linux using `ldd --version`
  - Properly maps OS/arch combinations to full target triples:
    - Linux x64: `x86_64-unknown-linux-gnu` or `x86_64-unknown-linux-musl`
    - Linux ARM64: `aarch64-unknown-linux-gnu` or `aarch64-unknown-linux-musl`
    - macOS Intel: `x86_64-apple-darwin`
    - macOS Apple Silicon: `aarch64-apple-darwin`
  - Correctly constructs download URLs matching GitLab release asset format
