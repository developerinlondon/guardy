# Changelog

All notable changes to this project will be documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.3] - 2025-11-08

### Added

- `ensure_clean` builtin hook for pre-push validation
  - Prevents pushing with uncommitted changes (modified, deleted, or untracked files)
  - Uses pure Rust `gix` library for microsecond-level performance
  - Shows helpful error messages listing uncommitted files
  - Only runs in pre-push hook (shows warning if used elsewhere)
  - Replaces previous shell script implementation in `.guardy.yml`
- `GitRepo::get_status()` method using gix's high-level status API
  - Detects modified, deleted, and untracked files
  - Fast iterator-based implementation
  - Comprehensive test coverage with 6 passing tests
- Configurable conventional commits validation via `.guardy.yml`
  - `allowed-types`: Customize allowed commit types (e.g., ["feat", "fix", "custom"])
  - `enforce-scope`: Require scope in all commit messages
  - Defaults to standard conventional commit types when not configured
- Breaking change support with `!` notation (e.g., `feat(api)!: breaking change`)
  - Displays `[BREAKING]` indicator in validation output
  - Uses git-conventional library's native breaking change detection

### Fixed

- Git hook scripts now properly pass arguments to guardy using `"$@"`
  - Fixes commit-msg hook not receiving commit message file path
  - Enables proper validation of commit messages

## [0.2.2] - 2025-11-06

### Changed

- Improved `guardy hooks install` output to be less noisy
  - Shows status for hooks already installed by guardy with consistent color scheme
  - Detects existing hook systems (lefthook, husky, pre-commit framework, lint-staged) by name
    instead of showing code snippets
  - Only warns when non-guardy hooks exist, cleanly showing which system is installed
  - Improved next steps formatting with bold commands and clear descriptions
  - Updated next steps message to reference `.guardy.yml` instead of `guardy.toml`

## [0.2.1] - 2025-11-06

### Added

- `.guardyignore` file support for hierarchical file exclusion patterns
  - Works like `.gitignore` with glob patterns relative to the file location
  - Respects patterns during directory scanning via WalkBuilder
  - Filters directly specified files (e.g., from git hooks with `{staged_files}`)
  - Allows excluding documentation, examples, and test fixtures from secret scanning
- Progressive parallel hook output with real-time status updates
  - Commands display "(started)" indicator when beginning execution
  - Results shown immediately as each command completes
  - Clear status markers: ○ (skip), ✔ (pass), ✗ (fail)
  - Maintains parallel execution while preventing output interleaving
  - Similar to lefthook's progressive output behavior
- Implemented `builtin` field in hook configuration for cleaner syntax
  - Hooks can now use `builtin: ["conventional_commits"]` instead of
    `run: "guardy_builtin:conventional_commits"`
  - Builtin commands execute with negative priority (-100) to run before custom commands
  - Optional field with default empty array for backward compatibility

### Changed

- Renamed `validate_commit_msg` builtin to `conventional_commits` for better clarity
- Updated guardy.yaml to use new `builtin` field syntax and naming
- Updated all documentation and examples to use `conventional_commits` naming
- Changed brand color from cyan to bright magenta to distinguish from lefthook
- Unified banner display across all commands (version, status, hooks) with consistent styling
- Added git commit SHA to banner display for easier version tracking

### Fixed

- Test compatibility with new optional `builtin` field using `..Default::default()` pattern

## [0.2.0] - 2025-11-03

### Added

- Restored v0.1.0 visual output and enhanced progress display for scanner
- GitLab CI integration

### Changed

- Extracted supercli and system-profile into separate repositories

## [Unreleased]

## [0.2.4-rc.1] - TBD

### Changed

- Release infrastructure: Changed git tag format from `vX.Y.Z` to `guardy-X.Y.Z`
  - Release tags now use `guardy-` prefix (e.g., `guardy-0.2.4`)
  - Test tags now use `test-guardy-` prefix (e.g., `test-guardy-0.2.4`)
  - No impact on binary functionality or existing installations
  - Mise users: Tags now appear as `gitlab:deepbrain.space/guardy@guardy-0.2.4`
  - More consistent naming with binary artifacts: `guardy-0.2.4-x86_64-unknown-linux-gnu.tar.gz`

### Planned

- Customization options for commit message validation
  - Configurable allowed commit types
  - Scope validation rules
  - Custom validation patterns
