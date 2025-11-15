# Moon Scripts Documentation

Reusable scripts for the Guardy monorepo, organized by project type. These scripts are invoked by
Moon tasks and support Rust, Node/TypeScript, and static sites.

## Directory Structure

```
.moon/scripts/
├── rust/           # Rust project scripts
│   ├── publish
│   ├── publish-undo
│   ├── publish-test-undo
│   ├── release-binaries
│   └── run-examples
├── site/           # Cloudflare Pages site scripts
│   └── publish
└── quality/        # Code quality scripts (lint/format)
    ├── lint
    └── format
```

Scripts are organized by **project type** (not by project name) to enable reuse across multiple
projects of the same type.

## Quality Scripts

### quality/lint

Universal linting script with auto-detection and optional auto-fix mode.

**Usage:**

```bash
# Auto-detect language from current directory
$workspaceRoot/.moon/scripts/quality/lint

# Explicit language
$workspaceRoot/.moon/scripts/quality/lint --lang=rust
$workspaceRoot/.moon/scripts/quality/lint --lang=node
$workspaceRoot/.moon/scripts/quality/lint --lang=static

# Auto-fix mode
$workspaceRoot/.moon/scripts/quality/lint --fix
$workspaceRoot/.moon/scripts/quality/lint --lang=rust --fix
```

**Supported Languages:**

- **rust**: Uses `cargo clippy` with all features enabled
- **node**: Uses `oxlint` for TypeScript/JavaScript (no auto-fix support yet)
- **static**: Uses `shellcheck` for shell scripts and `oxlint` for JavaScript

### quality/format

Universal formatting script with auto-detection and optional auto-fix mode.

**Usage:**

```bash
# Auto-detect language from current directory
$workspaceRoot/.moon/scripts/quality/format

# Explicit language
$workspaceRoot/.moon/scripts/quality/format --lang=rust
$workspaceRoot/.moon/scripts/quality/format --lang=node
$workspaceRoot/.moon/scripts/quality/format --lang=static

# Auto-fix mode (apply formatting)
$workspaceRoot/.moon/scripts/quality/format --fix
$workspaceRoot/.moon/scripts/quality/format --lang=rust --fix
```

**Supported Languages:**

- **rust**: Uses `cargo fmt` for Rust code + `dprint` for config files (TOML, YAML, JSON, MD)
- **node**: Uses `dprint` for all TypeScript/JavaScript/config files
- **static**: Uses `dprint` for HTML, CSS, JS, and config files

## Rust Scripts

### rust/publish

Publishes a Rust crate with semantic versioning and tagging.

**Usage:**

```bash
# Interactive mode (asks for confirmation)
$workspaceRoot/.moon/scripts/rust/publish $project

# Auto mode with version
$workspaceRoot/.moon/scripts/rust/publish $project $VERSION --yes

# Test release (dry-run, creates test-PROJECT tag)
$workspaceRoot/.moon/scripts/rust/publish $project $VERSION --yes --test
```

**Called by Moon tasks**: `publish`, `publish-auto`, `publish-test`

### rust/publish-undo

Undoes a regular release by deleting GitLab release and tags from local/GitLab/GitHub.

**Usage:**

```bash
$workspaceRoot/.moon/scripts/rust/publish-undo $project
# Version can be passed via VERSION env var
```

**Called by Moon task**: `publish-undo`

### rust/publish-test-undo

Undoes a test release by deleting GitLab release, remote tag, and local tag.

**Usage:**

```bash
$workspaceRoot/.moon/scripts/rust/publish-test-undo $project $VERSION
```

**Called by Moon task**: `publish-test-undo`

### rust/release-binaries

Builds and uploads platform-specific binaries to GitHub release. Auto-detects version from
Cargo.toml.

**Usage:**

```bash
$workspaceRoot/.moon/scripts/rust/release-binaries $project
```

**Called by Moon task**: `release-binaries`

### rust/run-examples

Runs all examples in a Rust crate (implementation pending).

**Called by Moon task**: `examples` (commented out in tag-rust.yml)

## Site Scripts

### site/publish

Publishes a Cloudflare Pages site with semantic versioning and tagging. Works for both Next.js and
static sites.

**Usage:**

```bash
# Interactive mode (asks for confirmation)
$workspaceRoot/.moon/scripts/site/publish $project

# Auto mode with version
$workspaceRoot/.moon/scripts/site/publish $project $VERSION --yes

# Test release (creates test-SITE tag)
$workspaceRoot/.moon/scripts/site/publish $project $VERSION --yes --test
```

**Called by Moon tasks**: `publish`, `publish-auto`, `publish-test` (in both tag-cf-nextjs.yml and
tag-cf-static.yml)

**Projects using this**:

- guardy.dev (Next.js documentation site)
- guardy.run (static installation site)

## Integration with Moon

These scripts are used by Moon task configs via tags:

- **Rust projects**: `.moon/tasks/tag-rust.yml`
- **Next.js projects**: `.moon/tasks/tag-cf-nextjs.yml`
- **Static sites**: `.moon/tasks/tag-cf-static.yml`

Each tag defines tasks:

- `lint-check` - Read-only lint checking (runs in CI)
- `lint-fix` - Apply auto-fixes where available
- `format-check` - Check formatting without changes (runs in CI)
- `format-fix` - Apply formatting changes

**Example usage via Moon:**

```bash
# Run lint check on all projects
moon run :lint-check

# Format specific project
moon run guardy:format-fix

# Run both lint and format check
moon run guardy.dev:lint-check guardy.dev:format-check
```

## Known Issues

### libunwind Warnings in WSL2

**Symptom:** When running the format script (especially on Rust projects), you may see warnings
like:

```
libunwind: __unw_add_dynamic_fde: bad fde: FDE is really a CIE
```

**Root Cause:** This is a known issue in Wasmer 6.1.0-rc.3 (the WASM runtime used by dprint) when
running in WSL2 environments. The warnings occur during WASM plugin compilation when dprint's
Cranelift compiler backend generates exception handling frames that trigger validation warnings in
libunwind/libgcc.

**Impact:** These warnings are **completely harmless** and do not affect functionality. They are
purely cosmetic noise during plugin compilation.

**Tracking:**

- **Primary issue**: [dprint/dprint#956](https://github.com/dprint/dprint/issues/956) - "libunwind
  warnings from musl build on each plugin"
- **Status**: Open, labeled "help wanted" (as of November 2025)
- **Upstream Wasmer issues**:
  - [wasmerio/wasmer#5670](https://github.com/wasmerio/wasmer/issues/5670) - "Fix segfault on
    unterminated eh_frame"
  - [wasmerio/wasmer#5672](https://github.com/wasmerio/wasmer/issues/5672) - "Out of bounds heap
    access"

**What to do:**

- **For now**: Ignore the warnings - they don't affect functionality
- **Future**: Monitor the dprint issue for updates. When a fix is released:
  1. Update dprint version in `.mise.toml`
  2. Run `mise install` to get the new version
  3. Test that warnings are resolved

**Technical Details:**

- Affects: WSL2, musl Linux builds, certain glibc configurations
- Component: Wasmer's Cranelift compiler backend (used by dprint for WASM plugin compilation)
- Location in dprint source: `crates/dprint/src/plugins/implementations/wasm/load_instance.rs`
- Wasmer version: 6.1.0-rc.3
- Appears once per WASM plugin loaded during compilation

## Maintenance

### Updating Linters/Formatters

The scripts use tools managed by mise (defined in `.mise.toml`):

- `dprint` - Universal formatter
- `oxlint` - Fast JavaScript/TypeScript linter
- `shellcheck` - Shell script linter
- `cargo` tools (clippy, fmt) - Managed by rustup

To update:

```bash
# Update all mise tools
mise upgrade

# Or update specific tool
mise use dprint@latest
```

### Adding New Languages

To add support for a new language:

1. Add a new language case in both scripts (e.g., `--lang=python`)
2. Implement the lint/format commands for that language
3. Create a new Moon tag config in `.moon/tasks/` (e.g., `tag-python.yml`)
4. Reference these scripts in the tag config tasks
5. Update this README with the new language support

### Script Development

Both scripts follow the same pattern:

1. Parse arguments (`--fix`, `--lang=<type>`)
2. Auto-detect language if not specified (Cargo.toml → Rust, package.json → Node, etc.)
3. Run appropriate linter/formatter based on language
4. Default to check mode; `--fix` enables auto-fix mode

The scripts are designed to:

- Exit with non-zero code on lint/format errors (for CI)
- Provide clear output about what's being run
- Work from any directory (no cd required)
