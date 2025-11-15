# Changelog

All notable changes to guardy.dev will be documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0-rc.1] - TBD

### Added

- Initial documentation site built with Next.js 16 and Fumadocs
- Comprehensive guardy documentation
- Deployed to Cloudflare Pages

### Changed

- Release infrastructure: Changed site tag format from `guardy.dev-vX.Y.Z` to `guardy.dev-X.Y.Z`
  - Site release tags now use format without `v` prefix (e.g., `guardy.dev-0.1.0`)
  - Test tags use `test-guardy.dev-` prefix (e.g., `test-guardy.dev-0.1.0`)
  - Consistent with CLI tag format for uniformity across the project
