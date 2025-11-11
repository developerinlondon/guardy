# Moon Scripts Documentation

Universal lint and format scripts for the Guardy monorepo, supporting Rust, Node/TypeScript, and
static sites.

## Scripts

### lint.sh

Universal linting script with auto-detection and optional auto-fix mode.

**Usage:**

```bash
# Auto-detect language from current directory
.moon/scripts/lint.sh

# Explicit language
.moon/scripts/lint.sh --lang=rust
.moon/scripts/lint.sh --lang=node
.moon/scripts/lint.sh --lang=static

# Auto-fix mode
.moon/scripts/lint.sh --fix
.moon/scripts/lint.sh --lang=rust --fix
```

**Supported Languages:**

- **rust**: Uses `cargo clippy` with all features enabled
- **node**: Uses `oxlint` for TypeScript/JavaScript (no auto-fix support yet)
- **static**: Uses `shellcheck` for shell scripts and `oxlint` for JavaScript

### format.sh

Universal formatting script with auto-detection and optional auto-fix mode.

**Usage:**

```bash
# Auto-detect language from current directory
.moon/scripts/format.sh

# Explicit language
.moon/scripts/format.sh --lang=rust
.moon/scripts/format.sh --lang=node
.moon/scripts/format.sh --lang=static

# Auto-fix mode (apply formatting)
.moon/scripts/format.sh --fix
.moon/scripts/format.sh --lang=rust --fix
```

**Supported Languages:**

- **rust**: Uses `cargo fmt` for Rust code + `dprint` for config files (TOML, YAML, JSON, MD)
- **node**: Uses `dprint` for all TypeScript/JavaScript/config files
- **static**: Uses `dprint` for HTML, CSS, JS, and config files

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
